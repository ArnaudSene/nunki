//! Running the harness inside its container (SPEC 4.1, profiles; 4.3, runs).
//!
//! The local spawner starts a process on this machine and holds its pid. That
//! does not survive the move into a container: what the host holds then is
//! the engine's client, and signalling the client kills the client while the
//! agent keeps going. So the run records the pid **inside** the container,
//! and everything asked of it afterwards — is it alive, stop it — is asked
//! from inside too.
//!
//! The stream is the other way round: the client's stdout is the harness's
//! structured output, and it is captured on the host, where `nunki` reads it.
//! The mission folder cannot serve for that — it is mounted read-only but
//! for the agent's own files (SPEC 4.1) — which is why a run's log lives in
//! the HQ's
//! own directory and never in the container.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{Engine, Liveness};
use crate::harness::spawn::{CommandSpec, LocalSpawner, Presence, Signal, Spawned, Spawner};

/// What the in-container check prints when the run is there, and when it is
/// not. Words rather than exit codes: an exit code cannot distinguish "the
/// process is not there" from "the engine could not run the check", and
/// those two must never be confused (see [`Presence`]).
const IS_RUNNING: &str = "nunki-run-running";
const HAS_ENDED: &str = "nunki-run-ended";

/// Where the agent may write its own runtime files. A tmpfs of its own,
/// mounted in every profile because a read-only tree and a read-only mission
/// folder leave nowhere else (see [`crate::compose`]).
pub const RUN_DIR: &str = "/run/nunki";

/// The variable every process of a run carries, set by the wrapper and
/// inherited by whatever the run starts — in the background too, and by a
/// process that leaves its group or its session. What [`reap_script`] finds
/// a run's leftovers by.
///
/// A convenience and not a guard: a process may clear its own environment,
/// and one that does is not found. What contains an agent is its container.
pub const RUN_TAG: &str = "NUNKI_RUN";

/// What [`reap_script`] prints once it has looked, so that a script that did
/// not run is never read as one that found nothing.
const REAPED: &str = "nunki-reaped";

/// The shell that stops every process still carrying `NUNKI_RUN=<run>`:
/// `TERM` first, and `KILL` for what is left a few seconds later — again,
/// until none is left or a few rounds have passed, since a process killed is
/// not gone at once, and one that ignored `TERM` may have started another
/// meanwhile. It prints [`REAPED`] and the pids it signalled first.
///
/// Read out of `/proc/<pid>/environ`, with nothing but a POSIX shell, `tr`
/// and `grep`: no `pkill` or `ps`, which an image need not ship. A process
/// it cannot read — another user's, or a zombie, whose environment is empty
/// — is not one of the run's.
pub fn reap_script(run: &str) -> String {
    format!(
        "{}\
         pids=$(mine)\n\
         if [ -n \"$pids\" ]; then kill -TERM $pids 2>/dev/null; fi\n\
         for i in 1 2 3; do [ -z \"$(mine)\" ] && break; sleep 1; done\n\
         for i in 1 2 3; do left=$(mine); [ -z \"$left\" ] && break; \
         kill -KILL $left 2>/dev/null; sleep 1; done\n\
         echo {REAPED} $pids\n",
        mine(run)
    )
}

/// What [`left_script`] prints once it has looked, followed by what it
/// found: a word, so that a check that did not run is never read as one that
/// found nothing.
const LEFT: &str = "nunki-left";

/// Where both scripts find `tr`, `grep` and `sleep`: the system's own
/// directories, and nothing else. Never the `PATH` the container was given:
/// in an agent image it starts with a directory the agent's own uid can
/// write (`~/.cargo/bin`), and a `grep` that code the campaign runs dropped
/// there would find nothing — a stop read as confirmed while the campaign
/// goes on.
pub const SYSTEM_PATH: &str = "/usr/sbin:/usr/bin:/sbin:/bin";

/// The shell both scripts are run with, by its path for the same reason
/// ([`SYSTEM_PATH`]).
pub const SYSTEM_SHELL: &str = "/bin/sh";

