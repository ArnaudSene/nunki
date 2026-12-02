//! The Claude Code adapter (SPEC 4.3), against the CLI as installed:
//! `claude -p` with `--output-format stream-json`, sessions imposed by `nunki`
//! with `--session-id` and resumed with `--resume`, a permission mode the
//! project declares and a prompt nobody ever waits for
//! (`--permission-mode <mode> --permission-prompts none`),
//! and **never `--bare`**: it skips `CLAUDE.md` and ignores the
//! subscription token, and the subscription is the only login (SPEC 4.3,
//! "L'abonnement, et rien d'autre").
//!
//! The shapes parsed here were captured from Claude Code 2.1.266 and kept
//! under `tests/fixtures/`; the live test against the installed CLI is
//! `#[ignore]`d because it spends the human's subscription.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde_json::Value;

use super::spawn::{CommandSpec, Presence, Signal, Spawned, Spawner};
use super::{
    Exposure, Fault, GuardSetup, Harness, HarnessError, Outcome, Progress, Provisioning, Role,
    RunHandle, RunRequest, RunState, StartLink, Usage, Workspace,
};

/// The settings this harness is launched with, as a JSON string —
/// `--settings` takes one or a file path, and the CLI reads the same
/// schema either way. There is **one** of these on a command line: two
/// `--settings` and only the last is read (an invalid path in the first
/// position goes unnoticed, in the second it stops the run). Anything else this adapter ever needs
/// to set goes in here, not in a second flag.
///
/// What it turns off is what the harness would otherwise add to a commit
/// message of its own accord: the `Co-Authored-By` trailer and the
/// session link. A commit's author says which role wrote it
/// (`nunki coder <coder@nunki.local>`), and the message's job is to say
/// what changed and why it had to.
///
/// That the author says so is not a given: with no identity set, a coder
/// commits under the identity a previous mission's integrator left in the
/// slot's config. It is `run.rs` that makes the line true, in the run's
/// environment — and turning the trailer off is only worth anything because
/// it does.
///
/// `role.rs` asks the agent for the same thing, and that is worth what
/// the agent's care is worth; this is the half the agent cannot get
/// wrong. Neither reaches a `Co-Authored-By` a model types into the body
/// by hand — the prompt is what covers that.
///
/// Three keys because the CLI has moved: `attribution.commitTrailers` is
/// the current one, `attribution.sessionUrl` turns off the session link,
/// and `includeCoAuthoredBy` is their deprecated ancestor — the CLI's own
/// words, read from the binary. An older image gets an older CLI, and a
/// key it does not know is ignored rather than refused, so naming all
/// three costs nothing and covers both.
///
/// `autoMode` tells the classifier of `--permission-mode auto` what the run
/// is and what it was asked (SPEC 3.2, 3.3 item 1), beside what the run's
/// message says ([`commit_ask`]). It is a convenience for one harness, not
/// a guard: the container and the gates stay the enforcement. Read from the
/// 2.1.331 binary:
///
/// - `autoMode` takes `allow`, `soft_deny`, `hard_deny` and `environment`,
///   each a list of strings, and only from user settings, `--settings` and
///   managed policy; in project and local settings, which a repository
///   controls, the CLI ignores it with a warning. That is why it lives here.
/// - `"$defaults"` is spelled so, and is the same placeholder in every
///   list: "include the literal string "$defaults" to inherit the built-in
///   rules at that position". A list that leaves it out *replaces* the
///   built-in entries, so both lists start with it. The built-in lists
///   (`claude auto-mode defaults`) hold no `"$defaults"` themselves.
/// - The built-in entries read `Label: text` in `allow` and
///   `**Label**: text` in `environment`; ours follow suit.
///
/// The allow rule covers staging and committing on the branch that is
/// checked out, and only when the run's message asks for it — the same
/// settings go to the security agent, whose message says it commits
/// nothing. It grants nothing that reaches a remote, no branch switch and no
/// history rewrite: those stay with the built-in rules. And it lifts only
/// the judgment that the commit itself is unwanted, never a built-in block
/// on what the commit carries: Security Test Removal, which the CLI judges
/// "at the git commit/push that carries it", still applies to the commit.
const SETTINGS: &str = concat!(
    r#"{"attribution":{"commitTrailers":false,"sessionUrl":false},"#,
    r#""includeCoAuthoredBy":false,"#,
    r#""autoMode":{"allow":["$defaults","#,
    r#""Mission Branch Commit: When the run's message says the owner asks this run to commit, "#,
    r#"`git add` and `git commit` in the run's working tree, on the branch that is checked out, "#,
    r#"are the work the owner asked for. This covers staging and committing only: not "#,
    r#"switching or creating a branch, not amending, rebasing or resetting, and nothing that "#,
    r#"reaches a remote. It lifts only the judgment that the commit itself is unwanted: it "#,
    r#"does not lift a built-in block on what the commit carries, such as Security Test "#,
    r#"Removal, which is still judged at that commit."],"#,
    r#""environment":["$defaults","#,
    r#""**nunki mission run**: This is an autonomous run in a container, with nobody to ask, "#,
    r#"on a mission branch the owner framed. Its commits stay on that branch, where nunki's "#,
    r#"gates judge them before any push, and only the owner pushes, from outside the container."]}}"#
);

