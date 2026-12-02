//! Persisted state and the slot lock (SPEC 4.2).

use std::fs;
use std::process::{Command, Stdio};

use nunki::harness::{Outcome, RunHandle, SessionId, Usage};
use nunki::mission::flow::{Event, Flow, Stage, Work};
use nunki::mission::{Bounds, Header, Integration, Lot, Security};
use nunki::state::{LockError, MissionState, SlotLock, StateError, Store};

mod common;

fn header() -> Header {
    Header {
        branch: "feat/x".into(),
        base: "dev".into(),
        lots: vec![
            Lot {
                id: "L1".into(),
                title: "one".into(),
            },
            Lot {
                id: "L2".into(),
                title: "two".into(),
            },
        ],
        integration: Integration::None {
            reason: "pure domain".into(),
        },
        security: Security::Gates,
        rigor: Default::default(),
        mutation_threshold: None,
        hardening: Vec::new(),
        arbiter: None,
        run: None,
        account: None,
        model: None,
        bounds: Bounds::default(),
    }
}

fn state(id: &str) -> MissionState {
    MissionState {
        id: id.into(),
        slot: "s1".into(),
        flow: Flow::new(header()).unwrap(),
        run: None,
        run_account: None,
        app: None,
        verdicts: Vec::new(),
        accepted: Vec::new(),
        stopped: None,
        harness_down: None,
        spent: Default::default(),
        spared: None,
        decided: None,
        cut: None,
        coder_session: None,
        pushed: None,
        updated_at: String::new(),
        revision: 0,
        framing: None,
    }
}

#[test]
fn a_mission_state_round_trips_through_disk() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let mut st = state("m1");
    store
        .set_run(
            &mut st,
            Some(RunHandle {
                session: SessionId("sess-1".into()),
                container: "nunki-m1-coder".into(),
                pid: Some(4242),
                log: std::path::PathBuf::from("/tmp/runs/sess-1.jsonl"),
            }),
        )
        .unwrap();
    let back = store.load("m1").unwrap();
    assert_eq!(back, st);
    assert_eq!(store.missions().unwrap(), vec!["m1".to_string()]);
    assert!(!back.updated_at.is_empty());
}

#[test]
fn apply_persists_only_a_valid_transition() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let mut st = state("m2");
    store.save(&st).unwrap();

    // Invalid: nothing written, flow unchanged.
    let err = store.apply(&mut st, Event::GatesPassed).unwrap_err();
    assert!(matches!(err, StateError::Flow(_)));
    assert_eq!(store.load("m2").unwrap().flow, Flow::new(header()).unwrap());

    // Valid: written.
    store
        .apply(
            &mut st,
            Event::RunEnded {
                outcome: Outcome::Finished(Usage::default()),
                lot_done: true,
            },
        )
        .unwrap();
    let back = store.load("m2").unwrap();
    assert_eq!(
        back.flow.stage(),
        &Stage::Coding {
            work: Work::Lot(1),
            attempt: 1
        }
    );
}

/// A decision is written with its transition and names the stage it landed
/// on. The next transition that is not one forgets it, as it forgets a push,
/// even when it lands on that same stage: it got there for another reason.
#[test]
fn a_decision_is_forgotten_by_the_next_transition() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let mut st = state("m4");
    let replayed = || Event::RunEnded {
        outcome: Outcome::HarnessFailure(nunki::harness::Fault::transient("rate limit")),
        lot_done: false,
    };
    let first = Stage::Coding {
        work: Work::Lot(0),
        attempt: 1,
    };

    store.apply_decided(&mut st, replayed()).unwrap();
    assert_eq!(store.load("m4").unwrap().decided, Some(first.clone()));

    store.apply(&mut st, replayed()).unwrap();
    let back = store.load("m4").unwrap();
    assert_eq!(back.flow.stage(), &first);
    assert_eq!(back.decided, None);
}

