//! Every call about a slot goes to the engine its profile was lifted on.
//!
//! The docker CLI resolves its engine each time it runs: from `DOCKER_HOST`,
//! `DOCKER_CONTEXT` or the current context, which a human — or an engine
//! starting up — can change at any moment. On 2026-12-03 Docker Desktop made
//! itself the current context on a machine whose missions ran under OrbStack.
//! `nunki verify` then asked Docker Desktop about a running campaign's
//! container, was told it did not exist, and declared the campaign lost.
//! Another engine not knowing a container says nothing about it (AGENTS.md
//! § 4).
//!
//! So [`Routed`] wraps the engine every verb is given, and decides per
//! Compose project — which is per slot ([`crate::compose::project_name`]):
//!
//! - the first `up` of a project with no record resolves the engine's
//!   endpoint as it stands ([`Engine::endpoint`]), records it, and lifts
//!   there;
//! - every call about a project with a record goes to that endpoint
//!   ([`Engine::at`]), whatever the machine's configuration says by then —
//!   an `up` included, so that a slot's services and its agent stay on one
//!   engine;
//! - an engine that does not answer there fails, naming the endpoint, which
//!   a liveness check reads as "I do not know", never as "gone";
//! - a project taken down whole (`down`) forgets its record, and so does a
//!   slot reset or removed ([`forget`]): the next lift resolves anew.
//!
//! The record is nunki's own state, in the project's HQ
//! (`<hq>/engines/<compose project>`): never in the project's repository,
//! and never in a directory a container mounts. Nothing engine-specific is
//! here: the endpoint is the engine's to name and to honour.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{
    Container, Dialect, Endpoint, Engine, EngineError, ExecOutput, Liveness, ProjectVolume, Writer,
};
use crate::harness::spawn::CommandSpec;
use crate::project::Project;

/// Where a project's records live, inside its HQ.
pub const DIR: &str = "engines";

/// The records of `project`'s slots.
pub fn records(project: &Project) -> PathBuf {
    project.hq_root.join(DIR)
}

/// The engine every verb of `project` is given: `engine`, routed by its
/// records ([`Routed`]).
pub fn for_project(project: &Project, engine: Arc<dyn Engine>) -> Arc<dyn Engine> {
    Arc::new(Routed::new(engine, records(project)))
}

/// Forget where the Compose project `compose` was lifted: its next lift
/// resolves the engine anew. Nothing to forget is not an error.
pub fn forget(project: &Project, compose: &str) -> Result<(), EngineError> {
    forget_in(&records(project), compose)
}

/// Why the Compose project `compose` is not pinned, when it was lifted
/// unrecorded because `engine` answers where it may not be pinned
/// ([`Endpoint::Unpinned`]): what a launch says, once. `None` when it is
/// pinned, when the engine has no endpoint at all, and when the question
/// could not be put — the lift itself says that.
pub fn unpinned(project: &Project, compose: &str, engine: &dyn Engine) -> Option<String> {
    let file = record_path(&records(project), compose).ok()?;
    if file.exists() {
        return None;
    }
    match engine.endpoint() {
        Ok(Endpoint::Unpinned(why)) => Some(why),
        _ => None,
    }
}

fn forget_in(dir: &Path, compose: &str) -> Result<(), EngineError> {
    let file = record_path(dir, compose)?;
    match std::fs::remove_file(&file) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(EngineError::Unreadable(format!(
            "{} could not be removed: {e}",
            file.display()
        ))),
    }
}

/// The file recording where `compose` was lifted. A Compose project name is
/// lowercase letters, digits, `-` and `_`; anything else is no file name.
fn record_path(dir: &Path, compose: &str) -> Result<PathBuf, EngineError> {
    let legal = !compose.is_empty()
        && !compose.starts_with(['-', '_'])
        && compose
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_');
    if !legal {
        return Err(EngineError::Unreadable(format!(
            "{compose:?} is not a Compose project name nunki makes, and names no record"
        )));
    }
    Ok(dir.join(compose))
}

/// An engine that sends every call about a recorded Compose project to the
/// endpoint it was lifted on (module documentation).
pub struct Routed {
    inner: Arc<dyn Engine>,
    dir: PathBuf,
}