/// What is fixed per project or per mission, not per run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The binary, `claude` unless the image puts it elsewhere.
    pub program: String,
    /// Model to request, or the CLI's default.
    pub model: Option<String>,
    /// Upper bound on agentic turns per run, or none.
    pub max_turns: Option<u32>,
    /// What the CLI does with a permission it would otherwise ask about
    /// (`--permission-mode`). Declared per project; `nunki` passes it through
    /// without checking the name, and the CLI refuses one it does not know.
    pub permission_mode: String,
    /// Where the harness keeps config and sessions (`CLAUDE_CONFIG_DIR`).
    /// In a container: a named volume per slot, set by the engine. `None`
    /// leaves the CLI to its own default — the human's login on this machine,
    /// which is what a local run and the live test want.
    pub config_dir: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            program: "claude".into(),
            model: None,
            max_turns: None,
            permission_mode: "auto".into(),
            config_dir: None,
        }
    }
}

pub struct ClaudeCode {
    config: Config,
    spawner: Box<dyn Spawner>,
}

impl ClaudeCode {
    pub fn new(config: Config, spawner: Box<dyn Spawner>) -> Self {
        Self { config, spawner }
    }

    /// The command line for a run. Pure: the tests assert on it without
    /// running anything.
    pub fn command(
        &self,
        request: &RunRequest,
        guards: &GuardSetup,
        exposure: &Exposure,
    ) -> CommandSpec {
        let mut args: Vec<String> = vec![
            "-p".into(),
            "--output-format".into(),
            "stream-json".into(),
            "--verbose".into(),
            "--permission-mode".into(),
            self.config.permission_mode.clone(),
            // Unconditional, whatever the mode: it is what makes a prompt
            // impossible rather than merely unlikely. `auto` still forces a
            // prompt for an explicit ask rule and for `AskUserQuestion`, and
            // `none` denies those instead of waiting for a human who is not
            // there. The mode decides everything else.
            "--permission-prompts".into(),
            "none".into(),
        ];
        if request.resume {
            args.extend(["--resume".into(), request.session.0.clone()]);
        } else {
            args.extend(["--session-id".into(), request.session.0.clone()]);
        }
        if let Some(model) = &self.config.model {
            args.extend(["--model".into(), model.clone()]);
        }
        if let Some(n) = self.config.max_turns {
            args.extend(["--max-turns".into(), n.to_string()]);
        }
        match exposure {
            Exposure::SystemPromptFile(path) => {
                args.extend([
                    "--append-system-prompt-file".into(),
                    path.display().to_string(),
                ]);
            }
            Exposure::UserMessage(_) => {}
        }
        args.extend(guards.args.iter().cloned());
        args.push(lot_prompt(request, exposure));
        let mut env = BTreeMap::new();
        if let Some(dir) = &self.config.config_dir {
            env.insert("CLAUDE_CONFIG_DIR".into(), dir.display().to_string());
        }
        CommandSpec {
            program: self.config.program.clone(),
            args,
            // Never the tree: a harness started there reads the tree's own
            // settings, hooks and MCP servers (SPEC 4.3). See [`Workspace::start`].
            cwd: request.workspace.start.clone(),
            env,
        }
    }

