//! The container-engine boundary (SPEC 4.2).
//!
//! `nunki` generates the Compose file itself (see [`crate::compose`]) and an
//! engine adapter runs it. The boundary is not minuscule: the 4.2 table lists
//! what genuinely differs between `docker compose` and `podman-compose`, and
//! everything on that list lives behind [`Dialect`] and [`Engine`], nowhere
//! else. Docker is the first version's only target; Podman is documented and
//! second.

pub mod cli;
pub mod docker;
pub mod fake;
pub mod local;
pub mod routed;
pub mod spawn;

use std::path::{Path, PathBuf};

/// How a service says "share that service's network namespace" — the first
/// line of the 4.2 engine table, and the one the firewall doctrine rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Netns {
    /// Docker Compose: `service:<name>`, resolved by Compose itself.
    Service,
    /// podman-compose: only `container:<name>`, so the generated container
    /// name has to be known in advance.
    Container,
}

/// What an engine does differently. Held by the adapter, read by the
/// generator; no other module knows an engine exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialect {
    pub netns: Netns,
    /// The name the host answers to from inside a container, when a mission
    /// declares it (SPEC 4.1 bis, rule 5).
    pub host_alias: String,
    /// A user-namespace mode the engine needs, if any (Podman rootless).
    pub userns: Option<String>,
}

impl Dialect {
    /// The value of `network_mode:` for a service joining `service`'s
    /// namespace, in `project`.
    pub fn netns_ref(&self, project: &str, service: &str) -> String {
        match self.netns {
            Netns::Service => format!("service:{service}"),
            // Compose names a container `<project>-<service>-<index>`; the
            // index is 1 for a service with no replicas.
            Netns::Container => format!("container:{project}-{service}-1"),
        }
    }
}

/// What the engine says about a container, which is the authority `nunki` asks
/// on restart before believing its own state (SPEC 4.2, "la reprise
/// re-dérive avant de décider").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Liveness {
    Running,
    /// Frozen by `nunki mission pause`: the process is there and makes no
    /// progress. Its own answer, because reporting it as running would tell a
    /// stall check that an agent stopped thinking, and reporting it as gone
    /// would tell the human their run died (measured: a paused container
    /// answers `Running=true Paused=true`, and `exec` into one is refused
    /// outright).
    Paused,
    /// It exists and is not running; the code is what the engine reports.
    Exited(i64),
    /// The engine knows nothing about it — a rebuilt machine, a pruned
    /// engine, a slot removed. Said only by the engine the container was
    /// lifted on ([`routed`]): another engine not knowing it says nothing
    /// about it.
    Gone,
}

/// A container the engine reports up — running, paused or restarting — and
/// what it mounts: what `nunki slot rebuild --slot` asks before it reads a
/// slot's tree (SPEC 4.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Writer {
    pub id: String,
    /// The Compose service it backs, empty when it carries no such label.
    pub service: String,
    /// Every mount it holds, by where it lands in the container.
    pub mounts: Vec<Mounted>,
}

/// One mount of a container, as nunki reads it: where it lands **in the
/// container**, and whether the container can write it. The host path it
/// comes from is not read: engines name it each their own way (Docker
/// Desktop under its own prefixes), and a guard resting on it would fail
/// open on a name it does not recognise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mounted {
    pub destination: PathBuf,
    pub writable: bool,
}

/// A container of a Compose project, as the engine lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    pub id: String,
    /// The service it backs.
    pub service: String,
    /// The digest nunki labelled it with when it lifted it from a services
    /// file ([`crate::compose::services::LABEL`]), or `None` when it carries
    /// none — a container nunki wrote itself, or one lifted before the label
    /// existed.
    pub digest: Option<String>,
}

/// A named volume of a Compose project ([`Engine::project_volumes`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectVolume {
    /// The engine's name for it, which is what removes it. Compose prefixes
    /// a volume it creates with the project's name.
    pub name: String,
    /// The name the profile declared it under: what tells nunki's own
    /// volumes apart from the project services' ones.
    pub key: String,
}

