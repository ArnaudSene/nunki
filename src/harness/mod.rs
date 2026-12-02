//! The harness boundary (SPEC 4.3).
//!
//! A harness is the coding agent's runtime — Claude Code, Codex, OpenCode.
//! `nunki` never talks to one directly: it holds a `Box<dyn Harness>` and asks
//! it to launch a run, read its state, stop it. Everything that is specific
//! to a harness (command line, session resumption, structured output,
//! headless login, optional guards) lives behind this trait and nowhere
//! else. What is NOT here — role prompts, the mission protocol, gates, the
//! flow, the clone, the container — is handed in as arguments.

pub mod claude_code;
pub mod fake;
pub mod spawn;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The three agent roles of SPEC 2. The HQ and the human are not roles a
/// harness runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    Coder,
    Integrator,
    Security,
}

impl Role {
    /// Every role, for what must hold for each of them.
    pub const ALL: [Role; 3] = [Role::Coder, Role::Integrator, Role::Security];
}

/// Where a run works: the slot's tree and the mission folder, **as the
/// container sees them** — every path here is a container path, and nothing
/// on the host may be derived from one. The harness only needs paths; how
/// they are mounted is the engine's business (SPEC 4.1, mounts per profile).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    /// The slot's working tree inside the container.
    pub tree: PathBuf,
    /// Where the harness starts: a directory of `nunki`'s, **outside the
    /// tree**, read-only for the agent, holding only what the adapter
    /// declares in [`Harness::start`] (SPEC 4.3).
    ///
    /// The tree is the coder's work, and a branch carries it into every
    /// role's run. A harness loads configuration from the directory it starts
    /// in and from those above it — settings, hooks, MCP servers, an
    /// environment file its runtime may read — so a harness started in the
    /// tree loads the tree's files as its configuration. Started here, what
    /// it reads at start is what `nunki` put here, and nothing above it is
    /// the agent's to write.
    ///
    /// What this holds, and no more: the tree's files are never loaded as
    /// the harness's configuration. Code from the tree that runs in the same
    /// container — a build script, a test, the launch script — can still
    /// write to this role's own harness state while the run lasts; only
    /// separating the harness from the code it runs would close that. What
    /// such code writes reaches no other role and no other mission through
    /// two doors nunki keeps: the state is the role's and the mission framing's
    /// alone ([`crate::run::harness_volume`]), and the tree is brought back to
    /// its commit, its git directory disarmed, before another role or
    /// mission is handed it ([`crate::run::hand_tree`]).
    pub start: PathBuf,
    /// The mission folder inside the container: writable for what
    /// [`crate::compose::agent_writable`] gives the role, read-only for the
    /// rest (`MISSION.md`, `FOLLOWUP_HQ.md`, `MUTANTS.triage.json` for the
    /// integrator and the security agent, and `PR.md` for the security
    /// agent).
    pub mission_dir: PathBuf,
}

/// What a run is asked to do: one lot, or a retry of one (SPEC 4.3, "un run
/// par lot").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRequest {
    pub role: Role,
    pub workspace: Workspace,
    /// Identifier of the lot this run works on, from the mission header.
    pub lot: String,
    /// Which attempt this is for that lot, starting at 1.
    pub attempt: u32,
    /// Resume this harness session instead of starting a fresh one. The
    /// identifier is chosen by `nunki` at the first launch and imposed on the
    /// harness, never read back from it.
    pub session: SessionId,
    /// Whether `session` already exists on the harness side.
    pub resume: bool,
    /// Where the harness's structured output is written, **as `nunki` sees it**
    /// — a host path, unlike everything in [`Workspace`]. It cannot be in the
    /// mission folder: that is mounted read-only but for the agent's own
    /// files (SPEC
    /// 4.1), and a run in a container could not write there at all.
    pub runs_dir: PathBuf,
}