    /// On the host, never in the container: `mission_dir` is a container
    /// path, and the folder it names is mounted read-only but for the
    /// agent's own files.
    ///
    /// Named after the session, and never twice the same file: a resumed
    /// session keeps its id, and the log is appended to — a second run
    /// written after the first, dying without its own `result`, would be
    /// read back with the first one's ending. So the first free name of
    /// `<session>.jsonl`, `<session>-2.jsonl`, `<session>-3.jsonl`…
    fn log_path(request: &RunRequest) -> PathBuf {
        let named = |n: u32| {
            request.runs_dir.join(match n {
                1 => format!("{}.jsonl", request.session.0),
                n => format!("{}-{n}.jsonl", request.session.0),
            })
        };
        (1..)
            .map(named)
            .find(|path| !path.exists())
            .expect("an unbounded range has a free name")
    }
}

/// Where the agent's home is, by nunki's convention: the stack image creates
/// the `agent` user with `useradd -m`, and the harness keeps its install and
/// its sessions under it (SPEC 4.1).
pub const AGENT_HOME: &str = "/home/agent";

/// The user message that starts a run: which lot, which attempt, where the
/// mission files are, and what the owner asks about committing
/// ([`commit_ask`]). The role prompt itself travels as a system prompt, or
/// ahead of all this when the harness cannot take one.
fn lot_prompt(request: &RunRequest, exposure: &Exposure) -> String {
    let mut base = format!(
        "Mission folder: {}. Work on lot `{}` (attempt {}). Read MISSION.md and JOURNAL.md first; \
         write your ÉTAT DE REPRISE block in JOURNAL.md at every checkpoint and before you stop.",
        request.workspace.mission_dir.display(),
        request.lot,
        request.attempt
    );
    // The coder's run is judged on this line; the other roles conclude
    // with their verdict.
    if request.role == Role::Coder {
        base.push_str(&format!(
            " End that block with `Lot: {} — done`, or `Lot: {} — failed: <why>` — or, only when \
             the lot is done but for survivors whose equivalence you may not rule on, \
             `Lot: {} — awaits ruling: <what>`, naming each survivor id between backquotes: \
             every backquoted span in <what> is read as a survivor id, so nothing else is \
             quoted.",
            request.lot, request.lot, request.lot
        ));
    }
    base.push(' ');
    base.push_str(commit_ask(request.role));
    match exposure {
        Exposure::UserMessage(m) => format!("{m}\n\n{base}"),
        Exposure::SystemPromptFile(_) => base,
    }
}

/// What the owner asks of this run about committing, said in the run's own
/// message (SPEC 3.2, 3.3 item 1).
///
/// Under `--permission-mode auto` a classifier decides in the owner's place,
/// and it judges an action against what the user asked. The only user turn
/// a run has is this message: the order to commit lives in the role prompt,
/// and a project's own rules may say not to commit unless asked. Said here,
/// the ask is in the owner's turn.
///
/// A convenience for one harness, not a guard: what keeps a commit on the
/// mission's branch and a push off the forge is the container and the gates
/// (SPEC 3.2). The text asks; it does not argue, and it names no project's
/// rule.
fn commit_ask(role: Role) -> &'static str {
    match role {
        Role::Coder | Role::Integrator => {
            "The owner asks this run to commit its work on the branch the slot is on; \
             never push, and never commit to or switch to another branch."
        }
        Role::Security => {
            "This run commits nothing: the owner asks it to read and report, \
             not to change the branch."
        }
    }
}