/// Every write advances the revision, whatever it changed and whoever holds
/// which copy: a writer with an older copy still writes past the file, and
/// the writers that hold the state itself see the revision they wrote.
#[test]
fn every_write_advances_the_revision_even_from_an_older_copy() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let older = state("m3");
    assert_eq!(older.revision, 0);

    store.save(&older).unwrap();
    assert_eq!(store.load("m3").unwrap().revision, 1);
    // The same copy, unchanged, saved again: still a new write.
    store.save(&older).unwrap();
    assert_eq!(store.load("m3").unwrap().revision, 2);

    let mut held = store.load("m3").unwrap();
    store.set_run(&mut held, None).unwrap();
    assert_eq!(held.revision, 3);
    store
        .apply(
            &mut held,
            Event::RunEnded {
                outcome: Outcome::Finished(Usage::default()),
                lot_done: true,
            },
        )
        .unwrap();
    assert_eq!(held.revision, 4);
    assert_eq!(store.load("m3").unwrap(), held);

    // A file from before the revision existed reads as 0, and its next
    // write as 1.
    let path = dir.path().join("state/missions/m3.json");
    let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    json.as_object_mut().unwrap().remove("revision");
    fs::write(&path, serde_json::to_vec(&json).unwrap()).unwrap();
    let old = store.load("m3").unwrap();
    assert_eq!(old.revision, 0);
    store.save(&old).unwrap();
    assert_eq!(store.load("m3").unwrap().revision, 1);

    // A copy written where its file is gone does not start again from 1,
    // where a word said on an older revision could be met again.
    let mut moved = state("m4");
    moved.revision = 7;
    store.save(&moved).unwrap();
    assert_eq!(store.load("m4").unwrap().revision, 8);
}

#[test]
fn a_write_is_atomic_and_leaves_no_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let st = state("m3");
    store.save(&st).unwrap();
    let names: Vec<_> = fs::read_dir(store.root().join("missions"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["m3.json".to_string()]);
}

#[test]
fn a_missing_or_corrupt_state_is_named_not_invented() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    assert!(matches!(
        store.load("nope").unwrap_err(),
        StateError::Missing(_)
    ));
    fs::write(store.root().join("missions/bad.json"), b"{ not json").unwrap();
    assert!(matches!(
        store.load("bad").unwrap_err(),
        StateError::Corrupt { .. }
    ));
}

#[test]
fn a_lock_held_by_a_live_process_refuses_a_second_taker() {
    let dir = tempfile::tempdir().unwrap();
    let locks = dir.path().join("locks");
    fs::create_dir_all(&locks).unwrap();
    let first = SlotLock::acquire(&locks, "s1", "verify").unwrap();
    assert!(first.lifted().is_none());
    let err = SlotLock::acquire(&locks, "s1", "reset").unwrap_err();
    match err {
        LockError::Held {
            slot, verb, pid, ..
        } => {
            assert_eq!(
                (slot.as_str(), verb.as_str(), pid),
                ("s1", "verify", std::process::id())
            );
        }
        other => panic!("expected Held, got {other:?}"),
    }
    // Another slot is free.
    let _other = SlotLock::acquire(&locks, "s2", "reset").unwrap();
}

#[test]
fn releasing_frees_the_slot() {
    let dir = tempfile::tempdir().unwrap();
    let locks = dir.path().join("locks");
    fs::create_dir_all(&locks).unwrap();
    {
        let _l = SlotLock::acquire(&locks, "s1", "verify").unwrap();
        assert!(SlotLock::holder(&locks, "s1").unwrap().is_some());
    }
    assert!(SlotLock::holder(&locks, "s1").unwrap().is_none());
    let _again = SlotLock::acquire(&locks, "s1", "verify").unwrap();
}

#[test]
fn an_orphan_lock_is_lifted_and_said() {
    let dir = tempfile::tempdir().unwrap();
    let locks = dir.path().join("locks");
    fs::create_dir_all(&locks).unwrap();
    // A process that has already exited: its pid is certainly dead.
    let child = Command::new("true").stdout(Stdio::null()).spawn().unwrap();
    let dead_pid = child.id();
    let _ = child.wait_with_output().unwrap();
    let orphan = serde_json::json!({
        "slot": "s1", "verb": "verify", "pid": dead_pid, "since": "2026-09-09T00:00:00Z"
    });
    fs::write(locks.join("s1.lock"), serde_json::to_vec(&orphan).unwrap()).unwrap();
    assert!(SlotLock::holder(&locks, "s1").unwrap().is_none());

    let lock = SlotLock::acquire(&locks, "s1", "reset").unwrap();
    let lifted = lock.lifted().expect("the orphan is reported");
    assert_eq!((lifted.verb.as_str(), lifted.pid), ("verify", dead_pid));
    assert_eq!(lock.info().verb, "reset");
}

#[test]
fn an_unreadable_lock_file_is_lifted_too() {
    let dir = tempfile::tempdir().unwrap();
    let locks = dir.path().join("locks");
    fs::create_dir_all(&locks).unwrap();
    fs::write(locks.join("s1.lock"), b"garbage").unwrap();
    let lock = SlotLock::acquire(&locks, "s1", "verify").unwrap();
    assert!(lock.lifted().is_none());
}

