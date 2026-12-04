//! The mission's monitor (SPEC 4.3).
//!
//! `nunki` has no system service, and a verb returns: `verify` launches a run
//! and gives the terminal back. So what watches a run at night, and what
//! calls `verify` again once a wait is over, is a process of its own — one
//! per mission, started by the verbs that launch or resume, detached from
//! the terminal (`nohup`, a process group of its own) so it outlives it.
//!
//! Every minute while a run goes, it measures the account's windows and ends
//! the run's turn past the threshold ([`crate::gesture::spare`]). When no run
//! goes, it calls `verify` — which reads the run back, waits, or launches the
//! next one — and sleeps to the next deadline it knows: the harness wait, or
//! the window's reset. That sleep ends sooner once anyone writes the
//! mission's state, a `verify` typed meanwhile that launched a run among
//! them, or once the wait no longer holds ([`doze`]). Each tick reads
//! `nunki.yaml` again, as a verb typed then would: a mission switched to
//! another account between two runs is launched on it by the monitor too
//! (SPEC 4.3). It stops when the mission needs a human or has
//! nothing left that `nunki` can launch: verified, handed over, held, findings
//! to lift, or a coder run owed, which `nunki` does not launch yet.
//!
//! It takes the slot's lock as `nunki mission monitor`, so a human who types
//! `verify` meanwhile is told what holds it; and a lock already held is a
//! human driving, not a failure — the monitor waits its turn.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

use crate::engine::Engine;
use crate::harness::{Harness, RunState};
use crate::mission::flow::Stage;
use crate::project::Project;
use crate::state::{MissionState, Store};
use crate::verify::{Step, VerifyError};

/// Where monitors keep their pid and their log, under the HQ.
pub const MONITORS_DIR: &str = "monitors";
/// How often a run under way is looked at.
pub const TICK_SECONDS: u64 = 60;
/// The name the monitor takes the slot's lock under.
pub const LOCK_VERB: &str = "mission monitor";

#[derive(Debug, thiserror::Error)]
pub enum MonitorError {
    #[error(
        "{0} is not nunki: a monitor is only ever started from the nunki binary, never from \
         another program — a test harness would fork itself into a detached process"
    )]
    NotNunki(PathBuf),
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
}

/// What [`ensure`] found or did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ensured {
    /// A monitor was already watching, with this pid.
    Running(u32),
    /// One was started, with this pid.
    Started(u32),
}

pub fn pidfile(hq_root: &Path, id: &str) -> PathBuf {
    hq_root.join(MONITORS_DIR).join(format!("{id}.pid"))
}

pub fn logfile(hq_root: &Path, id: &str) -> PathBuf {
    hq_root.join(MONITORS_DIR).join(format!("{id}.log"))
}

/// Whether `pid` is a live monitor of mission `id`: alive, and its command
/// line says so. A pid alone would do for a while, until the system hands it
/// to something else.
pub fn is_monitor(pid: u32, id: &str) -> bool {
    let Ok(out) = Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "command="])
        .output()
    else {
        return false;
    };
    let line = String::from_utf8_lossy(&out.stdout);
    line.contains("mission monitor") && line.split_whitespace().any(|word| word == id)
}

/// The mission's monitor, if one is alive.
pub fn running(hq_root: &Path, id: &str) -> Option<u32> {
    let text = std::fs::read_to_string(pidfile(hq_root, id)).ok()?;
    let pid: u32 = text.trim().parse().ok()?;
    is_monitor(pid, id).then_some(pid)
}

/// Whether the mission has anything a monitor would watch or wait for: a run
/// recorded, or a wait that ends by itself — the harness, the account's
/// window, or a provider another mission holds. A mission that needs a human
/// does not: a monitor started there would stop at once.
pub fn wanted(project: &Project, state: &MissionState, now: u64) -> bool {
    if state.held() {
        return false;
    }
    if matches!(
        state.flow.stage(),
        Stage::Verified | Stage::AwaitingHuman(_) | Stage::Findings { .. }
    ) {
        return false;
    }
    if state.run.is_some() {
        return true;
    }
    let harness_wait = state
        .harness_down
        .as_ref()
        .is_some_and(|down| down.not_before > now);
    harness_wait || window_reset(project, state, now).is_some() || waits_on_provider(project, state)
}