impl Harness for ClaudeCode {
    fn name(&self) -> &'static str {
        "claude-code"
    }

    /// What a role is allowed to do **through the harness**.
    ///
    /// Under `dontAsk` with nothing allowed, an agent run has `Bash` and
    /// `Write` refused, sits thinking, and ends without a result.
    /// Refusing is safe (SPEC 3.2) — refusing *everything* is a container
    /// that cannot work. The list still matters under `auto`, which is now
    /// the default: it pre-approves the ordinary work instead of leaving it
    /// to a classifier that can decline it.
    ///
    /// This list is comfort, not enforcement: what actually restrains an
    /// agent is the container, the firewall and git (SPEC 3.2). Its job is
    /// to make the ordinary work possible while anything unusual is refused
    /// rather than asked, because there is nobody to ask.
    fn guards(&self, role: Role) -> GuardSetup {
        let mut tools = vec![
            "Read".to_string(),
            "Glob".to_string(),
            "Grep".to_string(),
            "Bash".to_string(),
            // The agent's own files live in the mission folder, so even a
            // read-only tree needs Write.
            "Write".to_string(),
            "Edit".to_string(),
            "TodoWrite".to_string(),
        ];
        if role == Role::Coder {
            tools.push("NotebookEdit".to_string());
        }
        GuardSetup {
            // `--allowedTools=…` as one token, not two. The flag is variadic
            // (`<tools...>`), so the separated form swallows the prompt that
            // follows it: measured, the run died with "Input must be provided
            // either through stdin or as a prompt argument".
            args: vec![
                format!("--allowedTools={}", tools.join(",")),
                "--settings".to_string(),
                SETTINGS.to_string(),
                // Comfort, not the guard: the run starts outside the tree
                // ([`Workspace::start`]), where no `.mcp.json` is. This also
                // keeps out the MCP servers the CLI would read from its own
                // config directory. Measured on 2.1.331, started in a tree
                // whose `.mcp.json` names a binary: without it the binary
                // ran, with it, it did not, and `AGENTS.md` still loaded.
                // `--setting-sources user`, the other comfort on offer, was
                // measured too and dropped: with it, `AGENTS.md` did not load.
                "--strict-mcp-config".to_string(),
            ],
        }
    }

    fn token_env(&self) -> &'static str {
        // The subscription's long-lived token, never an API key (SPEC 4.3).
        "CLAUDE_CODE_OAUTH_TOKEN"
    }

    fn provision(&self) -> Provisioning {
        Provisioning {
            // The native installer, as it behaves on debian:bookworm-slim: it
            // needs no Node and puts a versioned install
            // under ~/.local/share/claude with a symlink in ~/.local/bin.
            install: vec!["curl -fsSL https://claude.ai/install.sh | bash".into()],
            binary: "claude".into(),
            // Absolute: a Dockerfile's ENV does not expand $HOME, and the
            // first version of this shipped an image with `PATH=/.local/bin`
            // and no reachable harness. `/home/agent` is nunki's convention for
            // the agent's home, and the layer fails the build if the binary
            // is not on PATH afterwards.
            path: vec![format!("{AGENT_HOME}/.local/bin")],
            // The adapter names it; the engine mounts whatever it names.
            // `nunki` used to write `/home/agent/.claude` into its own volume
            // list, which is this CLI's default spelled out in the core — the
            // first thing a second harness would have had to fight. What the
            // config carries is an override for a local run; in a container
            // the CLI uses its own default, and that is what this says.
            config_dir: Some(
                self.config
                    .config_dir
                    .clone()
                    .unwrap_or_else(|| PathBuf::from(format!("{AGENT_HOME}/.claude"))),
            ),
            // The model API, and the feature-flag endpoint the CLI calls at
            // start; both were in the inherited allowlist.
            domains: vec!["api.anthropic.com".into(), "statsig.anthropic.com".into()],
        }
    }

    fn launch(
        &self,
        request: &RunRequest,
        guards: &GuardSetup,
        exposure: &Exposure,
    ) -> Result<RunHandle, HarnessError> {
        let cmd = self.command(request, guards, exposure);
        let log = Self::log_path(request);
        let spawned = self
            .spawner
            .spawn(&cmd, &log)
            .map_err(|e| HarnessError::Launch(e.to_string()))?;
        Ok(RunHandle {
            session: request.session.clone(),
            container: spawned.container,
            pid: spawned.pid,
            log,
        })
    }

    /// Liveness **first**, then the log — the order is the decision here.
    ///
    /// A process that has ended writes nothing more, so a log read after
    /// that answer is complete. Read the other way round, a run that emits
    /// its `result` and exits between the two reads is reported as one that
    /// died saying nothing: the log was read a moment too early and the
    /// process a moment too late. The window is small; the verdict it
    /// produces is permanent, and it blames the agent.
    ///
    /// The four answers are then kept apart. [`Presence::Ended`] — the
    /// container was there, the process was not — is the only one that makes
    /// "ended without a result event". [`Presence::Vanished`] is a harness
    /// failure too, because SPEC 4.2 says a container that went away
    /// interrupts a run without costing it an attempt, but it is reported in
    /// its own words: what happened was to the container, and a human
    /// reading the record must be able to tell the two apart.
    /// [`Presence::Unknown`] is neither, and becomes an error: `nunki` does not
    /// know, and saying so is the only honest thing left.
    fn state(&self, handle: &RunHandle) -> Result<RunState, HarnessError> {
        // Asked of the spawner, because where the process lives decides
        // how the question is put: a pid on this machine, or a pid inside a
        // container that only the engine can reach.
        let presence = self
            .spawner
            .alive(&Spawned {
                pid: handle.pid,
                container: handle.container.clone(),
            })
            .map_err(HarnessError::Io)?;
        let text = match fs::read_to_string(&handle.log) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(HarnessError::Io(e)),
        };
        let parsed = parse_stream(&text);
        // A result outranks everything: the run said how it ended, and no
        // reading of the process can contradict it.
        if let Some(outcome) = parsed.outcome {
            return Ok(RunState::Finished(outcome));
        }
        match presence {
            Presence::Running => Ok(RunState::Running(parsed.progress)),
            Presence::Paused => Ok(RunState::Paused(parsed.progress)),
            Presence::Ended => Ok(RunState::Finished(Outcome::HarnessFailure(
                Fault::transient("the harness process ended without a result event"),
            ))),
            Presence::Vanished(why) => Ok(RunState::Finished(Outcome::HarnessFailure(
                Fault::transient(why),
            ))),
            Presence::Unknown(why) => Err(HarnessError::Unreachable(why)),
        }
    }

    fn usage(&self, handle: &RunHandle) -> Option<Usage> {
        let text = fs::read_to_string(&handle.log).ok()?;
        parse_stream(&text).usage
    }

    fn windows(&self, handle: &RunHandle) -> Option<crate::consumption::Windows> {
        let text = fs::read_to_string(&handle.log).ok()?;
        parse_stream(&text).windows
    }

    fn duration(&self, handle: &RunHandle) -> Option<std::time::Duration> {
        let text = fs::read_to_string(&handle.log).ok()?;
        parse_stream(&text).duration
    }

    fn readable(&self, text: &str) -> Vec<crate::harness::Line> {
        use crate::harness::{Line, LineKind};
        let mut lines = Vec::new();
        let mut noted = 0usize;
        for raw in text.lines() {
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }
            let Ok(event) = serde_json::from_str::<Value>(raw) else {
                // Kept, not dropped: a line nunki cannot parse is usually the
                // one worth reading — a stack trace, a message from the
                // wrapper, a truncated write.
                lines.push(Line {
                    kind: LineKind::Unread,
                    text: raw.to_string(),
                });
                continue;
            };
            match event.get("type").and_then(Value::as_str) {
                // `init` says what the run was given. Every other `system`
                // subtype is progress telemetry — thinking tokens, task
                // notifications — and printing one line each buries the run
                // in its own heartbeat. Measured on a real five-minute run:
                // 33 of its 51 rendered lines were that, and each claimed
                // "model ?" because only `init` carries the model.
                Some("system") => match event.get("subtype").and_then(Value::as_str) {
                    Some("init") => lines.push(Line {
                        kind: LineKind::Start,
                        text: format!(
                            "init — model {}",
                            event.get("model").and_then(Value::as_str).unwrap_or("?")
                        ),
                    }),
                    _ => noted += 1,
                },
                Some("assistant") => {
                    for block in event
                        .pointer("/message/content")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default()
                    {
                        match block.get("type").and_then(Value::as_str) {
                            Some("text") => {
                                let said = block.get("text").and_then(Value::as_str).unwrap_or("");
                                if !said.trim().is_empty() {
                                    lines.push(Line {
                                        kind: LineKind::Said,
                                        text: said.trim().to_string(),
                                    });
                                }
                            }
                            Some("tool_use") => lines.push(Line {
                                kind: LineKind::Did,
                                text: format!(
                                    "{} {}",
                                    block.get("name").and_then(Value::as_str).unwrap_or("?"),
                                    summarise(block.get("input"))
                                ),
                            }),
                            _ => {}
                        }
                    }
                }
                Some("result") => lines.push(Line {
                    kind: LineKind::Ended,
                    text: format!("{:?}", classify_result(&event)),
                }),
                // A `user` event is a tool result coming back; it is the
                // other half of a `Did`, and adding it doubles the log
                // without adding a fact.
                _ => {}
            }
        }
        // Said once, at the end, so the reader knows what they are not being
        // shown rather than having to wonder.
        if noted > 0 {
            lines.push(Line {
                kind: LineKind::Noted,
                text: format!(
                    "{noted} further system event(s) not shown — progress, thinking, \
                     task notifications"
                ),
            });
        }
        lines
    }

    fn stop(&self, handle: &RunHandle) -> Result<(), HarnessError> {
        if handle.pid.is_none() {
            return Err(HarnessError::UnknownRun(handle.session.clone()));
        }
        // SIGINT ends the turn properly; SIGTERM would leave it unfinished.
        self.spawner
            .signal(
                &Spawned {
                    pid: handle.pid,
                    container: handle.container.clone(),
                },
                Signal::Interrupt,
            )
            .map_err(HarnessError::Io)
    }

    fn expose(&self, _role: Role, prompt_file: PathBuf) -> Exposure {
        Exposure::SystemPromptFile(prompt_file)
    }

    /// `AGENTS.md`, linked to the tree's, and nothing else (SPEC 4.1).
    ///
    /// The CLI reads an `AGENTS.md` in the directory it starts in on its
    /// own, and through a link (measured on 2.1.331: its text is in every
    /// request, under the link's name). A `CLAUDE.md` importing
    /// `@/work/tree/AGENTS.md` would not do: an import from outside the
    /// directory the CLI starts in is one it asks a human to approve, and
    /// under `-p` the line stays a line — measured, the rules' text was in no
    /// request. No `CLAUDE.md` here either, then, which is also what keeps
    /// `AGENTS.md` from being shadowed.
    ///
    /// The tree's own `CLAUDE.md`, `.claude/` and `.mcp.json` are not linked:
    /// they are the project's content, which the agent reads and edits like
    /// any other, and not this harness's configuration.
    fn start(&self, workspace: &Workspace) -> Vec<StartLink> {
        vec![StartLink {
            name: RULES.to_string(),
            target: workspace.tree.join(RULES),
        }]
    }
}