/// The shell function both scripts find a run's processes with: `mine`
/// prints the pid of every process whose environment carries
/// `NUNKI_RUN=<run>`, one per line. Preceded by the `PATH` both scripts run
/// under ([`SYSTEM_PATH`]).
fn mine(run: &str) -> String {
    let wanted = crate::exec::quote(&format!("{RUN_TAG}={run}"));
    format!(
        "PATH={SYSTEM_PATH}; export PATH\n\
         mine() {{ for p in /proc/[0-9]*; do \
         if tr '\\0' '\\n' < \"$p/environ\" 2>/dev/null | grep -qxF -- {wanted}; then \
         echo \"${{p#/proc/}}\"; fi; done; }}\n"
    )
}

/// The shell that says what still carries `NUNKI_RUN=<run>`, and stops
/// nothing: [`LEFT`] and the pids, on one line. It reads the way
/// [`reap_script`] reads, so a zombie — whose environment is empty — is not
/// counted: it runs nothing, and it is gone once its parent reaps it.
///
/// It looks **twice**, a second apart, and prints what either look found.
/// One look is one pass over `/proc`, and a process that forks and exits
/// can be between two entries of it — its parent gone before the pass
/// reaches it, its child started after the pass began. "Nothing left" is
/// two empty looks in a row.
pub fn left_script(run: &str) -> String {
    format!(
        "{}first=$(mine)\nsleep 1\necho {LEFT} $first $(mine)\n",
        mine(run)
    )
}

/// What [`ContainerSpawner::halt`] found once it had stopped a run by its
/// tag and asked again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Halt {
    /// Nothing carrying the tag is left. `signalled` is what the stop found
    /// to signal, which may be nothing.
    Done { signalled: Vec<u32> },
    /// The container is not running — gone, or exited — so nothing in it
    /// can be, and nothing was asked of it.
    NotRunning(String),
    /// The container is frozen: the engine refuses to exec into one, so
    /// nothing could be stopped, and nothing was.
    Paused,
    /// Still carrying the tag after the stop: these pids.
    Left(Vec<u32>),
    /// Whether anything is left could not be told, and why: the engine did
    /// not answer, or a script did not run. Never read as "nothing left".
    Unknown(String),
}

pub struct ContainerSpawner {
    engine: Arc<dyn Engine>,
    /// What the harness's command line must still contain for the recorded
    /// pid to be the run and not a recycled number.
    identity: Option<String>,
    /// The profile file currently up, as the engine reads it.
    file: PathBuf,
    project: String,
    service: String,
    /// How long to wait for the wrapper to publish its pid.
    patience: Duration,
    host: LocalSpawner,
    /// Variables the run needs and no file may hold: the subscription token
    /// (#170). Named on the engine's command line, valued only in the
    /// client's own environment ([`ContainerSpawner::passing_secret`]).
    secrets: BTreeMap<String, String>,
}

impl ContainerSpawner {
    pub fn new(engine: Arc<dyn Engine>, file: PathBuf, project: &str, service: &str) -> Self {
        Self {
            engine,
            file,
            project: project.to_string(),
            service: service.to_string(),
            patience: Duration::from_secs(10),
            host: LocalSpawner,
            identity: None,
            secrets: BTreeMap::new(),
        }
    }