/// A provider this mission shares is held by another mission's integration
/// run (SPEC 7): a wait that ends by itself, when that run is read back.
fn waits_on_provider(project: &Project, state: &MissionState) -> bool {
    matches!(state.flow.stage(), Stage::Integration { .. })
        && crate::state::Store::open(&project.hq_root)
            .and_then(|store| crate::provider::blocked(&store, &state.id, state.flow.header()))
            .is_ok_and(|blocked| blocked.is_some())
}

/// When the account's window resets, if it is past its threshold now.
fn window_reset(project: &Project, state: &MissionState, now: u64) -> Option<u64> {
    let header = state.flow.header();
    let account = crate::consumption::account_of(project, header.account.as_deref()).ok()?;
    let measure = crate::consumption::read(&project.nunki_home(), &account).ok()??;
    crate::consumption::over(&measure, &header.bounds, now).map(|over| over.until)
}

/// What holds the next launch back, and until when: the later of the
/// harness wait and the window's reset, each only while it is still ahead.
fn deadline(project: &Project, state: &MissionState, now: u64) -> Option<u64> {
    let harness_wait = state
        .harness_down
        .as_ref()
        .map(|down| down.not_before)
        .filter(|&not_before| not_before > now);
    let reset = window_reset(project, state, now);
    harness_wait.into_iter().chain(reset).max()
}

/// The next moment worth looking again: a minute while a run goes;
/// otherwise the harness wait or the window's reset, when one is further off
/// than that.
pub fn next_wake(project: &Project, state: &MissionState, now: u64) -> u64 {
    let tick = now + TICK_SECONDS;
    if state.run.is_some() {
        return tick;
    }
    deadline(project, state, now).map_or(tick, |deadline| deadline.max(tick))
}

/// The project as a verb typed now would open it, `nunki.yaml` read again.
/// A monitor lives for days, and a human may switch the mission to another
/// account between two runs (SPEC 4.3). The copy it started with would go on
/// waiting for the old account's window and launch on it, while their
/// `verify` launched on the new one.
fn reopen(project: &Project) -> Result<Project, crate::project::ProjectError> {
    Project::open_at(project.root.clone(), project.home.clone())
}

/// [`next_wake`] for the state as the monitor read it back after `verify`,
/// or a minute from now when it could not be read: the next tick reads it
/// again, and stops there, saying why, if it still cannot.
pub fn wake_after_reading(project: &Project, state: Option<&MissionState>, now: u64) -> u64 {
    match state {
        Some(state) => next_wake(project, state, now),
        None => now + TICK_SECONDS,
    }
}

/// Start the mission's monitor, unless one is alive.
///
/// `exe` is the binary it runs as, and anything not named `nunki` is refused:
/// the call sites are the CLI's, and a future one added in the library would
/// otherwise fork whatever test binary happened to call it.
pub fn ensure(project: &Project, id: &str, exe: &Path) -> Result<Ensured, MonitorError> {
    use std::os::unix::process::CommandExt;

    if let Some(pid) = running(&project.hq_root, id) {
        return Ok(Ensured::Running(pid));
    }
    if exe.file_name().and_then(|name| name.to_str()) != Some("nunki") {
        return Err(MonitorError::NotNunki(exe.to_path_buf()));
    }
    let dir = project.hq_root.join(MONITORS_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| MonitorError::Io(dir.clone(), e))?;
    let log_path = logfile(&project.hq_root, id);
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map_err(|e| MonitorError::Io(log_path.clone(), e))?;
    let err = log
        .try_clone()
        .map_err(|e| MonitorError::Io(log_path.clone(), e))?;
    // `nohup` ignores the hangup a closed terminal sends, and execs the
    // monitor in place, so the pid it reports is the monitor's. A process
    // group of its own keeps it out of the terminal's job control.
    let child = Command::new("nohup")
        .arg(exe)
        .arg("-C")
        .arg(&project.root)
        .args(["mission", "monitor", id])
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(err)
        .process_group(0)
        .spawn()
        .map_err(|e| MonitorError::Io(PathBuf::from("nohup"), e))?;
    let pid = child.id();
    let path = pidfile(&project.hq_root, id);
    std::fs::write(&path, format!("{pid}\n")).map_err(|e| MonitorError::Io(path, e))?;
    Ok(Ensured::Started(pid))
}