/// One line of a run, as a human reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// What kind of thing happened, in one word, for a reader skimming.
    pub kind: LineKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// The run starting, and what it was told.
    Start,
    /// The agent's own words.
    Said,
    /// A tool the agent used.
    Did,
    /// How the run ended.
    Ended,
    /// Something `nunki` could not read. Kept, and marked, because a log
    /// rendered by dropping what the reader did not expect hides the run
    /// that went wrong.
    Unread,
    /// Something `nunki` read and chose not to print, counted and said once.
    ///
    /// The distinction from [`Unread`](LineKind::Unread) is the whole point:
    /// "I could not read this" and "I read this and it is not worth a line"
    /// are different facts, and a renderer that says neither is a renderer
    /// the reader cannot calibrate.
    Noted,
}

/// A harness session identifier, chosen by `nunki`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionId(pub String);

/// Handle on a launched run. Persistable: the engine writes it to its state
/// so a restarted `nunki` can re-derive whether the run is alive (SPEC 4.2,
/// "la reprise re-dérive avant de décider").
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunHandle {
    pub session: SessionId,
    /// Container the run lives in, as named by the container engine; empty
    /// for a local run.
    pub container: String,
    /// Process id of the harness, when known.
    pub pid: Option<u32>,
    /// Where the harness's structured output is written, as `nunki` sees it.
    pub log: PathBuf,
}

/// Why a run ended. The distinction is what SPEC 4.3 and 4.5 are built on:
/// a harness failure is replayed and consumes neither an attempt nor a
/// volet; a mission failure does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// The run ended on its own, having done what it could; whether the lot
    /// is actually done is read from the journal and the verdict, not from
    /// here.
    Finished(Usage),
    /// Quota, expired token, network, harness crash. Not the mission's fault.
    HarnessFailure(Fault),
    /// The run was stopped by `nunki` (stall observed, human `stop`/`kill`) or
    /// left without honouring the run contract. The mission's fault.
    MissionFailure(String),
}

/// Why the harness failed, and whether waiting can mend it (SPEC 4.3).
///
/// Decided where the harness's own answer is read — its status code, its
/// words — because that is the only place the difference exists: a 401
/// whose text says something else would read downstream as a quota, and the
/// human would learn about a revoked token six hours later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fault {
    pub why: String,
    /// The harness could not authenticate: a token expired or revoked, a
    /// session logged out. No wait mends that, so it goes to the human at
    /// once rather than being waited out.
    pub authentication: bool,
}

impl Fault {
    /// A failure that may pass by itself: quota, network, a crash.
    pub fn transient(why: impl Into<String>) -> Self {
        Self {
            why: why.into(),
            authentication: false,
        }
    }

    /// A failure only a human can mend.
    pub fn authentication(why: impl Into<String>) -> Self {
        Self {
            why: why.into(),
            authentication: true,
        }
    }
}

/// What a run consumed, as the harness reports it. Counted against the
/// per-mission cap of SPEC 7, in tokens — never in money (SPEC 4.3,
/// subscription only).
///
/// Four kinds, as Claude Code reports them (measured on v2.1.266), because
/// the two it is tempting to keep are the smallest: the cache reads are
/// usually most of a run's volume.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// Tokens written to the prompt cache.
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    /// Tokens read back from it.
    #[serde(default)]
    pub cache_read_input_tokens: u64,
}

impl Usage {
    /// All four kinds, summed: what `max_tokens` is compared with.
    pub fn total(&self) -> u64 {
        self.input_tokens
            .saturating_add(self.output_tokens)
            .saturating_add(self.cache_creation_input_tokens)
            .saturating_add(self.cache_read_input_tokens)
    }

    pub fn add(&mut self, other: &Usage) {
        self.input_tokens = self.input_tokens.saturating_add(other.input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(other.output_tokens);
        self.cache_creation_input_tokens = self
            .cache_creation_input_tokens
            .saturating_add(other.cache_creation_input_tokens);
        self.cache_read_input_tokens = self
            .cache_read_input_tokens
            .saturating_add(other.cache_read_input_tokens);
    }
}

/// Current state of a launched run (SPEC 4.3: two states, plus the stall
/// checks that the engine derives from [`Progress`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    Running(Progress),
    /// Frozen by a human, exactly where they froze it. Neither running nor
    /// finished, and saying either would be a lie the human would act on.
    Paused(Progress),
    Finished(Outcome),
}

