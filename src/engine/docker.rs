//! The Docker adapter (SPEC 4.2, "la première version ne vise que Docker").

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::cli::{Cli, RealCli};
use super::{
    Container, Dialect, Engine, EngineError, ExecOutput, Liveness, Mounted, Netns, ProjectVolume,
    Writer,
};
use crate::harness::spawn::CommandSpec;

/// How to invoke the engine. Both halves are overridable, because the
/// machines this runs on are further apart than they look: a development
/// machine can run Compose v5.1.2 while a CI runner is on v2.38.2 (SPEC 4.2
/// bis), and the doctrine is checked under both.
#[derive(Debug, Clone)]
pub struct Config {
    /// The Compose command line, split into words: `docker compose` by
    /// default, `HQ_COMPOSE` if set.
    pub compose: Vec<String>,
    /// The engine binary used for what Compose does not answer — container
    /// inspection. `docker` by default, `HQ_ENGINE` if set.
    pub engine: String,
    /// Seconds an engine is given to stop a container before it is killed.
    pub stop_timeout: u32,
}

impl Default for Config {
    fn default() -> Self {
        let compose = std::env::var("HQ_COMPOSE")
            .unwrap_or_else(|_| "docker compose".to_string())
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<_>>();
        Self {
            compose: if compose.is_empty() {
                vec!["docker".to_string(), "compose".to_string()]
            } else {
                compose
            },
            engine: std::env::var("HQ_ENGINE").unwrap_or_else(|_| "docker".to_string()),
            // Long enough for an agent to finish writing its journal after a
            // SIGINT, short enough that a slot is not held hostage.
            stop_timeout: 20,
        }
    }
}

pub struct Docker {
    config: Config,
    dialect: Dialect,
    cli: Arc<dyn Cli>,
    /// The endpoint every call is sent to ([`Engine::at`]), or `None` for
    /// wherever the machine's configuration points at the time of the call.
    at: Option<String>,
}

impl Docker {
    pub fn new(config: Config, cli: Box<dyn Cli>) -> Self {
        Self {
            config,
            dialect: Dialect {
                netns: Netns::Service,
                // Docker Desktop, OrbStack and Docker Engine with an explicit
                // `host-gateway` all answer to this name; Podman does not,
                // which is why it is here and not in the generator.
                host_alias: "host.docker.internal".to_string(),
                userns: None,
            },
            cli: Arc::from(cli),
            at: None,
        }
    }

    pub fn real() -> Self {
        Self::new(Config::default(), Box::new(RealCli))
    }

    /// A Compose invocation as data, so a test can read it without an engine.
    pub fn compose_command(&self, file: &Path, project: &str, args: &[&str]) -> CommandSpec {
        let mut words = self.config.compose.iter();
        let program = words
            .next()
            .cloned()
            .unwrap_or_else(|| "docker".to_string());
        let mut all: Vec<String> = words.cloned().collect();
        all.extend([
            "-p".to_string(),
            project.to_string(),
            "-f".to_string(),
            file.display().to_string(),
        ]);
        all.extend(args.iter().map(|a| a.to_string()));
        CommandSpec {
            program,
            args: all,
            cwd: file.parent().unwrap_or(Path::new(".")).to_path_buf(),
            env: self.pinned_env(),
        }
    }

    /// What sends a Compose command to the pinned endpoint. By the
    /// environment, which `docker compose` and a standalone `docker-compose`
    /// (`HQ_COMPOSE`) both read: `DOCKER_HOST` names it, and
    /// `DOCKER_CONTEXT=default` makes it the one read, since the docker CLI
    /// lets a `DOCKER_CONTEXT` the caller set win over `DOCKER_HOST`, and the
    /// default context is the one `DOCKER_HOST` configures.
    fn pinned_env(&self) -> BTreeMap<String, String> {
        match &self.at {
            Some(at) => BTreeMap::from([
                ("DOCKER_CONTEXT".to_string(), "default".to_string()),
                ("DOCKER_HOST".to_string(), at.clone()),
            ]),
            None => BTreeMap::new(),
        }
    }

    fn engine_command(&self, args: &[&str]) -> CommandSpec {
        // `--host` on the command line, where a human reading a command nunki
        // names sees which engine it goes to: the docker CLI lets the flag
        // win over `DOCKER_CONTEXT` and the current context alike.
        let mut all: Vec<String> = match &self.at {
            Some(at) => vec!["--host".to_string(), at.clone()],
            None => Vec::new(),
        };
        all.extend(args.iter().map(|a| a.to_string()));
        CommandSpec {
            program: self.config.engine.clone(),
            args: all,
            cwd: PathBuf::from("."),
            env: BTreeMap::new(),
        }
    }