/// What a verb that started or found the monitor says (SPEC 4.3, 4.5): which
/// monitor watches, and the verb that tells whoever drives the HQ when the
/// mission stops. It is said in `nunki`'s own output because that is what the
/// HQ reads at the moment it acts, whatever its harness: the repository's
/// `AGENTS.md` is not `nunki`'s to write once it exists (SPEC 3.3).
pub fn ensured_said(hq_root: &Path, id: &str, ensured: Ensured) -> Vec<String> {
    let mut lines = match ensured {
        Ensured::Started(pid) => vec![
            format!(
                "monitor   started (pid {pid}): it watches the run, ends its turn past the \
                 account's window, and relaunches after a wait"
            ),
            format!("          its log: {}", logfile(hq_root, id).display()),
        ],
        Ensured::Running(pid) => vec![format!("monitor   already watching (pid {pid})")],
    };
    lines.push(format!(
        "          to be told when it stops, run `nunki mission wait {id}` in the background: \
         it returns once the mission needs someone, with one line and an exit code that says why"
    ));
    lines
}

/// What the monitor does after a `verify`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// Look again at the next wake.
    Continue,
    /// Run the mutation campaign gate 7 is waiting on, then look again.
    ///
    /// The one thing `verify` asks for that is neither a run nor a wait: the
    /// campaign is `nunki`'s to start, not a human's to remember
    /// (SPEC 4.4, gate 7).
    RunCampaign,
    /// Stop, and say why.
    Exit(String),
}

/// After a `verify`: go on, or stop because nothing is left that `nunki` may do
/// without a human. Pure, so every arm is tested. `mission` is the id the
/// verbs in a handover line are spelled with, so the line can be copied.
pub fn after_verify(mission: &str, result: &Result<Vec<Step>, VerifyError>) -> Next {
    match result {
        Ok(steps) => match steps.last() {
            Some(Step::Verified) => {
                Next::Exit("verified — the human reads it, then `nunki push`".to_string())
            }
            Some(Step::AwaitingHuman(handover)) => Next::Exit(format!(
                "handed over to the human: {}",
                handover.line(mission)
            )),
            Some(Step::Held { who, reason, .. }) => Next::Exit(match reason {
                Some(reason) => format!("held by {who}: {reason}"),
                None => format!("held by {who}"),
            }),
            Some(Step::Findings { .. }) => Next::Exit(
                "the security agent's findings are the human's to iterate or lift".to_string(),
            ),
            // The one place where stopping is what keeps the flow honest
            // rather than what ends it. The stage has not moved and nothing
            // an agent does would move it, so going on would play the same
            // gate against the same wall on every tick, forever. The mission
            // is not over: `nunki verify` picks it up once the sentence below
            // has been acted on.
            Some(Step::GateUnplayable { why, .. }) => {
                Next::Exit(format!("a gate could not be played: {why}"))
            }
            // The exception to the paragraph above: this gate's obstacle is
            // one `nunki` removes itself, so the tick that meets it runs the
            // campaign rather than handing the mission back for a verb a
            // human would have typed.
            Some(Step::CampaignOwed { .. }) => Next::RunCampaign,
            Some(
                Step::Launched { .. }
                // Said, not acted on: the launch that ended it is the step
                // after, and that one goes on.
                | Step::CampaignEnded { .. }
                // Said: the new git directory stands, and the launch goes on.
                | Step::GitdirLeft { .. }
                // Said: the slot is lifted, only not pinned.
                | Step::Unpinned { .. }
                // Said: what a run left behind is stopped, and the flow goes on.
                | Step::LeftBehind { .. }
                // Said before the launch it belongs to, which is the step after.
                | Step::PortsDropped { .. }
                // Said before the gates it lets play, which are the steps after.
                | Step::Remounted { .. }
                // Always followed by `Verified` or `Findings`, which stop.
                | Step::SecurityRoundsSpent { .. }
                // A lift `nunki` made goes on as a human's would; one it
                // withheld is followed by `Findings`, which stops.
                | Step::LiftedByNunki { .. }
                | Step::LeftToHuman { .. }
                | Step::Saving { .. }
                | Step::Waiting { .. }
                | Step::Busy { .. }
                | Step::Unreachable { .. }
                | Step::Gates { .. }
                | Step::Moved { .. },
            )
            | None => Next::Continue,
        },
        // A human driving the slot, a run still going, or one just told to
        // end its turn: all things that pass.
        Err(VerifyError::Lock(crate::state::LockError::Held { .. }))
        | Err(VerifyError::RunInProgress { .. })
        | Err(VerifyError::Spared { .. }) => Next::Continue,
        Err(e) => Next::Exit(format!("verify failed, and a human should look: {e}")),
    }
}