    /// Hand the run `name` set to `value`, through the one channel that
    /// writes it nowhere (SPEC 3.3, 4.3; #170).
    ///
    /// Not in the profile: a profile is the file a human reads to understand
    /// a slot, and reading it printed the token into a session's transcript.
    /// Not as `-e NAME=value` either: the engine's command line is the
    /// client's argv, which any user of this machine reads with `ps`. The
    /// command line says `-e NAME` alone, and the value is in the
    /// environment of the client `nunki` starts, from which Compose takes it
    /// — measured with Compose v5.5.0, and a name the client does not carry
    /// leaves the variable unset in the container, not empty. Nor is it in
    /// the container's configuration, so `docker inspect` does not show it.
    ///
    /// What this cannot do is keep it from the run's own processes. The
    /// value is in the container's environment, as said above, and the
    /// harness holds it. Whether what the harness starts inherits it is the
    /// harness's doing, and it was measured once, narrowly: on 2026-12-02 an
    /// HQ probe ran Claude Code 2.1.331 under
    /// `--dangerously-skip-permissions` — not under nunki's own flags — and
    /// the `bash` the harness started carried `ANTHROPIC_API_KEY` but not
    /// `CLAUDE_CODE_OAUTH_TOKEN`: the subscription token was in the
    /// harness's own `/proc/<pid>/environ` only, so a process reading its
    /// own environment did not find it. Another version or other flags may
    /// differ. Either way it stays readable by any process of the same uid
    /// through the harness's `/proc/<pid>/environ`, which is how the code
    /// under test can still read it: the conclusion does not change. SPEC
    /// 4.3 still says the broader thing, that what the agent starts
    /// inherits the token; that sentence is the owner's to narrow.
    pub fn passing_secret(mut self, name: &str, value: &str) -> Self {
        self.secrets.insert(name.to_string(), value.to_string());
        self
    }

    /// Say what the run's command line carries — its session id — so that
    /// liveness can tell the run from whatever else has taken its pid.
    pub fn identified_by(mut self, session: &str) -> Self {
        self.identity = Some(session.to_string());
        self
    }

    /// The pid file a run publishes, named after its log — which is named
    /// after the session.
    fn pid_file(log: &Path) -> String {
        format!("{RUN_DIR}/{}.pid", Self::run_of(log))
    }