    fn failed(&self, verb: &'static str, out: &std::process::Output) -> EngineError {
        EngineError::Command {
            verb,
            status: out
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signalled".to_string()),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
            at: self.at.clone().unwrap_or_default(),
        }
    }

    fn run(&self, verb: &'static str, spec: &CommandSpec) -> Result<String, EngineError> {
        let out = self.cli.run(spec)?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(self.failed(verb, &out))
        }
    }
}

impl Engine for Docker {
    fn name(&self) -> &'static str {
        "docker"
    }

    fn dialect(&self) -> &Dialect {
        &self.dialect
    }

    fn up(&self, file: &Path, project: &str) -> Result<(), EngineError> {
        // `--wait` is the whole point: it blocks until every service is
        // started and every healthcheck passes, so a firewall that fails to
        // pose its rules stops the profile here rather than letting an agent
        // run unfenced.
        self.run(
            "up",
            &self.compose_command(file, project, &["up", "-d", "--wait"]),
        )?;
        Ok(())
    }

    fn pause(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        let mut args = vec!["pause"];
        args.extend_from_slice(services);
        self.run("pause", &self.compose_command(file, project, &args))?;
        Ok(())
    }

    fn unpause(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        let mut args = vec!["unpause"];
        args.extend_from_slice(services);
        self.run("unpause", &self.compose_command(file, project, &args))?;
        Ok(())
    }

    fn kill(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        // `kill` and not `stop --timeout 0`: nothing is asked and nothing is
        // waited for, which is the whole difference between the emergency
        // brake and a clean stop (SPEC 4.3).
        let mut args = vec!["kill"];
        args.extend_from_slice(services);
        self.run("kill", &self.compose_command(file, project, &args))?;
        Ok(())
    }

    fn stop(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        let timeout = self.config.stop_timeout.to_string();
        let mut stop = vec!["stop", "--timeout", &timeout];
        stop.extend_from_slice(services);
        self.run("stop", &self.compose_command(file, project, &stop))?;

        // `rm -f` and never `down`: the project's services were levied once
        // for the slot and must survive the profile switch with the state the
        // previous role left in them.
        let mut remove = vec!["rm", "-f", "-v"];
        remove.extend_from_slice(services);
        self.run("rm", &self.compose_command(file, project, &remove))?;
        Ok(())
    }

    fn down(&self, file: &Path, project: &str, volumes: bool) -> Result<(), EngineError> {
        let timeout = self.config.stop_timeout.to_string();
        let mut args = vec!["down", "--timeout", &timeout];
        if volumes {
            args.push("--volumes");
        }
        // Never `--remove-orphans`: a profile file that omits a service must
        // not be a reason to delete it (SPEC 4.2, measured).
        self.run("down", &self.compose_command(file, project, &args))?;
        Ok(())
    }

    fn exec(
        &self,
        file: &Path,
        project: &str,
        service: &str,
        argv: &[String],
    ) -> Result<ExecOutput, EngineError> {
        let mut args = vec!["exec", "-T", service];
        args.extend(argv.iter().map(String::as_str));
        let spec = self.compose_command(file, project, &args);
        let out = self.cli.run(&spec)?;
        Ok(ExecOutput {
            status: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }

    fn container_of(
        &self,
        file: &Path,
        project: &str,
        service: &str,
    ) -> Result<Option<String>, EngineError> {
        let out = self.run(
            "ps",
            &self.compose_command(file, project, &["ps", "-q", service]),
        )?;
        Ok(out
            .lines()
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string))
    }

    fn detached_command(
        &self,
        file: &Path,
        project: &str,
        service: &str,
        options: &[String],
        argv: &[String],
    ) -> CommandSpec {
        // Order is not cosmetic: `exec [options] SERVICE COMMAND`. An option
        // after the service name becomes part of the command.
        let mut args = vec!["exec".to_string(), "-T".to_string()];
        args.extend(options.iter().cloned());
        args.push(service.to_string());
        args.extend(argv.iter().cloned());
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        self.compose_command(file, project, &borrowed)
    }

    fn endpoint(&self) -> Result<Option<String>, EngineError> {
        if let Some(at) = &self.at {
            return Ok(Some(at.clone()));
        }
        // The current context as the docker CLI resolves it right now —
        // `DOCKER_CONTEXT`, else `DOCKER_HOST` through the default context,
        // else the context `docker context use` chose — and the address it
        // points at. Its own resolution, not a reading of its files.
        let out = self.run(
            "context inspect",
            &self.engine_command(&[
                "context",
                "inspect",
                "--format",
                "{{.Endpoints.docker.Host}}",
            ]),
        )?;
        let host = out.trim();
        if host.is_empty() || host.contains(char::is_whitespace) {
            return Err(EngineError::Unreadable(format!(
                "the current docker context names no single endpoint: {host:?}"
            )));
        }
        Ok(Some(host.to_string()))
    }

    fn at(&self, endpoint: &str) -> Result<Arc<dyn Engine>, EngineError> {
        Ok(Arc::new(Docker {
            config: self.config.clone(),
            dialect: self.dialect.clone(),
            cli: self.cli.clone(),
            at: Some(endpoint.to_string()),
        }))
    }

    fn liveness(&self, _project: &str, container: &str) -> Result<Liveness, EngineError> {
        let spec = self.engine_command(&[
            "inspect",
            "-f",
            "{{.State.Running}} {{.State.Paused}} {{.State.ExitCode}}",
            container,
        ]);
        let out = self.cli.run(&spec)?;
        if !out.status.success() {
            // The engine not knowing the container is an answer, not a
            // failure: a machine that slept, an engine that restarted without
            // its containers, a slot removed (SPEC 4.2).
            //
            // But only if the engine **said** so. A failed `inspect` is also
            // what a daemon or a socket that cannot be reached answers, and
            // `Gone` read on that is a container declared removed on a
            // question nobody answered: a campaign forgotten, its doors
            // reopened, while it still runs. So the engine is asked to list
            // the container, which it can do only if it answers: an empty
            // listing is `Gone`, anything else is an error. Listed rather
            // than read out of `inspect`'s message, which would be a guess
            // about wording ([`Docker::remove_volume`] says the same).
            let failed = self.failed("inspect", &out);
            let filter = format!("id={container}");
            let listed = self.run(
                "ps",
                &self.engine_command(&["ps", "-a", "-q", "--no-trunc", "--filter", &filter]),
            )?;
            if listed.lines().any(|line| !line.trim().is_empty()) {
                // It is there, and could not be inspected: no answer.
                return Err(failed);
            }
            return Ok(Liveness::Gone);
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut fields = text.split_whitespace();
        // Measured on Docker 28: a paused container answers `true true 0`, so
        // reading only the first field reports it as running.
        match (fields.next(), fields.next(), fields.next()) {
            (Some("true"), Some("true"), _) => Ok(Liveness::Paused),
            (Some("true"), _, _) => Ok(Liveness::Running),
            (Some("false"), _, Some(code)) => code
                .parse()
                .map(Liveness::Exited)
                .map_err(|_| EngineError::Unreadable(text.trim().to_string())),
            _ => Err(EngineError::Unreadable(text.trim().to_string())),
        }
    }

    fn containers(&self, project: &str) -> Result<Vec<Container>, EngineError> {
        // Asked of the engine and not of Compose: `compose ps` answers for
        // the services of the file it is given, and the containers this is
        // for are the ones the file no longer names.
        let filter = format!("label=com.docker.compose.project={project}");
        let format = format!(
            "{{{{.ID}}}}\t{{{{.Label \"com.docker.compose.service\"}}}}\t{{{{.Label \"{}\"}}}}",
            crate::compose::services::LABEL
        );
        let out = self.run(
            "ps",
            &self.engine_command(&["ps", "-a", "--filter", &filter, "--format", &format]),
        )?;
        parse_containers(&out)
    }

    fn writers(&self, project: &str) -> Result<Vec<Writer>, EngineError> {
        // Without `-a`: what `ps` lists is up — running, paused or
        // restarting. A container that exited writes nothing.
        let filter = format!("label=com.docker.compose.project={project}");
        let listed = self.run(
            "ps",
            &self.engine_command(&["ps", "-q", "--no-trunc", "--filter", &filter]),
        )?;
        let ids: Vec<&str> = listed
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        // One `inspect` for all of them. A container removed in between makes
        // it fail, and that is an error: no answer, never "none up".
        let mut args = vec!["inspect", "--format", WRITERS_FORMAT];
        args.extend(ids);
        let out = self.run("inspect", &self.engine_command(&args))?;
        parse_writers(&out)
    }

    fn stopping(&self, _project: &str, container: &str) -> CommandSpec {
        self.engine_command(&["stop", container])
    }

    fn remove(&self, _project: &str, containers: &[String]) -> Result<(), EngineError> {
        if containers.is_empty() {
            return Ok(());
        }
        // `-f` stops it first; no `-v`, so no volume goes with it — not even
        // the anonymous one an image's `VOLUME` made.
        let mut args = vec!["rm", "-f"];
        args.extend(containers.iter().map(String::as_str));
        self.run("rm", &self.engine_command(&args))?;
        Ok(())
    }

    fn removal(&self, _project: &str, container: &str) -> CommandSpec {
        // No `-f`: the container this names has exited, and one running
        // after all is refused rather than stopped. No `-v` either.
        self.engine_command(&["rm", container])
    }

    fn remove_volume(&self, _project: &str, name: &str) -> Result<bool, EngineError> {
        // Listed first, and compared whole: `--filter name=` matches a part
        // of a name, and reading "no such volume" out of an error message
        // would be a guess about wording.
        let filter = format!("name={name}");
        let listed = self.run(
            "volume ls",
            &self.engine_command(&["volume", "ls", "--quiet", "--filter", &filter]),
        )?;
        if !listed.lines().any(|line| line.trim() == name) {
            return Ok(false);
        }
        // No `-f`: it would not remove a volume in use either, and it would
        // hide why.
        self.run("volume rm", &self.engine_command(&["volume", "rm", name]))?;
        Ok(true)
    }

    fn project_volumes(&self, project: &str) -> Result<Vec<ProjectVolume>, EngineError> {
        // By the labels Compose puts on every volume it creates: the project
        // it belongs to, and the name the file declared it under. Read from
        // the labels rather than by stripping a prefix, which would be a
        // guess about how Compose spells a name.
        let filter = format!("label=com.docker.compose.project={project}");
        let listed = self.run(
            "volume ls",
            &self.engine_command(&[
                "volume",
                "ls",
                "--filter",
                &filter,
                "--format",
                "{{.Name}}\t{{.Label \"com.docker.compose.volume\"}}",
            ]),
        )?;
        Ok(listed
            .lines()
            .filter_map(|line| {
                let (name, key) = line.split_once('\t').unwrap_or((line, ""));
                let name = name.trim();
                let key = match key.trim() {
                    "" => name,
                    key => key,
                };
                (!name.is_empty()).then(|| ProjectVolume {
                    name: name.to_string(),
                    key: key.to_string(),
                })
            })
            .collect())
    }
}

/// What `inspect` prints for [`Docker::writers`]: the id, the Compose
/// service, and the mounts as the engine reports them, as JSON.
const WRITERS_FORMAT: &str =
    "{{.Id}}\t{{index .Config.Labels \"com.docker.compose.service\"}}\t{{json .Mounts}}";

/// Read what `inspect` printed with `WRITERS_FORMAT`: one container a
/// line, and for each of its mounts where it lands in the container and
/// whether it is writable. A line that is not that shape — a mount without
/// its `Destination` or its `RW` among them — is an error naming it, never a
/// container that writes nothing. The mount's host `Source` is not read
/// ([`Mounted`] says why).
pub fn parse_writers(out: &str) -> Result<Vec<Writer>, EngineError> {
    #[derive(serde::Deserialize)]
    struct Mount {
        #[serde(rename = "Destination")]
        destination: String,
        #[serde(rename = "RW")]
        rw: bool,
    }
    out.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let unreadable = || EngineError::Unreadable(line.to_string());
            let mut fields = line.splitn(3, '\t');
            let (Some(id), Some(service), Some(mounts)) =
                (fields.next(), fields.next(), fields.next())
            else {
                return Err(unreadable());
            };
            if id.is_empty() {
                return Err(unreadable());
            }
            let mounts: Vec<Mount> =
                serde_json::from_str(mounts.trim()).map_err(|_| unreadable())?;
            // Where a mount lands is a path in the container, and always an
            // absolute one: anything else is a mount nunki cannot place.
            if mounts.iter().any(|m| !m.destination.starts_with('/')) {
                return Err(unreadable());
            }
            Ok(Writer {
                id: id.to_string(),
                service: service.to_string(),
                mounts: mounts
                    .into_iter()
                    .map(|m| Mounted {
                        destination: PathBuf::from(m.destination),
                        writable: m.rw,
                    })
                    .collect(),
            })
        })
        .collect()
}

/// `docker ps --format` lines of id, service and label, tab-separated. A
/// line without an id and a service is an answer nunki cannot read, and
/// said as such rather than skipped: a container skipped here is one left
/// running.
pub fn parse_containers(out: &str) -> Result<Vec<Container>, EngineError> {
    out.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split('\t');
            match (fields.next(), fields.next(), fields.next()) {
                (Some(id), Some(service), digest) if !id.is_empty() && !service.is_empty() => {
                    Ok(Container {
                        id: id.to_string(),
                        service: service.to_string(),
                        digest: digest
                            .map(str::trim)
                            .filter(|d| !d.is_empty())
                            .map(str::to_string),
                    })
                }
                _ => Err(EngineError::Unreadable(line.to_string())),
            }
        })
        .collect()
}