/// What a campaign that has just been looked at asks of the monitor.
///
/// Pure, like [`after_verify`], and for the same reason: a campaign that
/// overran or vanished is a human's to look at, and a monitor that went on
/// would start the same campaign at every tick against the same wall. A
/// campaign that could not run and said why is not one of those: gate 7 turns
/// it into a volet.
pub fn after_campaign(progress: &crate::mutants::Progress) -> Next {
    use crate::mutants::Progress;
    match progress {
        Progress::Started { .. }
        | Progress::Running { .. }
        | Progress::Fresh { .. }
        | Progress::Finished { .. } => Next::Continue,
        // Stopped short, and recorded: the HQ's to choose, never a volet of
        // its own — running it again would run into the same deadline.
        Progress::Overrun {
            minutes,
            survivors,
            reset,
        } => Next::Exit(format!(
            "{}; {}",
            crate::mutants::stopped_said(
                &crate::mutants::Stopped::Deadline { minutes: *minutes },
                *survivors,
            ),
            crate::mutants::reset_said(reset)
        )),
        Progress::Incomplete { survivors, stopped } => {
            Next::Exit(crate::mutants::stopped_said(stopped, *survivors))
        }
        // The branch's to fix, and the next `verify` says so: gate 7 reads
        // the stderr this campaign left and goes red, which sends a volet.
        Progress::CouldNotRun(_) => Next::Continue,
        Progress::Lost(why) => Next::Exit(format!("the mutation campaign was lost: {why}")),
    }
}

/// Watch mission `id` until nothing is left for `nunki` to do on its own, then
/// say why, in the line `nunki mission wait` prints for the same state. Its
/// pid is kept while it runs and forgotten when it stops; why it stopped is
/// kept before the pid is forgotten, so that no reader finds it gone without
/// a word.
pub fn run(project: &Project, id: &str, engine: Arc<dyn Engine>, engine_bin: &str) -> String {
    let me = std::process::id();
    if let Some(other) = running(&project.hq_root, id)
        && other != me
    {
        return format!("monitor {other} already watches mission {id}");
    }
    let path = pidfile(&project.hq_root, id);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(&path, format!("{me}\n"));
    // What the previous monitor said no longer holds: this one watches.
    let _ = std::fs::remove_file(exitfile(&project.hq_root, id));

    let why = watch(
        project,
        id,
        engine,
        engine_bin,
        &mut crate::wait::SystemClock,
        &mut std::io::stdout(),
    );
    let line = stop(&project.hq_root, id, &why);

    // The last act: forget the pid, if it is still this monitor's.
    let ours = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| text.trim().parse::<u32>().ok())
        == Some(me);
    if ours {
        let _ = std::fs::remove_file(&path);
    }
    line
}