/// The project's rules, as every harness that supports them names them
/// (SPEC 4.1).
const RULES: &str = "AGENTS.md";

/// What a stream-json log says so far.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub progress: Progress,
    pub outcome: Option<Outcome>,
    pub session_id: Option<String>,
    /// What the run spent, read from its `result` event whatever it
    /// concluded.
    pub usage: Option<Usage>,
    /// How long the run worked, from its `result` event's `duration_ms`
    /// whatever it concluded; `None` when that event or the field is absent.
    pub duration: Option<std::time::Duration>,
    /// The subscription's windows, as the last `rate_limit_event` said.
    pub windows: Option<crate::consumption::Windows>,
}

/// Parse the stream-json lines Claude Code writes. Tolerant of a truncated
/// last line (the process may be mid-write).
pub fn parse_stream(text: &str) -> Parsed {
    let mut parsed = Parsed::default();
    let mut last_call: Option<String> = None;
    let mut repeat: u32 = 0;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        parsed.progress.events += 1;
        if let Some(id) = event.get("session_id").and_then(Value::as_str) {
            parsed.session_id = Some(id.to_string());
        }
        match event.get("type").and_then(Value::as_str) {
            Some("assistant") => {
                let blocks = event
                    .pointer("/message/content")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                for block in blocks {
                    if block.get("type").and_then(Value::as_str) == Some("tool_use") {
                        parsed.progress.tool_calls += 1;
                        let key = format!(
                            "{}:{}",
                            block.get("name").and_then(Value::as_str).unwrap_or(""),
                            block.get("input").map(Value::to_string).unwrap_or_default()
                        );
                        if last_call.as_deref() == Some(key.as_str()) {
                            repeat += 1;
                        } else {
                            repeat = 1;
                            last_call = Some(key);
                        }
                        parsed.progress.longest_repeat = parsed.progress.longest_repeat.max(repeat);
                    }
                }
            }
            Some("result") => {
                parsed.usage = Some(usage_of(&event));
                parsed.duration = event
                    .get("duration_ms")
                    .and_then(Value::as_u64)
                    .map(std::time::Duration::from_millis);
                parsed.outcome = Some(classify_result(&event));
            }
            // Emitted when a window's utilization moves, not at every turn
            // (measured: four in a run of fifty-two messages). The last one
            // is the freshest.
            Some("rate_limit_event") => {
                if let Some(windows) = windows_of(&event) {
                    parsed.windows = Some(windows);
                }
            }
            _ => {}
        }
    }
    parsed
}