    /// What names a run inside the container: its log's stem, which is its
    /// session — the pid file's name, and the value of [`RUN_TAG`].
    fn run_of(log: &Path) -> String {
        log.file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "run".to_string())
    }

    /// Stop whatever the run whose log is `log` left running in the
    /// container once it has ended: every process still carrying its
    /// [`RUN_TAG`] ([`reap_script`]). Returns the pids it signalled, or
    /// `None` when the container is not running — stopped, gone or frozen,
    /// nothing in it can outlive the run, or nothing can be asked.
    ///
    /// The run itself has ended: the caller asks only then. A mutation
    /// campaign in the same container carries its own tag, and is never one
    /// of the run's.
    pub fn reap(&self, container: &str, log: &Path) -> io::Result<Option<Vec<u32>>> {
        match self.engine.liveness(&self.project, container) {
            Ok(Liveness::Running) => {}
            Ok(_) => return Ok(None),
            Err(e) => return Err(io::Error::other(e)),
        }
        let out = self.in_container(&[SYSTEM_SHELL, "-c", &reap_script(&Self::run_of(log))])?;
        let Some(said) = out
            .stdout
            .lines()
            .find_map(|line| line.trim().strip_prefix(REAPED))
        else {
            return Err(io::Error::other(format!(
                "the check for what the run left behind did not run in the container ({}): {}",
                out.status,
                out.stderr.trim()
            )));
        };
        Ok(Some(
            said.split_whitespace()
                .filter_map(|pid| pid.parse().ok())
                .collect(),
        ))
    }

    /// Stop every process in the container carrying the [`RUN_TAG`] of the
    /// run whose log is `log` — whatever started it, at whatever depth —
    /// and then ask the container, apart from the stop, what still carries
    /// it ([`left_script`]).
    ///
    /// By the tag and never by a pid: a recorded pid is one process, and a
    /// script told to end leaves its children reparented and running. The
    /// stop is [`reap_script`]'s, `TERM` then `KILL`.
    ///
    /// Asked again because a stop that was sent is not a stop that took: a
    /// process can ignore `TERM`, outlast the rounds of `KILL`, or have been
    /// started meanwhile. And every step that could not be put is said as
    /// such ([`Halt::Unknown`]), never as "nothing left".
    ///
    /// Beside [`Spawner::signal`] rather than in it: that one is what stops a
    /// harness run — `nunki mission stop --now`, the emergency brake — and it
    /// keeps doing exactly what it did.
    pub fn halt(&self, container: &str, log: &Path) -> Halt {
        match self.engine.liveness(&self.project, container) {
            Ok(Liveness::Running) => {}
            Ok(Liveness::Paused) => return Halt::Paused,
            Ok(Liveness::Exited(code)) => {
                return Halt::NotRunning(format!("container {} exited ({code})", short(container)));
            }
            Ok(Liveness::Gone) => {
                return Halt::NotRunning(format!(
                    "the engine no longer knows container {}",
                    short(container)
                ));
            }
            Err(e) => return Halt::Unknown(format!("the engine did not answer: {e}")),
        }
        let run = Self::run_of(log);
        let signalled = match self.said(&reap_script(&run), REAPED) {
            Ok(pids) => pids,
            Err(why) => return Halt::Unknown(format!("the stop {why}")),
        };
        match self.said(&left_script(&run), LEFT) {
            Ok(left) if left.is_empty() => Halt::Done { signalled },
            Ok(left) => Halt::Left(left),
            Err(why) => Halt::Unknown(format!("the check after the stop {why}")),
        }
    }

    /// Run `script` in the container and read the pids it printed after
    /// `word`, or say why that could not be done.
    fn said(&self, script: &str, word: &str) -> Result<Vec<u32>, String> {
        let out = self
            .in_container(&[SYSTEM_SHELL, "-c", script])
            .map_err(|e| format!("could not be put: the engine did not answer: {e}"))?;
        let Some(pids) = out
            .stdout
            .lines()
            .find_map(|line| line.trim().strip_prefix(word))
        else {
            let said = out.stderr.trim();
            return Err(if said.is_empty() {
                format!("did not run in the container ({})", out.status)
            } else {
                format!("did not run in the container ({}): {said}", out.status)
            });
        };
        // Each pid once, in the order first said: the check prints what each
        // of its two looks found, and a process both found is one process.
        let mut said: Vec<u32> = Vec::new();
        for pid in pids.split_whitespace().filter_map(|pid| pid.parse().ok()) {
            if !said.contains(&pid) {
                said.push(pid);
            }
        }
        Ok(said)
    }

    /// The host-side command that runs `cmd` in the container.
    ///
    /// The wrapper publishes the in-container pid and then `exec`s, so the
    /// pid it wrote is the harness's own and not a shell's. Arguments travel
    /// as arguments — `"$@"` — so nothing has to be quoted into a script.
    pub fn command(&self, cmd: &CommandSpec, log: &Path) -> CommandSpec {
        let mut options = vec!["-w".to_string(), cmd.cwd.display().to_string()];
        // Tagged, so that what the run leaves behind can be found once it
        // ends ([`ContainerSpawner::reap`]).
        options.push("-e".to_string());
        options.push(format!("{RUN_TAG}={}", Self::run_of(log)));
        for (key, value) in &cmd.env {
            options.push("-e".to_string());
            options.push(format!("{key}={value}"));
        }
        for name in self.secrets.keys() {
            options.push("-e".to_string());
            options.push(name.clone());
        }
        let mut argv = Vec::new();
        argv.extend([
            "sh".to_string(),
            "-c".to_string(),
            "echo $$ > \"$0\"; exec \"$@\"".to_string(),
            Self::pid_file(log),
            cmd.program.clone(),
        ]);
        argv.extend(cmd.args.iter().cloned());
        let mut client =
            self.engine
                .detached_command(&self.file, &self.project, &self.service, &options, &argv);
        client.env.extend(self.secrets.clone());
        client
    }

    fn in_container(&self, argv: &[&str]) -> io::Result<crate::engine::ExecOutput> {
        let owned: Vec<String> = argv.iter().map(|a| a.to_string()).collect();
        self.engine
            .exec(&self.file, &self.project, &self.service, &owned)
            .map_err(io::Error::other)
    }

    /// Remove the pid file a run of this name would publish, before the run
    /// is started.
    ///
    /// The name is the log's stem, and a mutation campaign's log is named
    /// after its content's fingerprint: a second campaign on the same
    /// content — `nunki mission mutants --again` — publishes to the same
    /// file. The proof container is lifted only when it is down
    /// ([`crate::exec`]), so its tmpfs, and the first campaign's file in it,
    /// outlive the first campaign. Left there, [`Spawner::spawn`] could read
    /// the first campaign's pid before the second's wrapper wrote its own,
    /// and the second was read back at once as ended with nothing in its
    /// log. Removed here, whether the earlier run ended, was killed, or its
    /// container was left up, nothing [`Self::read_pid`] finds is older than
    /// this spawn.
    ///
    /// By the system's `PATH` and shell ([`SYSTEM_PATH`]): an `rm` an agent
    /// dropped on the container's own `PATH` could leave the file in place
    /// and say it had not.
    fn clear_pid_file(&self, log: &Path) -> io::Result<()> {
        let file = Self::pid_file(log);
        let out = self.in_container(&[
            SYSTEM_SHELL,
            "-c",
            &format!("PATH={SYSTEM_PATH}; rm -f -- \"$0\""),
            &file,
        ])?;
        if out.ok() {
            return Ok(());
        }
        let said = out.stderr.trim();
        let what = format!(
            "the run's pid file {file} could not be cleared in the container before it \
             started ({}), so the pid read there could be an earlier run's",
            out.status
        );
        Err(io::Error::other(if said.is_empty() {
            what
        } else {
            format!("{what}: {said}")
        }))
    }

    fn read_pid(&self, log: &Path) -> io::Result<Option<u32>> {
        let file = Self::pid_file(log);
        let out = self.in_container(&["cat", &file])?;
        if !out.ok() {
            return Ok(None);
        }
        Ok(out.stdout.trim().parse().ok())
    }
}