/// The monitor's loop: what [`run`] does between taking the pid and giving it
/// back, and why it stopped. Its clock and its log are parameters, as
/// `wait`'s are, so that a test drives the ticks and reads what was written.
pub fn watch(
    project: &Project,
    id: &str,
    engine: Arc<dyn Engine>,
    engine_bin: &str,
    clock: &mut dyn crate::wait::Clock,
    out: &mut dyn std::io::Write,
) -> String {
    // The log is for what changed: a tick that changed nothing writes nothing.
    let mut said = Changes::default();
    // The project each tick works with: as it reads now, or the last copy
    // read when `nunki.yaml` cannot be. A file an editor is halfway through
    // saving is no reason to stop watching a run.
    let mut current = project.clone();
    loop {
        let now = clock.now();
        match reopen(&current) {
            Ok(fresh) => current = fresh,
            Err(e) => {
                said.note(
                    out,
                    now,
                    "project",
                    &format!(
                        "nunki.yaml could not be read again, so the monitor goes on with the \
                         copy it last read: {e}"
                    ),
                );
            }
        }
        let project = &current;
        let state = match Store::open(&project.hq_root).and_then(|store| store.load(id)) {
            Ok(state) => state,
            Err(e) => return format!("the mission's state cannot be read: {e}"),
        };
        said.tick(out, now, &state);

        if let Some(handle) = &state.run {
            let harness = crate::harness::claude_code::ClaudeCode::new(
                Default::default(),
                Box::new(crate::verify::harness_spawner(
                    project,
                    engine.clone(),
                    &state.slot,
                    &handle.session.0,
                )),
            );
            match harness.state(handle) {
                Ok(RunState::Running(_)) => {
                    if let Err(e) =
                        crate::consumption::note(project, &state, harness.windows(handle), now)
                    {
                        said.note(
                            out,
                            now,
                            "measure",
                            &format!("the measure could not be kept: {e}"),
                        );
                    }
                    match crate::gesture::spare(project, id, &harness, now, LOCK_VERB) {
                        Ok(Some(spared)) => {
                            said.note(
                                out,
                                now,
                                "spare",
                                &format!(
                                    "account {}'s {} at {}% — the run was told to end its turn",
                                    spared.account,
                                    spared.window,
                                    crate::consumption::percent(spared.per_mille)
                                ),
                            );
                        }
                        Ok(None) => {}
                        Err(e) => {
                            said.note(
                                out,
                                now,
                                "spare",
                                &format!("the run could not be spared: {e}"),
                            );
                        }
                    }
                    sleep_until(clock, now + TICK_SECONDS);
                    continue;
                }
                // A human froze it, and a frozen run is theirs to thaw.
                Ok(RunState::Paused(_)) => {
                    sleep_until(clock, now + TICK_SECONDS);
                    continue;
                }
                // Ended, or unreachable: `verify` reads it back, or says it
                // cannot.
                _ => {}
            }
        }

        let result = crate::verify::verify_as(project, id, engine.clone(), engine_bin, LOCK_VERB);
        match &result {
            Ok(steps) => {
                if let Some(last) = steps.last() {
                    said.note(out, now, "verify", &format!("verify: {last:?}"));
                }
            }
            Err(e) => {
                said.note(out, now, "verify", &format!("verify: {e}"));
            }
        }
        match after_verify(id, &result) {
            Next::Exit(why) => return why,
            // Gate 7 is owed a campaign: run it here, and let the next tick
            // read it back. It launches detached, so this returns at once.
            Next::RunCampaign => match crate::verify::campaign(project, id, engine.clone()) {
                Ok(progress) => {
                    said.note(out, now, "campaign", &campaign_line(&progress));
                    if let Next::Exit(why) = after_campaign(&progress) {
                        return why;
                    }
                }
                Err(e) => return format!("the mutation campaign could not be run: {e}"),
            },
            Next::Continue => {}
        }
        let after = Store::open(&project.hq_root)
            .and_then(|store| store.load(id))
            .ok();
        let wake = wake_after_reading(project, after.as_ref(), clock.now());
        match after {
            Some(after) => doze(project, id, after.revision, wake, clock),
            None => sleep_until(clock, wake),
        }
    }
}