#[test]
fn dropping_a_guard_never_deletes_a_lock_retaken_by_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let locks = dir.path().join("locks");
    fs::create_dir_all(&locks).unwrap();
    let mine = SlotLock::acquire(&locks, "s1", "verify").unwrap();
    // Meanwhile another, live process takes the slot over (as it would after
    // lifting an orphan): its lock file replaces ours.
    let mut other = Command::new("sleep")
        .arg("30")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let theirs = serde_json::json!({
        "slot": "s1", "verb": "reset", "pid": other.id(), "since": "2026-09-09T00:00:00Z"
    });
    fs::write(locks.join("s1.lock"), serde_json::to_vec(&theirs).unwrap()).unwrap();
    drop(mine);
    let still = SlotLock::holder(&locks, "s1").unwrap();
    other.kill().unwrap();
    let _ = other.wait();
    assert_eq!(
        still.map(|h| h.pid),
        Some(theirs["pid"].as_u64().unwrap() as u32)
    );
}

/// A hold changes what `nunki` will do next, so a read verb that does not
/// mention it reports a held mission as one nobody touched. This drives the
/// real binary, because the omission was in what the CLI prints and nothing
/// below it could have caught it.
#[test]
fn status_says_a_mission_is_held_and_who_held_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, &dir.path().join("home"), "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);

    let status = || {
        let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
            .args(["-C"])
            .arg(&root)
            .args(["mission", "status", "m1"])
            .env("HOME", dir.path().join("home"))
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };

    nunki::mission::dir::create(&hq_root, "m1", &header(), "do it").unwrap();
    let store = Store::open(&hq_root).unwrap();
    let mut state = state("m1");
    store.save(&state).unwrap();
    assert!(
        !status().contains("held"),
        "the probe is worth nothing unless an unheld mission says nothing: {}",
        status()
    );

    state.hold("Alex Martin", false, "the base is being rewritten");
    store.save(&state).unwrap();
    let text = status();
    assert!(text.contains("held"), "{text}");
    assert!(text.contains("Alex Martin"), "it names who held it: {text}");
    assert!(text.contains("resume m1"), "and how to lift it: {text}");
}

/// `watch` on a held mission with no run said "none in progress" and left —
/// which reads as "it is between two runs" when it means "nothing is
/// coming". The hold is reported before the run, and it is the one that
/// decides whether anything follows.
#[test]
fn watch_says_the_hold_before_it_says_there_is_no_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, &dir.path().join("home"), "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);

    nunki::mission::dir::create(&hq_root, "m1", &header(), "do it").unwrap();
    let store = Store::open(&hq_root).unwrap();
    let mut state = state("m1");
    state.hold("Alex Martin", false, "the base is being rewritten");
    store.save(&state).unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
        .args(["-C"])
        .arg(&root)
        .args(["mission", "watch", "m1"])
        .env("HOME", dir.path().join("home"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let held = text.find("held").unwrap_or_else(|| panic!("{text}"));
    let none = text
        .find("none in progress")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(held < none, "the hold comes first: {text}");
    assert!(text.contains("Alex Martin"), "{text}");
}

/// `status` says how many security rounds were played of how many the
/// mission's rigor allows, from the frozen header, and says when the mission
/// calls no security agent at all.
#[test]
fn status_says_how_many_security_rounds_were_played_of_how_many() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, &dir.path().join("home"), "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    let status = || {
        let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
            .args(["-C"])
            .arg(&root)
            .args(["mission", "status", "m1"])
            .env("HOME", dir.path().join("home"))
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };

    let mut framed = header();
    framed.security = Security::Agent;
    framed.rigor = nunki::mission::Rigor::Standard;
    nunki::mission::dir::create(&hq_root, "m1", &framed, "do it").unwrap();
    let store = Store::open(&hq_root).unwrap();
    let mut st = state("m1");
    st.flow = Flow::new(framed.clone()).unwrap();
    use nunki::mission::flow::Event;
    for event in [
        Event::RunEnded {
            outcome: nunki::harness::Outcome::Finished(Default::default()),
            lot_done: true,
        },
        Event::RunEnded {
            outcome: nunki::harness::Outcome::Finished(Default::default()),
            lot_done: true,
        },
        Event::GatesPassed,
    ] {
        st.flow.advance(event).unwrap();
    }
    store.save(&st).unwrap();
    assert!(
        status().contains("security rounds: 0 / 1\n"),
        "{}",
        status()
    );

    st.flow
        .advance(Event::Verdict {
            verdict: nunki::mission::Verdict::Findings,
            report: "an open redirect".into(),
        })
        .unwrap();
    store.save(&st).unwrap();
    assert!(
        status().contains("security rounds: 1 / 1\n"),
        "{}",
        status()
    );

    // A mission that calls no security agent says so beside the count.
    let mut gates_only = framed;
    gates_only.security = Security::Gates;
    gates_only.rigor = nunki::mission::Rigor::Critical;
    st.flow = Flow::new(gates_only).unwrap();
    store.save(&st).unwrap();
    assert!(
        status().contains("security rounds: 0 / 3 — this mission calls no security agent"),
        "{}",
        status()
    );
}