/// The output of a command run in a container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecOutput {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ExecOutput {
    pub fn ok(&self) -> bool {
        self.status == 0
    }
}

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("{verb} failed ({status}){}: {stderr}", on(at))]
    Command {
        verb: &'static str,
        status: String,
        stderr: String,
        /// The endpoint the command was sent to, when nunki pinned it there
        /// ([`Engine::at`]): what a failure names, so that "the engine did
        /// not answer" says which engine. Empty when it went wherever the
        /// machine's configuration pointed.
        at: String,
    },
    #[error("no container for service {0:?} in project {1:?}")]
    NoContainer(String, String),
    #[error("the engine's answer could not be read: {0}")]
    Unreadable(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Where an engine answers now, as [`Engine::endpoint`] says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Endpoint {
    /// Every call about a slot lifted now can be sent here again, with the
    /// same security: the engine's own spelling, opaque to nunki, which it
    /// hands back to [`Engine::at`].
    At(String),
    /// The engine answers, but where it answers cannot be recorded without
    /// losing what secures it — a `tcp://` address whose TLS lives in the
    /// environment, not in the address. A slot lifted now is not pinned,
    /// and this says why, for the launch to say once.
    Unpinned(String),
    /// The engine has no such notion (the local engine): never pinned.
    Nowhere,
}

/// How a failed command names the endpoint it was pinned to, if any.
fn on(at: &str) -> String {
    if at.is_empty() {
        String::new()
    } else {
        format!(" on the engine at {at}")
    }
}

/// Everything `nunki` asks of a container engine, and nothing more.
///
/// What is deliberately absent: building images, pulling, pruning, and
/// anything resembling orchestration. `nunki` orchestrates; the engine runs
/// containers.
pub trait Engine: Send + Sync {
    fn name(&self) -> &'static str;

    fn dialect(&self) -> &Dialect;

    /// Bring a profile up and wait until every service is started and, where
    /// declared, healthy. A firewall that never becomes healthy is an agent
    /// that never starts (SPEC 4.1 bis, rule 2), and this is where that is
    /// enforced.
    fn up(&self, file: &Path, project: &str) -> Result<(), EngineError>;

    /// Freeze named services where they are, and unfreeze them exactly there.
    ///
    /// The container, not a hook the agent could ignore (SPEC 4.3, "les trois
    /// gestes de l'humain sur un agent"). Nothing is lost: the processes are
    /// suspended by the engine. A model call in flight may time out during a
    /// long freeze, and the harness replays it.
    fn pause(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError>;

    fn unpause(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError>;

    /// The emergency brake: the containers are killed, nothing is waited for.
    ///
    /// Unlike [`stop`](Engine::stop), which asks and gives time, and unlike
    /// [`down`](Engine::down), which takes the project with it. What is
    /// killed here is the agent's pair; the project's services keep running.
    fn kill(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError>;

    /// Stop and remove named services, leaving everything else in the project
    /// running. This is how a profile switch happens: the previous agent and
    /// its sidecar go, the project's services stay up with the state the
    /// integrator left in them (SPEC 4.2, "les services sont levés une fois
    /// par slot").
    fn stop(&self, file: &Path, project: &str, services: &[&str]) -> Result<(), EngineError>;

    /// Take the whole project down. `volumes` also deletes its named volumes,
    /// which is the only destructive thing an engine adapter can do.
    fn down(&self, file: &Path, project: &str, volumes: bool) -> Result<(), EngineError>;

    /// Run a command in a service's container and wait for it.
    fn exec(
        &self,
        file: &Path,
        project: &str,
        service: &str,
        argv: &[String],
    ) -> Result<ExecOutput, EngineError>;

    /// The container backing a service, if the engine has one.
    fn container_of(
        &self,
        file: &Path,
        project: &str,
        service: &str,
    ) -> Result<Option<String>, EngineError>;

    /// Ask the engine about a container of Compose project `project`, by
    /// name or id. The project says which engine to ask ([`routed`]).
    fn liveness(&self, project: &str, container: &str) -> Result<Liveness, EngineError>;

    /// Every container of the Compose project `project`, running or not.
    fn containers(&self, project: &str) -> Result<Vec<Container>, EngineError>;

    /// The containers of the Compose project `project` that are up —
    /// running, paused or restarting, never one that has exited — and, for
    /// each, every mount it holds: where the mount lands **in the
    /// container** ([`Mounted::destination`]) and whether the container can
    /// write it. The host path a mount comes from is not read ([`Mounted`]
    /// says why). Whether one of them can write a given tree is the
    /// caller's to decide; this only reports.
    fn writers(&self, project: &str) -> Result<Vec<Writer>, EngineError>;

    /// The command line a human runs to stop `container` and keep it, as
    /// data: what a refusal names when a container must be down first.
    /// Never run by nunki itself.
    fn stopping(&self, project: &str, container: &str) -> crate::harness::spawn::CommandSpec;

    /// Stop and remove containers by id, and **never** a volume: not a named
    /// one, which holds what a profile switch must keep, and not an
    /// anonymous one either, which an image's `VOLUME` makes on its own.
    fn remove(&self, project: &str, containers: &[String]) -> Result<(), EngineError>;

    /// The command line a human runs to remove `container` and none of its
    /// volumes, as data: what a message names as the way out when a
    /// service's container no longer starts. Never run by nunki itself.
    fn removal(&self, project: &str, container: &str) -> crate::harness::spawn::CommandSpec;

    /// Remove the named volume `name`: `Ok(true)` when it was removed,
    /// `Ok(false)` when the engine has no volume by that name — a slot reset
    /// before its first run has none, and that is not a failure. A volume a
    /// container still mounts is an error, and said as one.
    fn remove_volume(&self, project: &str, name: &str) -> Result<bool, EngineError>;

    /// Every named volume of Compose project `project`, as the engine names
    /// it and as the profile declared it ([`ProjectVolume`]). This is what a
    /// slot reset removes the slot's own volumes from, including those of a
    /// mission whose folder and state are gone, which no name derived from
    /// the HQ could find.
    fn project_volumes(&self, project: &str) -> Result<Vec<ProjectVolume>, EngineError>;

    /// The command line that would run `argv` in a service's container, as
    /// data. [`exec`](Engine::exec) runs it and waits; a caller that needs
    /// the process to outlive the call — a run — takes this and detaches it
    /// itself (see [`spawn::ContainerSpawner`]). Building it stays here:
    /// command construction is the adapter's, whoever executes it.
    /// `options` are the engine's own exec options — a working directory,
    /// environment — and they must precede the service name, or the engine
    /// reads them as part of the command.
    fn detached_command(
        &self,
        file: &Path,
        project: &str,
        service: &str,
        options: &[String],
        argv: &[String],
    ) -> crate::harness::spawn::CommandSpec;

    /// The endpoint this engine answers on **now**, as its own command line
    /// resolves it from the machine's configuration: an address nunki
    /// records for a slot when it lifts the slot's profile, and reads back
    /// for every later call about it ([`routed`]), or why it may not be.
    fn endpoint(&self) -> Result<Endpoint, EngineError>;

    /// This engine with every call sent to `endpoint`, whatever the
    /// machine's configuration says by the time it is made: the engine a
    /// slot was lifted on, asked again. An error for an engine that cannot
    /// be pinned, which never names an endpoint either.
    fn at(&self, endpoint: &str) -> Result<std::sync::Arc<dyn Engine>, EngineError>;
}