fn sleep_until(clock: &mut dyn crate::wait::Clock, epoch: u64) {
    let now = clock.now();
    if epoch > now {
        clock.sleep(epoch - now);
    }
}

/// Sleep until `wake`, a minute at a time, and wake sooner once the
/// mission's state has been written since the monitor read it at `revision`,
/// or once what held the launch back no longer does.
///
/// A deadline can be hours off — a window's reset — and a `verify` typed
/// meanwhile can launch a run: #179's was on another account. That run is
/// measured every minute and read back when it ends, not at the deadline.
/// Any write ends the sleep, whoever made it: the tick that follows reads
/// what it says. So does a state that cannot be read, and that tick says why.
///
/// And the wait is read again every minute, from the project as it reads
/// then: a mission switched to an account below its threshold is launched
/// within the minute, not at the old account's reset (SPEC 4.3). A wait
/// that moved further off is left to the tick that follows.
pub fn doze(
    project: &Project,
    id: &str,
    revision: u64,
    mut wake: u64,
    clock: &mut dyn crate::wait::Clock,
) {
    loop {
        let now = clock.now();
        if now >= wake {
            return;
        }
        clock.sleep((wake - now).min(TICK_SECONDS));
        let Ok(state) = Store::open(&project.hq_root).and_then(|store| store.load(id)) else {
            return;
        };
        if state.revision != revision {
            return;
        }
        let current = reopen(project).unwrap_or_else(|_| project.clone());
        match deadline(&current, &state, clock.now()) {
            Some(deadline) => wake = wake.min(deadline),
            None => return,
        }
    }
}

/// Where a monitor that stopped says why, for `nunki mission wait`.
pub fn exitfile(hq_root: &Path, id: &str) -> PathBuf {
    hq_root.join(MONITORS_DIR).join(format!("{id}.exit"))
}

/// Why the mission's last monitor stopped, and on which state: its
/// [`MissionState::revision`], so that a reader can tell the word still holds
/// from one any write since has moved past.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Exited {
    pub why: String,
    pub revision: u64,
}

/// Keep why the monitor stopped.
pub fn record_exit(hq_root: &Path, id: &str, exited: &Exited) -> Result<(), MonitorError> {
    let path = exitfile(hq_root, id);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| MonitorError::Io(dir.to_path_buf(), e))?;
    }
    let text = serde_json::to_string(exited).expect("an Exited is a string and a number");
    std::fs::write(&path, text).map_err(|e| MonitorError::Io(path, e))
}

/// Why the mission's last monitor stopped, if it said.
pub fn last_exit(hq_root: &Path, id: &str) -> Option<Exited> {
    let text = std::fs::read_to_string(exitfile(hq_root, id)).ok()?;
    serde_json::from_str(&text).ok()
}

/// The line a monitor that stopped for `why` ends on: the one
/// `nunki mission wait` prints for the same state ([`crate::wait::monitor_exit`]).
/// Written as it is kept, so that `wait` reads the very word the line was
/// built from.
pub fn stop(hq_root: &Path, id: &str, why: &str) -> String {
    let state = match Store::open(hq_root).and_then(|store| store.load(id)) {
        Ok(state) => state,
        Err(e) => {
            return crate::text::one_line(&format!(
                "{id} · unknown · {why}; the state cannot be read: {e}"
            ));
        }
    };
    let exited = Exited {
        why: why.to_string(),
        revision: state.revision,
    };
    let line = crate::wait::monitor_exit(id, &state, why).line();
    match record_exit(hq_root, id, &exited) {
        Ok(()) => line,
        Err(e) => format!("{line} (not kept for `nunki mission wait`: {e})"),
    }
}