impl Routed {
    pub fn new(inner: Arc<dyn Engine>, dir: PathBuf) -> Self {
        Self { inner, dir }
    }

    /// Where `compose` was lifted, if it was recorded. A record that exists
    /// and cannot be read is an error: falling back to wherever the machine
    /// points now is the very mistake this module exists to prevent.
    fn recorded(&self, compose: &str) -> Result<Option<String>, EngineError> {
        let file = record_path(&self.dir, compose)?;
        match std::fs::read_to_string(&file) {
            Ok(text) => {
                let endpoint = text.trim();
                if endpoint.is_empty() || endpoint.contains(char::is_whitespace) {
                    return Err(EngineError::Unreadable(format!(
                        "{} names no single engine endpoint: {endpoint:?}",
                        file.display()
                    )));
                }
                Ok(Some(endpoint.to_string()))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(EngineError::Unreadable(format!(
                "{} could not be read: {e}",
                file.display()
            ))),
        }
    }

    /// Make `call` on the engine `compose` was lifted on — the recorded
    /// one, or the one the machine points at for a project never recorded
    /// — and say which, should it fail ([`named`]).
    fn on<T>(
        &self,
        compose: &str,
        call: impl FnOnce(&dyn Engine) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        match self.recorded(compose)? {
            Some(endpoint) => {
                let engine = self.inner.at(&endpoint).map_err(|e| named(e, &endpoint))?;
                call(engine.as_ref()).map_err(|e| named(e, &endpoint))
            }
            None => call(self.inner.as_ref()),
        }
    }

    /// The engine `compose` is lifted on, and its endpoint: the recorded
    /// one, or the one the machine points at now, recorded first. An engine
    /// with no endpoint lifts unrecorded, as it always did, and so does one
    /// whose endpoint may not be pinned ([`Endpoint::Unpinned`]): the launch
    /// says so ([`unpinned`]). One that cannot
    /// say where it answers lifts nothing: a slot lifted somewhere nobody
    /// recorded is the one a later call looks for in the wrong place.
    fn lifting(&self, compose: &str) -> Result<(Arc<dyn Engine>, Option<String>), EngineError> {
        if let Some(endpoint) = self.recorded(compose)? {
            let engine = self.inner.at(&endpoint).map_err(|e| named(e, &endpoint))?;
            return Ok((engine, Some(endpoint)));
        }
        let endpoint = match self.inner.endpoint()? {
            Endpoint::At(endpoint) => endpoint,
            Endpoint::Unpinned(_) | Endpoint::Nowhere => return Ok((self.inner.clone(), None)),
        };
        let file = record_path(&self.dir, compose)?;
        std::fs::create_dir_all(&self.dir).map_err(|e| {
            EngineError::Unreadable(format!("{} could not be made: {e}", self.dir.display()))
        })?;
        std::fs::write(&file, format!("{endpoint}\n")).map_err(|e| {
            EngineError::Unreadable(format!("{} could not be written: {e}", file.display()))
        })?;
        let engine = self.inner.at(&endpoint).map_err(|e| named(e, &endpoint))?;
        Ok((engine, Some(endpoint)))
    }

    /// The command line a call about `compose` makes, or one that fails
    /// saying why there is none ([`refusing`]).
    fn command(&self, compose: &str, make: impl FnOnce(&dyn Engine) -> CommandSpec) -> CommandSpec {
        match self.recorded(compose) {
            Ok(Some(endpoint)) => match self.inner.at(&endpoint) {
                Ok(engine) => make(engine.as_ref()),
                Err(e) => refusing(&named(e, &endpoint)),
            },
            Ok(None) => make(self.inner.as_ref()),
            Err(e) => refusing(&e),
        }
    }
}

/// A failure of a call sent to `endpoint`, saying so: "the engine did not
/// answer" has to say which engine. A missing container is an answer, not
/// a failure to reach one, and is left as it is.
fn named(error: EngineError, endpoint: &str) -> EngineError {
    match error {
        EngineError::Command {
            verb,
            status,
            stderr,
            at,
        } => EngineError::Command {
            verb,
            status,
            stderr,
            at: if at.is_empty() {
                endpoint.to_string()
            } else {
                at
            },
        },
        EngineError::Unreadable(why) => {
            EngineError::Unreadable(format!("{why}, on the engine at {endpoint}"))
        }
        EngineError::Io(e) => EngineError::Io(std::io::Error::new(
            e.kind(),
            format!("{e}, on the engine at {endpoint}"),
        )),
        other => other,
    }
}

impl Engine for Routed {
    fn name(&self) -> &'static str {
        self.inner.name()
    }