/// A lift written before `nunki` could record one itself reads back as a
/// human's — which every lift then was — and a human's lift is still
/// written without the marker, so an older `nunki` reads a newer file.
#[test]
fn an_old_lift_reads_as_a_humans_and_a_humans_is_written_as_before() {
    let old: nunki::state::Accepted = serde_json::from_str(
        r#"{"finding":null,"why":"behind the VPN","who":"Alex Martin","head":"abc","date":"2026-09-10T00:00:00Z"}"#,
    )
    .unwrap();
    assert!(!old.by_nunki);
    let written = serde_json::to_string(&old).unwrap();
    assert!(!written.contains("by_nunki"), "{written}");

    let ours = nunki::state::Accepted {
        by_nunki: true,
        fixed_by: None,
        ..old
    };
    let written = serde_json::to_string(&ours).unwrap();
    assert!(written.contains("\"by_nunki\":true"), "{written}");
    let back: nunki::state::Accepted = serde_json::from_str(&written).unwrap();
    assert_eq!(back, ours);

    // Nor does a lift name a fix it was not given (#162): absent from an old
    // file, and not written for a plain one, so an older `nunki` still reads
    // a newer file; written and read back when it was given.
    assert_eq!(old.fixed_by, None);
    assert!(!written.contains("fixed_by"), "{written}");
    let fixed = nunki::state::Accepted {
        fixed_by: Some("0123456789abcdef0123456789abcdef01234567".into()),
        ..ours
    };
    let written = serde_json::to_string(&fixed).unwrap();
    let back: nunki::state::Accepted = serde_json::from_str(&written).unwrap();
    assert_eq!(back, fixed);
}

/// The verbs through the binary: `mission stop` asks why before anything
/// else, `mission list` says each stage in a word and `--active` keeps the
/// started ones, and `slot list` says which mission occupies each slot.
#[test]
fn the_listing_verbs_say_stage_and_occupant_and_stop_asks_why() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, &dir.path().join("home"), "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    let nunki = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_nunki"))
            .arg("-C")
            .arg(&root)
            .args(args)
            .env("HOME", dir.path().join("home"))
            .output()
            .unwrap()
    };
    nunki::mission::dir::create(&hq_root, "m1", &header(), "do it").unwrap();
    nunki::mission::dir::create(&hq_root, "m2", &header(), "later").unwrap();
    let mut started = state("m1");
    started.slot = "one".into();
    Store::open(&hq_root).unwrap().save(&started).unwrap();
    // Slots are clones beside the repository.
    fs::create_dir_all(dir.path().join("repo-slots/one/.git")).unwrap();
    fs::create_dir_all(dir.path().join("repo-slots/two/.git")).unwrap();

    let out = nunki(&["mission", "stop", "m1"]);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("--because"), "{said}");
    assert!(!Store::open(&hq_root).unwrap().load("m1").unwrap().held());

    let out = nunki(&["mission", "list"]);
    let said = String::from_utf8_lossy(&out.stdout);
    let m1 = said
        .lines()
        .find(|l| l.starts_with("m1"))
        .unwrap_or_default();
    let m2 = said
        .lines()
        .find(|l| l.starts_with("m2"))
        .unwrap_or_default();
    assert!(m1.contains("coding"), "{said}");
    assert!(m2.contains("framed"), "{said}");

    let out = nunki(&["mission", "list", "--active"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.lines().any(|l| l.starts_with("m1")), "{said}");
    assert!(!said.lines().any(|l| l.starts_with("m2")), "{said}");

    let out = nunki(&["slot", "list"]);
    let said = String::from_utf8_lossy(&out.stdout);
    let one = said
        .lines()
        .find(|l| l.starts_with("one"))
        .unwrap_or_default();
    let two = said
        .lines()
        .find(|l| l.starts_with("two"))
        .unwrap_or_default();
    assert!(one.contains("mission m1"), "{said}");
    assert!(two.contains("free"), "{said}");
}