/// What the monitor has written to its log, by topic, so that it writes a
/// line only when something changed: a run launched or ended, a stage
/// changed, a campaign started or ended, a `verify` that said something new.
/// A tick that changed nothing writes nothing.
#[derive(Debug, Default)]
pub struct Changes {
    said: std::collections::HashMap<&'static str, String>,
}

impl Changes {
    /// Write `what` under `topic`, stamped `at`, unless it is what that topic
    /// said last. Returns whether it wrote. What it writes is one printable
    /// line ([`crate::text`]): a `verify` step or a campaign's stderr carries
    /// what an agent wrote.
    pub fn note(
        &mut self,
        out: &mut dyn std::io::Write,
        at: u64,
        topic: &'static str,
        what: &str,
    ) -> bool {
        let what = crate::text::one_line(what);
        if self.said.get(topic).is_some_and(|last| *last == what) {
            return false;
        }
        let _ = writeln!(out, "{}  {what}", crate::state::rfc3339(at));
        self.said.insert(topic, what);
        true
    }

    /// One tick's reading of the state: the run under way and the stage.
    pub fn tick(&mut self, out: &mut dyn std::io::Write, at: u64, state: &MissionState) {
        let run = match &state.run {
            Some(handle) => format!("run {} under way", handle.session.0),
            None => "no run under way".to_string(),
        };
        self.note(out, at, "run", &run);
        let stage = format!("stage {}", crate::wait::stage_name(&state.flow));
        self.note(out, at, "stage", &stage);
    }
}

/// A campaign's progress as the log says it: started, running since, ended.
/// The count of lines a running campaign has written is left out, or every
/// tick would be a change.
pub fn campaign_line(progress: &crate::mutants::Progress) -> String {
    use crate::mutants::Progress;
    use crate::text::one_line;
    match progress {
        Progress::Fresh { survivors } => {
            format!("mutation campaign already fresh: {survivors} survivor(s)")
        }
        Progress::Started { fingerprint, scope } => {
            let why = match scope {
                crate::mutants::Scope::Full { why } if !crate::text::blank(why) => {
                    format!(" ({})", one_line(why))
                }
                _ => String::new(),
            };
            format!(
                "mutation campaign started on {fingerprint}, {}{why}",
                scope.said()
            )
        }
        Progress::Running {
            started_at,
            unstopped,
            ..
        } => match unstopped {
            None => format!("mutation campaign running since {started_at}"),
            Some(why) => format!(
                "mutation campaign since {started_at} still holds the clean copy: {}",
                one_line(why)
            ),
        },
        Progress::Finished { survivors, chain } => {
            let mut line = format!("mutation campaign ended: {survivors} survivor(s)");
            for (n, said) in chain.iter().enumerate() {
                line.push_str(&format!(
                    "{} campaign {} of {}: {said}",
                    if n == 0 { " —" } else { ";" },
                    n + 1,
                    chain.len()
                ));
            }
            line
        }
        Progress::Overrun {
            minutes,
            survivors,
            reset,
        } => format!(
            "mutation campaign stopped whole past its {minutes}-minute deadline, {survivors} \
             survivor(s) kept as from an incomplete campaign; {}",
            one_line(&crate::mutants::reset_said(reset))
        ),
        Progress::Incomplete { survivors, stopped } => format!(
            "mutation campaign on file is incomplete ({}), {survivors} survivor(s)",
            stopped.said()
        ),
        Progress::CouldNotRun(why) => {
            format!("mutation campaign could not run: {}", one_line(why))
        }
        Progress::Lost(why) => format!("mutation campaign lost: {}", one_line(why)),
    }
}