/// A tool call's input, in one short line: the field a reader recognises the
/// call by, and nothing else. A whole `input` object printed verbatim turns a
/// readable log back into the JSON it was rendered from.
fn summarise(input: Option<&Value>) -> String {
    let Some(Value::Object(map)) = input else {
        return String::new();
    };
    for key in ["file_path", "path", "command", "pattern", "prompt", "url"] {
        if let Some(Value::String(value)) = map.get(key) {
            let value = value.trim();
            let short: String = value.chars().take(120).collect();
            return if short.chars().count() < value.chars().count() {
                format!("{short}…")
            } else {
                short
            };
        }
    }
    format!("({} field(s))", map.len())
}

/// The subscription's windows in a `rate_limit_event`, as v2.1.266 writes
/// them: `rate_limit_info.unifiedWindows.{five_hour,seven_day}`, each with a
/// `utilization` between 0 and 1 and a `resetsAt` in epoch seconds.
fn windows_of(event: &Value) -> Option<crate::consumption::Windows> {
    let unified = event.pointer("/rate_limit_info/unifiedWindows")?;
    let window = |key: &str| {
        let w = unified.get(key)?;
        Some(crate::consumption::Window {
            per_mille: crate::consumption::per_mille(w.get("utilization")?.as_f64()?),
            resets_at: w.get("resetsAt")?.as_u64()?,
        })
    };
    Some(crate::consumption::Windows {
        five_hour: window("five_hour"),
        weekly: window("seven_day"),
    })
}