    fn dialect(&self) -> &Dialect {
        self.inner.dialect()
    }

    fn up(&self, file: &Path, project: &str) -> Result<(), EngineError> {
        let (engine, endpoint) = self.lifting(project)?;
        engine.up(file, project).map_err(|e| match &endpoint {
            Some(endpoint) => named(e, endpoint),
            None => e,
        })
    }

    fn pause(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        self.on(project, |e| e.pause(file, project, services))
    }

    fn unpause(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        self.on(project, |e| e.unpause(file, project, services))
    }

    fn kill(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        self.on(project, |e| e.kill(file, project, services))
    }

    fn stop(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError> {
        self.on(project, |e| e.stop(file, project, services))
    }

    fn down(&self, file: &Path, project: &str, volumes: bool) -> Result<(), EngineError> {
        self.on(project, |e| e.down(file, project, volumes))?;
        // Nothing of it is left on that engine: the next lift resolves anew.
        forget_in(&self.dir, project)
    }

    fn exec(
        &self,
        file: &Path,
        project: &str,
        service: &str,
        argv: &[String],
    ) -> Result<ExecOutput, EngineError> {
        self.on(project, |e| e.exec(file, project, service, argv))
    }

    fn container_of(
        &self,
        file: &Path,
        project: &str,
        service: &str,
    ) -> Result<Option<String>, EngineError> {
        self.on(project, |e| e.container_of(file, project, service))
    }

    fn liveness(&self, project: &str, container: &str) -> Result<Liveness, EngineError> {
        self.on(project, |e| e.liveness(project, container))
    }

    fn containers(&self, project: &str) -> Result<Vec<Container>, EngineError> {
        self.on(project, |e| e.containers(project))
    }

    fn writers(&self, project: &str) -> Result<Vec<Writer>, EngineError> {
        self.on(project, |e| e.writers(project))
    }

    fn stopping(&self, project: &str, container: &str) -> CommandSpec {
        self.command(project, |e| e.stopping(project, container))
    }

    fn remove(&self, project: &str, containers: &[String]) -> Result<(), EngineError> {
        self.on(project, |e| e.remove(project, containers))
    }

    fn removal(&self, project: &str, container: &str) -> CommandSpec {
        self.command(project, |e| e.removal(project, container))
    }

    fn remove_volume(&self, project: &str, name: &str) -> Result<bool, EngineError> {
        self.on(project, |e| e.remove_volume(project, name))
    }

    fn project_volumes(&self, project: &str) -> Result<Vec<ProjectVolume>, EngineError> {
        self.on(project, |e| e.project_volumes(project))
    }

    fn detached_command(
        &self,
        file: &Path,
        project: &str,
        service: &str,
        options: &[String],
        argv: &[String],
    ) -> CommandSpec {
        self.command(project, |e| {
            e.detached_command(file, project, service, options, argv)
        })
    }

    fn endpoint(&self) -> Result<Endpoint, EngineError> {
        self.inner.endpoint()
    }

    fn at(&self, endpoint: &str) -> Result<Arc<dyn Engine>, EngineError> {
        self.inner.at(endpoint)
    }
}

/// The command a call that returns a command line makes when it cannot say
/// which engine it goes to: one that fails, saying why. Never the command
/// for whatever engine the machine points at now — which is the mistake
/// this module exists to prevent — and the run or the human it is handed
/// to is told.
fn refusing(why: &EngineError) -> CommandSpec {
    CommandSpec {
        program: "sh".to_string(),
        args: vec![
            "-c".to_string(),
            "printf 'nunki: %s\\n' \"$0\" >&2; exit 125".to_string(),
            format!("no engine to send this to: {why}"),
        ],
        cwd: PathBuf::from("."),
        env: Default::default(),
    }
}