impl Spawner for ContainerSpawner {
    fn spawn(&self, cmd: &CommandSpec, log: &Path) -> io::Result<Spawned> {
        self.clear_pid_file(log)?;
        let client = self.command(cmd, log);
        // The client runs on the host so that its stdout — the harness's
        // structured output — lands in a file `nunki` can read.
        self.host.spawn(&client, log)?;

        let container = self
            .engine
            .container_of(&self.file, &self.project, &self.service)
            .map_err(io::Error::other)?
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("service {:?} has no container", self.service),
                )
            })?;

        // Wait for the wrapper to publish its pid rather than record the
        // client's: a run whose pid we cannot learn is a run we could not
        // stop, and that must fail here, loudly, not later.
        let deadline = Instant::now() + self.patience;
        loop {
            if let Some(pid) = self.read_pid(log)? {
                return Ok(Spawned {
                    pid: Some(pid),
                    container,
                });
            }
            if Instant::now() >= deadline {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the run never published its process id in the container",
                ));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Alive **and still the same process** — or an admission that the
    /// question could not be put.
    ///
    /// `kill -0` alone is not enough here: process ids inside a container are
    /// low and recycled within seconds, so an unrelated `exec` becomes pid 7
    /// and a dead run reads as running. Measured — a finished run reported
    /// itself alive because the very shell asking the question had taken its
    /// number. So the identity is checked too: the harness's command line
    /// carries the session id `nunki` imposed on it, and nothing else in the
    /// container does — the wrapper `exec`s the harness, so what the kernel
    /// reports for that pid is the harness's own command line. Against a
    /// real Claude Code run, the session id is in `/proc/<pid>/cmdline` for
    /// the whole run and gone the moment it ends.
    ///
    /// The other half is knowing when **not** to answer. Every step here can
    /// fail for a reason that has nothing to do with the run — the container
    /// is gone, the engine is not running, the profile was taken down — and
    /// each of those used to come back as `false`, which the adapter reads
    /// as "the harness died". So the engine is asked about the container
    /// first (SPEC 4.2, it is the authority), and the check itself reports
    /// by printing a word rather than by an exit code no failure can be
    /// told apart from.
    fn alive(&self, spawned: &Spawned) -> io::Result<Presence> {
        let Some(pid) = spawned.pid else {
            return Ok(Presence::Unknown(
                "the run recorded no process id, so nothing can be asked about it".into(),
            ));
        };
        if spawned.container.is_empty() {
            return Ok(Presence::Unknown(
                "the run recorded no container, so the engine cannot be asked about it".into(),
            ));
        }
        match self.engine.liveness(&self.project, &spawned.container) {
            Ok(Liveness::Running) => {}
            // Asked before the probe, because the probe cannot run: the
            // engine refuses to exec into a frozen container outright
            // ("Container … is paused, unpause the container before exec"),
            // and that refusal would arrive here as
            // `Unknown` — a silence about a run whose state is perfectly
            // known.
            Ok(Liveness::Paused) => return Ok(Presence::Paused),
            Ok(Liveness::Exited(code)) => {
                return Ok(Presence::Vanished(format!(
                    "container {} exited ({code}) and took the run with it",
                    short(&spawned.container)
                )));
            }
            // The engine no longer knows it: a machine that slept, an engine
            // restarted without its containers, a profile taken down (SPEC
            // 4.2 names the first two). An engine that could not be reached
            // is not this: the adapter answers it with an error, which lands
            // in the arm below as `Unknown`.
            Ok(Liveness::Gone) => {
                return Ok(Presence::Vanished(format!(
                    "the engine no longer knows container {}",
                    short(&spawned.container)
                )));
            }
            Err(e) => return Ok(Presence::Unknown(format!("the engine did not answer: {e}"))),
        }
        let check = match &self.identity {
            Some(session) => format!(
                "if tr '\\0' ' ' < /proc/{pid}/cmdline 2>/dev/null | grep -q -- {session}; \
                 then echo {IS_RUNNING}; else echo {HAS_ENDED}; fi"
            ),
            None => format!(
                "if kill -0 {pid} 2>/dev/null; then echo {IS_RUNNING}; else echo {HAS_ENDED}; fi"
            ),
        };
        let out = match self.in_container(&["sh", "-c", &check]) {
            Ok(out) => out,
            Err(e) => return Ok(Presence::Unknown(format!("the engine did not answer: {e}"))),
        };
        if out.stdout.contains(IS_RUNNING) {
            Ok(Presence::Running)
        } else if out.stdout.contains(HAS_ENDED) {
            Ok(Presence::Ended)
        } else {
            Ok(Presence::Unknown(format!(
                "the check did not run in the container ({}): {}",
                out.status,
                out.stderr.trim()
            )))
        }
    }

    fn signal(&self, spawned: &Spawned, signal: Signal) -> io::Result<()> {
        let Some(pid) = spawned.pid else {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the run has no process id",
            ));
        };
        let flag = format!("-{}", signal.name());
        // Through a shell, as the liveness probe above already is: `kill` is a
        // builtin every POSIX shell has, and **not** a binary every image
        // ships. On a Debian agent image, `exec … kill -INT 7` answers
        // `executable file not found in $PATH` and a status of 127, and no
        // signal is ever sent — while `sh -c 'kill -INT 7'` in the same
        // container works.
        //
        // Every signal `nunki` sends went through this line: `nunki mission
        // stop --now`, the emergency brake, and the terminate a mutation
        // campaign is given when it runs past its deadline. None of them
        // reached a run on an image without `procps`.
        //
        // The live test above did not catch it, and could not: it lifts an
        // Alpine container, where busybox provides `/bin/kill`. A guard
        // proved against an image that happens to ship the tool says nothing
        // about the image the product actually runs on.
        let kill = format!("kill {flag} {pid}");
        let out = self.in_container(&["sh", "-c", &kill])?;
        let pid = pid.to_string();
        if out.ok() {
            Ok(())
        } else {
            // The status always, and what the shell said only if it said
            // anything. A `kill` that fails often writes nothing at all, and an
            // error carrying only that stderr is an error whose whole message
            // is empty: `nunki mission stop --now` would answer `nunki: io:`
            // and nothing else, while the run goes on. The status is then the
            // only thing anyone knows, so it is the one thing that must never
            // be dropped — the same reading `alive` already makes just above.
            let said = out.stderr.trim();
            let what = format!("kill {flag} {pid} in the container failed ({})", out.status);
            Err(io::Error::other(if said.is_empty() {
                what
            } else {
                format!("{what}: {said}")
            }))
        }
    }
}

/// A container id short enough to read, as every engine prints it.
fn short(container: &str) -> &str {
    container.get(..12).unwrap_or(container)
}