/// Signals a liveness check reads without asking the agent (SPEC 4.3, the
/// 15-minute check). All counters are monotonic since launch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progress {
    /// Structured events the harness emitted so far.
    pub events: u64,
    /// Tool calls made so far.
    pub tool_calls: u64,
    /// Length of the longest run of identical consecutive tool calls seen.
    pub longest_repeat: u32,
}

/// What a harness needs on the container side (SPEC 4.3, `provision()`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Provisioning {
    /// Shell commands that put the harness in the image, run **as the agent**
    /// in a layer `nunki` generates on top of the stack's image. They belong to
    /// the adapter and not to the project: a stack fragment describes a
    /// stack, and changing harness must not mean editing every project's
    /// Dockerfile.
    pub install: Vec<String>,
    /// What must be on the agent's `PATH` afterwards. `nunki check` looks for
    /// it rather than assuming the install worked.
    pub binary: String,
    /// Directories to prepend to `PATH` for the agent, when the install puts
    /// the binary somewhere a login shell would not look.
    pub path: Vec<String>,
    /// Directory the harness keeps its config and sessions in; mounted as a
    /// named volume per slot so session resumption survives a rebuild.
    pub config_dir: Option<PathBuf>,
    /// Domains the harness itself must reach (the model API). Added to the
    /// role's allowlist by the engine (SPEC 4.1 bis, rule 6).
    pub domains: Vec<String>,
}

/// Harness-side guards that double the container/git restrictions (SPEC
/// 3.2). Passed at invocation, never written into the slot (SPEC 3.3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuardSetup {
    /// Extra command-line arguments to pass at launch.
    pub args: Vec<String>,
}

/// How a role's prompt is handed to the harness (SPEC 4.3, `expose(role)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exposure {
    /// Appended to the system prompt from a file.
    SystemPromptFile(PathBuf),
    /// Given as the first user message.
    UserMessage(String),
}

#[derive(Debug, thiserror::Error)]
pub enum HarnessError {
    #[error("launch failed: {0}")]
    Launch(String),
    #[error("unknown run: {0:?}")]
    UnknownRun(SessionId),
    /// The run could not be reached, and that is not a verdict on it. A
    /// container taken down, an engine that did not answer: `nunki` says it
    /// does not know rather than call the agent dead (SPEC 4.2).
    #[error("the run cannot be reached: {0}")]
    Unreachable(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

/// The contract every harness adapter implements. See the module docs.
pub trait Harness: Send + Sync {
    /// The environment variable this harness reads its long-lived token
    /// from. Harness-specific knowledge, so it lives here and nowhere else:
    /// an Anthropic subscription and an OpenAI one are not passed the same
    /// way (SPEC 4.3).
    fn token_env(&self) -> &'static str;

    /// Stable name, used in `nunki.yaml` and in the state.
    fn name(&self) -> &'static str;

    /// What the container must carry for this harness to run.
    fn provision(&self) -> Provisioning;

    /// Start a headless run for `request`. Returns a persistable handle.
    fn launch(
        &self,
        request: &RunRequest,
        guards: &GuardSetup,
        exposure: &Exposure,
    ) -> Result<RunHandle, HarnessError>;

    /// Read the run's state from what the container exposes: structured
    /// output and exit code first, a terminal pane only as a last resort.
    fn state(&self, handle: &RunHandle) -> Result<RunState, HarnessError>;

    /// End the current turn properly (for Claude Code, `SIGINT`, not
    /// `SIGTERM`), so the agent can write its resume block.
    fn stop(&self, handle: &RunHandle) -> Result<(), HarnessError>;

    /// What a finished run spent, if the harness says — whatever the run
    /// concluded: a run that fell for a quota spent tokens too, and a cap
    /// that only counted the runs that succeeded would undercount the ones
    /// that cost the most (SPEC 7). The default is that it does not say.
    fn usage(&self, _handle: &RunHandle) -> Option<Usage> {
        None
    }

    /// How long a finished run worked, if the harness says — whatever it
    /// concluded, as [`Harness::usage`]: what `max_work_hours` counts
    /// (SPEC 7). The default is that it does not say, and the run is then
    /// counted as untimed, never as zero.
    fn duration(&self, _handle: &RunHandle) -> Option<std::time::Duration> {
        None
    }

    /// How far the subscription's two windows are used — five hours and a
    /// week — as this run's own stream last said (SPEC 4.3). The run's, so
    /// the account's: a coder on one token and a supervisor on another are
    /// two measures. The default is that the harness does not say, and then
    /// `nunki` says "not measured", never zero.
    fn windows(&self, _handle: &RunHandle) -> Option<crate::consumption::Windows> {
        None
    }

    /// Optional: guards this harness can add on top of the container and
    /// git ones. The default is none, and that is a complete answer.
    /// Turn a run's own structured stream into lines a human reads.
    ///
    /// The shape of that stream is the harness's and nobody else's — which
    /// is why `nunki logs` asks for it here rather than parsing JSON of its own
    /// (SPEC 4.3). A line the adapter does not recognise is **kept**, not
    /// dropped: a log rendered by throwing away what the reader did not
    /// expect is a log that hides exactly the run that went wrong.
    fn readable(&self, text: &str) -> Vec<Line>;

    fn guards(&self, _role: Role) -> GuardSetup {
        GuardSetup::default()
    }

    /// How this harness prefers to receive a role prompt.
    fn expose(&self, role: Role, prompt_file: PathBuf) -> Exposure;

    /// What this harness must find in [`Workspace::start`], the directory
    /// it starts in — and nothing else will be there (SPEC 4.3, 4.1).
    ///
    /// The adapter's knowledge, as [`Provisioning::config_dir`] is: which
    /// file of the tree this harness reads as the project's rules, and under
    /// which name. Only links into the workspace, never a file of the
    /// adapter's own: what the harness is given to read at start is the
    /// project's rules and none of the tree's configuration files, and a
    /// link is all that takes.
    /// The default is nothing, and then the rules reach the agent through
    /// its role prompt alone.
    fn start(&self, _workspace: &Workspace) -> Vec<StartLink> {
        Vec::new()
    }
}

/// One entry of the directory a harness starts in: a link named `name`,
/// leading to `target`, a path as the container sees it ([`Workspace`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartLink {
    pub name: String,
    pub target: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error(
        "{0:?} is not a name a harness's start directory can hold: one plain file name, \
         no separator, not `.` or `..`"
    )]
    Name(String),
    #[error(
        "{0} is in the directory the harness starts in, and nunki did not put it there: \
         the harness would read it — remove it, nunki puts back what it needs at every launch"
    )]
    Foreign(PathBuf),
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
}