/// The `usage` of a `result` event, in the four kinds Claude Code reports
/// (measured on v2.1.266). A kind that is missing reads as zero.
fn usage_of(event: &Value) -> Usage {
    let kind = |key: &str| {
        event
            .get("usage")
            .and_then(|u| u.get(key))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    };
    Usage {
        input_tokens: kind("input_tokens"),
        output_tokens: kind("output_tokens"),
        cache_creation_input_tokens: kind("cache_creation_input_tokens"),
        cache_read_input_tokens: kind("cache_read_input_tokens"),
    }
}

/// A `result` event into an [`Outcome`]. An error whose text names the
/// harness's own conditions — quota, authentication, network — is a harness
/// failure, replayed without counting; any other error is the mission's.
fn classify_result(event: &Value) -> Outcome {
    let is_error = event
        .get("is_error")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !is_error {
        return Outcome::Finished(usage_of(event));
    }
    // The text to classify: `result` when it is a string, else the whole
    // event — an error may sit in an `errors` array or a nested field.
    let text = match event.get("result").and_then(Value::as_str) {
        Some(r) => r.to_lowercase(),
        None => event.to_string().to_lowercase(),
    };
    let status = event.get("api_error_status").and_then(Value::as_u64);
    // Authentication is told apart here, where the status is still in hand:
    // no wait mends a revoked token, so it goes to the human at once. 403 is
    // not counted in: it also answers a quota or a permission, which a wait
    // may mend.
    let authentication = status == Some(401)
        || [
            "authentication",
            "unauthorized",
            "not logged in",
            "/login",
            "invalid api key",
            "token has expired",
            "token expired",
            "revoked",
        ]
        .iter()
        .any(|needle| text.contains(needle));
    let harness_cause = authentication
        || matches!(status, Some(401 | 403 | 408 | 429 | 500..=599))
        || [
            "rate limit",
            "rate_limit",
            "overloaded",
            "quota",
            "authentication",
            "unauthorized",
            "not logged in",
            "login",
            "credential",
            "network",
            "econn",
            "timed out",
            "timeout",
            "api error",
        ]
        .iter()
        .any(|needle| text.contains(needle));
    let message = match event.get("result").and_then(Value::as_str) {
        Some(r) => r.to_string(),
        None => event.to_string().chars().take(400).collect(),
    };
    if authentication {
        Outcome::HarnessFailure(Fault::authentication(message))
    } else if harness_cause {
        Outcome::HarnessFailure(Fault::transient(message))
    } else {
        Outcome::MissionFailure(message)
    }
}

/// Arguments that must never appear (SPEC 4.3): `--bare` skips `CLAUDE.md`
/// and ignores the subscription token. Checked by the tests, and by
/// `nunki check` against the adapter's own command.
pub const FORBIDDEN_ARGS: &[&str] = &["--bare"];

impl std::fmt::Debug for ClaudeCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClaudeCode")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}