/// A record of a campaign in flight in `slot`, partial, whose log holds
/// `lines` lines.
fn campaign_in_flight(hq_root: &std::path::Path, slot: &str, lines: usize) -> std::path::PathBuf {
    let log = hq_root.join("mutants-in-flight.log");
    fs::write(&log, "{\"progress\":1}\n".repeat(lines)).unwrap();
    nunki::mutants::write_running(
        hq_root,
        slot,
        &nunki::mutants::Running {
            off_mission: None,
            fingerprint: "abc1234def".into(),
            head: "h".into(),
            started_at: "2026-10-14T12:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log,
            deadline_minutes: 240,
            chain: nunki::mutants::Chain {
                scope: nunki::mutants::Scope::Partial {
                    since: "0123456789abcdef".into(),
                },
                ..Default::default()
            },
        },
    )
    .unwrap();
    nunki::mutants::running_path(hq_root, slot)
}

/// `mission status` lists the campaigns on file, and those are only the
/// ones that ended: a reader following a campaign was shown the last one
/// recorded, and not the one running. The campaign in flight in the
/// mission's slot is said first, from its record alone.
#[test]
fn status_says_the_campaign_in_flight_in_the_missions_slot() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, &dir.path().join("home"), "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    let status = || {
        let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
            .args(["-C"])
            .arg(&root)
            .args(["mission", "status", "m1"])
            .env("HOME", dir.path().join("home"))
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    nunki::mission::dir::create(&hq_root, "m1", &header(), "do it").unwrap();
    Store::open(&hq_root).unwrap().save(&state("m1")).unwrap();
    assert!(
        !status().contains("in flight"),
        "the probe is worth nothing unless no campaign says nothing: {}",
        status()
    );

    // Another slot's campaign is not this mission's.
    campaign_in_flight(&hq_root, "s2", 3);
    assert!(!status().contains("in flight"), "{}", status());

    campaign_in_flight(&hq_root, "s1", 3);
    let text = status();
    let line = text
        .lines()
        .find(|l| l.starts_with("campaign  abc1234 in flight"))
        .unwrap_or_else(|| panic!("no campaign in flight said: {text}"));
    for said in [
        "since 2026-10-14T12:00:00Z",
        "of 240 minute(s)",
        "partial since 0123456789ab",
        "3 line(s) in its log so far",
        "(slot s1)",
    ] {
        assert!(line.contains(said), "{said:?} in {line}");
    }
}

/// The stamps `nunki` writes read back to the second they were written
/// from, on either side of a leap day and of a year's end, and anything
/// else reads as no time at all rather than as a wrong one.
#[test]
fn a_stamp_reads_back_to_the_second_it_was_written_from() {
    for secs in [
        0,
        951_782_400,   // 2000-02-29T00:00:00Z
        1_709_251_199, // 2024-02-29T23:59:59Z
        1_798_761_599, // 2026-12-31T23:59:59Z
        1_789_865_557,
    ] {
        let stamp = nunki::state::rfc3339(secs);
        assert_eq!(nunki::state::epoch_of(&stamp), Some(secs), "{stamp}");
    }
    for bad in [
        "",
        "2026-09-18",
        "2026-09-18T22:52:37",
        "2026-09-18 22:52:37Z",
        "2026-13-18T22:52:37Z",
        "2026-09-18T24:52:37Z",
        "2026-09-18T22:52:37.5Z",
    ] {
        assert_eq!(nunki::state::epoch_of(bad), None, "{bad:?}");
    }
    assert_eq!(nunki::state::hours_said(0), "0h00");
    assert_eq!(nunki::state::hours_said(7 * 3_600 + 5 * 60 + 59), "7h05");
}