/// Make `dir`, on the host, hold exactly `links` and nothing else: the
/// directory a harness starts in, mounted read-only into the agent's
/// container at [`Workspace::start`] (SPEC 4.3).
///
/// Every launch rewrites the links it declares, so a link an older `nunki`
/// pointed elsewhere is put right. Anything else in the directory is
/// refused rather than removed: the directory is `nunki`'s, under the
/// project's home and never mounted writable, so an entry it does not know
/// is a human's, and `nunki` never deletes a file it did not create (SPEC
/// 3.3). It is refused because the harness would read it.
pub fn prepare_start(dir: &Path, links: &[StartLink]) -> Result<(), StartError> {
    for link in links {
        let plain = !link.name.is_empty()
            && link.name != "."
            && link.name != ".."
            && !link.name.contains('/')
            && !link.name.contains('\0');
        if !plain {
            return Err(StartError::Name(link.name.clone()));
        }
    }
    std::fs::create_dir_all(dir).map_err(|e| StartError::Io(dir.to_path_buf(), e))?;
    let entries = std::fs::read_dir(dir).map_err(|e| StartError::Io(dir.to_path_buf(), e))?;
    for entry in entries {
        let entry = entry.map_err(|e| StartError::Io(dir.to_path_buf(), e))?;
        let path = entry.path();
        let declared = links.iter().any(|l| *entry.file_name() == *l.name);
        let is_link = path.symlink_metadata().is_ok_and(|m| m.is_symlink());
        if !declared || !is_link {
            return Err(StartError::Foreign(path));
        }
        std::fs::remove_file(&path).map_err(|e| StartError::Io(path.clone(), e))?;
    }
    for link in links {
        let path = dir.join(&link.name);
        std::os::unix::fs::symlink(&link.target, &path).map_err(|e| StartError::Io(path, e))?;
    }
    Ok(())
}