/// `mission status` says how long the mission worked — its runs and its
/// campaigns apart, and what could not be timed — and the work cap beside
/// the others (SPEC 7). This drives the real binary, as the hold's test
/// does.
#[test]
fn status_says_how_long_the_mission_worked_and_what_was_not_timed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, &dir.path().join("home"), "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    let mut capped = header();
    capped.bounds.max_work_hours = Some(8);
    nunki::mission::dir::create(&hq_root, "m1", &capped, "do it").unwrap();
    let mut held = state("m1");
    held.flow = Flow::new(capped).unwrap();
    held.spent.runs = 2;
    held.spent.timed_runs = 1;
    held.spent.run_seconds = 3_600;
    Store::open(&hq_root).unwrap().save(&held).unwrap();
    let mission = nunki::mission::dir::Paths::of(&hq_root, "m1").dir;
    fs::write(
        mission.join(nunki::mutants::TIME_FILE),
        "{\"fingerprint\":\"f1\",\"started_at\":\"2026-10-14T12:00:00Z\"}\n\
         {\"fingerprint\":\"f1\",\"started_at\":\"2026-10-14T12:00:00Z\",\"seconds\":1800}\n\
         {\"fingerprint\":\"f2\",\"started_at\":\"2026-10-14T13:00:00Z\"}\n",
    )
    .unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
        .args(["-C"])
        .arg(&root)
        .args(["mission", "status", "m1"])
        .env("HOME", dir.path().join("home"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains(
            "worked    1h30 (runs 1h00, mutation campaigns 0h30), not counting 1 run(s) \
             and 1 campaign(s) that were not timed"
        ),
        "{text}"
    );
    assert!(
        text.contains("caps: none run(s), none tokens, 8 hour(s) of work"),
        "{text}"
    );
}

/// A state an older `nunki` wrote counted its runs and never timed them:
/// they read as untimed, not as a mission that worked no time at all.
#[test]
fn runs_counted_before_runs_were_timed_read_as_untimed() {
    let older: nunki::state::Spent =
        serde_json::from_str(r#"{"runs":3,"usage":{"input_tokens":1,"output_tokens":2}}"#).unwrap();
    assert_eq!((older.run_seconds, older.untimed_runs()), (0, 3));
    assert_eq!(
        nunki::verify::worked_said(&older, &nunki::mutants::Worked::default()),
        "0h00 (runs 0h00, mutation campaigns 0h00), not counting 3 run(s) and 0 \
         campaign(s) that were not timed"
    );
}

/// A run cut before `nunki` concluded it — a harness failure, the account's
/// window, a container lost, all of which reach the flow as a run that ended
/// for a cause that is not the mission's — leaves the stage marked: the next
/// launch there continues it, and keeps `VERDICT.json` (SPEC 4.1, "le
/// verdict"). The mark is written with the transition, so it survives a
/// restarted `nunki`, and the next transition that is not a cut forgets it.
#[test]
fn a_cut_run_is_continued_until_the_flow_moves_for_another_reason() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let mut st = state("m5");
    let first = Stage::Coding {
        work: Work::Lot(0),
        attempt: 1,
    };
    assert!(!st.continues(), "a mission's first run continues nothing");

    store
        .apply(
            &mut st,
            Event::RunEnded {
                outcome: Outcome::HarnessFailure(nunki::harness::Fault::transient("rate limit")),
                lot_done: false,
            },
        )
        .unwrap();
    let back = store.load("m5").unwrap();
    assert_eq!(back.flow.stage(), &first, "a cut replays the same attempt");
    assert_eq!(back.cut, Some(first.clone()));
    assert!(back.continues(), "and the next launch continues the run");

    // A run that finished without finishing its lot: a new attempt, which is
    // a new run.
    store
        .apply(
            &mut st,
            Event::RunEnded {
                outcome: Outcome::Finished(Usage::default()),
                lot_done: false,
            },
        )
        .unwrap();
    let back = store.load("m5").unwrap();
    assert_eq!(back.cut, None);
    assert!(!back.continues());
}

/// The mark names the stage whose run was cut, and holds on that stage only:
/// a flow that stands anywhere else is about another run, whatever the mark
/// says.
#[test]
fn a_cut_holds_only_on_the_stage_it_names() {
    let mut st = state("m6");
    st.cut = Some(Stage::Gates);
    assert!(!st.continues(), "{:?}", st.flow.stage());
    st.cut = Some(st.flow.stage().clone());
    assert!(st.continues());
}

/// A state an older `nunki` wrote has no mark, and reads as no cut: its next
/// launch is a new run, and starts with an empty verdict.
#[test]
fn a_state_without_the_mark_reads_as_no_cut() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    store.save(&state("m7")).unwrap();
    let path = dir.path().join("state/missions/m7.json");
    let text = fs::read_to_string(&path).unwrap();
    assert!(
        !text.contains("\"cut\""),
        "an absent mark is not written: {text}"
    );
    let back = store.load("m7").unwrap();
    assert_eq!(back.cut, None);
    assert!(!back.continues());
}
