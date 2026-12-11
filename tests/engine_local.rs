//! What the fake engine cannot see, played against real state.
//!
//! The suite is five hundred tests against [`FakeEngine`], which answers
//! every `exec` with the next canned output whatever the argv. So it has no
//! directory a `git reset --hard` could destroy, no process a `stop` could
//! kill, and no exit status anything could come from — and six orchestration
//! defects went through it untouched, every one of them an interaction
//! between a real command and real filesystem state.
//!
//! `LocalEngine` runs what it is given, here, with container paths rewritten
//! to temporary directories. It is not the `#[ignore]`d live tests and does
//! not replace them: those exercise a real container and are the only proof
//! that counts. This one runs **in CI**, on both runners, where those never do.

use std::path::{Path, PathBuf};
use std::process::Command;

use nunki::engine::Engine;
use nunki::engine::local::LocalEngine;
use nunki::exec::{self, On};
use nunki::project::{Config, Project};
use nunki::slot::Slot;

mod common;

fn git(at: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=Local Test", "-c", "user.email=l@test"])
        .args(args)
        .output()
        .expect("git is on the path");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn project(root: &Path) -> Project {
    Project::at(
        root.join("repo"),
        Config {
            root: None,
            harness: "claude-code".into(),
            forge: vec![],
            stacks: vec!["rust".into()],
            protected_branches: vec![],
            protected_paths: Default::default(),
            account: None,
            model: None,
            bounds: Default::default(),
            credentials: None,
            run: None,
            services_file: None,
            permission_mode: "auto".to_string(),
            rigor: None,
            mutation_threshold: 80,
            mutation_jobs: None,
            forge_protection: Default::default(),
            security_findings: Default::default(),
        },
        root.join("nunki"),
    )
}

/// A slot, its clean copy, and an engine that really runs in them.
struct World {
    _dir: tempfile::TempDir,
    project: Project,
    slot: Slot,
    proof: PathBuf,
    engine: std::sync::Arc<LocalEngine>,
}

/// What `src/lib.rs` holds in a world: `keep` returning `body`, then a
/// comment naming the world — its temporary directory, the parent of its
/// tree.
///
/// The comment makes each world's commits, and so each of its campaigns,
/// its own. A campaign is named after content: a mission's after its
/// touched files (`mutants::fingerprint`), one outside missions after its
/// base commit (`offmission::campaign_id`). Two worlds that commit the same
/// bytes in the same second make the same commit, and so the same name.
/// The local engine runs every process on this machine, and a campaign's
/// stop finds what to end by that name across all of them
/// (`engine::spawn::reap_script`), so one test's read-back ended the
/// campaign of another running beside it. A real engine scans one
/// container's processes, and never meets another slot's.
fn lib_rs(tree: &Path, body: &str) -> String {
    let world = tree
        .parent()
        .and_then(|dir| dir.file_name())
        .expect("a world's tree is inside its temporary directory")
        .to_string_lossy();
    format!("pub fn keep(n: u8) -> bool {{\n    {body}\n}}\n// {world}\n")
}
fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(tree.join("src")).unwrap();
    git(&tree, &["init", "-q", "-b", "dev"]);
    std::fs::write(tree.join("src/lib.rs"), lib_rs(&tree, "n > 3")).unwrap();
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "the code as it stands"]);
    record_base(&tree);

    let proof = dir.path().join("proof");
    std::fs::create_dir_all(&proof).unwrap();
    let run = dir.path().join("run");
    std::fs::create_dir_all(&run).unwrap();

    let project = project(dir.path());
    // The copy's build cache, as the Rust stack declares it: what a refresh
    // spares, by name.
    std::fs::create_dir_all(project.fragment("rust")).unwrap();
    std::fs::write(
        project.fragment("rust").join(nunki::project::WRITABLE_FILE),
        "target\n",
    )
    .unwrap();
    let profile = nunki::run::profile_path(&project, "one");
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(
        &profile,
        "services:\n  firewall: {}\n  agent: {}\n  proof:\n    volumes: []\n",
    )
    .unwrap();

    let engine = std::sync::Arc::new(LocalEngine::new(&[
        (nunki::exec::PROOF_AT, proof.as_path()),
        (nunki::run::TREE_AT, tree.as_path()),
        (
            nunki::exec::MIRROR_AT,
            nunki::git::mirror_of(&tree).as_path(),
        ),
        (nunki::engine::spawn::RUN_DIR, run.as_path()),
    ]));
    engine.up(Path::new("profile"), "local").unwrap();

    World {
        project,
        slot: Slot {
            name: "one".into(),
            tree,
        },
        proof,
        engine,
        _dir: dir,
    }
}

/// The clean copy really is a copy, and a proof really is replayed on it.
///
/// The claim `nunki exec` rests on (SPEC 4.2): what it runs cannot see what
/// an agent left uncommitted. Against the fake, every test of this proved
/// that the argv contained `cd /work/proof` — not that the copy was clean,
/// nor that anything reset it.
#[test]
fn a_proof_is_replayed_on_a_copy_the_agent_never_touched() {
    let w = world();
    // What an agent left in its working tree, uncommitted.
    std::fs::write(
        w.slot.tree.join("src/lib.rs"),
        "pub fn keep(n: u8) -> bool {\n    true\n}\n",
    )
    .unwrap();

    let out = exec::run(
        &w.project,
        &w.slot,
        w.engine.clone(),
        &["sh".into(), "-c".into(), "cat src/lib.rs".into()],
        On::Proof,
    )
    .unwrap();

    assert!(out.ok(), "{out:?}");
    assert!(
        out.stdout.contains("n > 3"),
        "the proof saw the working tree: {}",
        out.stdout
    );
    assert!(!out.stdout.contains("true"), "{}", out.stdout);
}

/// And the refresh really destroys what is in the copy — which is why a
/// campaign rewriting it in place cannot survive one.
///
/// This is the half no fake can hold: `git reset --hard` and `git clean`
/// against a directory that exists. Without it, the refusal proved in the
/// test below guards nothing that was ever shown to need guarding.
#[test]
fn a_refresh_really_resets_the_copy() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    // A mutant, as `cargo mutants --in-place` leaves one.
    let mutated = w.proof.join("src/lib.rs");
    std::fs::write(&mutated, "pub fn keep(_n: u8) -> bool {\n    true\n}\n").unwrap();
    std::fs::write(w.proof.join("leftover.txt"), "and something untracked\n").unwrap();

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    assert!(
        std::fs::read_to_string(&mutated).unwrap().contains("n > 3"),
        "the mutant survived a refresh"
    );
    assert!(
        !w.proof.join("leftover.txt").exists(),
        "`git clean` left an untracked file behind"
    );
}

/// So a campaign in flight is refused the copy, and the mutant it is working
/// on is still there afterwards.
///
/// Both halves matter and only one of them was ever tested: that the refusal
/// happens, and that what it protects would really have been destroyed. The
/// second is what this engine exists for.
#[test]
fn a_campaign_in_flight_keeps_the_copy_it_is_rewriting() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let mutated = w.proof.join("src/lib.rs");
    std::fs::write(&mutated, "pub fn keep(_n: u8) -> bool {\n    true\n}\n").unwrap();

    nunki::mutants::write_running(
        &w.project.hq_root,
        &w.slot.name,
        &nunki::mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: git(&w.slot.tree, &["rev-parse", "HEAD"]),
            started_at: "2026-09-19T12:00:00Z".into(),
            container: nunki::engine::local::CONTAINER.into(),
            pid: Some(std::process::id()),
            log: w._dir.path().join("mutants.log"),
            deadline_minutes: u32::MAX,
        },
    )
    .unwrap();

    let answer = exec::run(
        &w.project,
        &w.slot,
        w.engine.clone(),
        &["sh".into(), "-c".into(), "cat src/lib.rs".into()],
        On::Proof,
    );

    // What it protects, asserted first: with the refusal taken out this is
    // the line that goes red, and it says why the refusal is there at all.
    assert!(
        std::fs::read_to_string(&mutated).unwrap().contains("true"),
        "the campaign lost the tree it was mutating: {answer:?}"
    );
    let refused = answer.expect_err("it was let in");
    assert!(
        refused.to_string().contains("2026-09-19T12:00:00Z"),
        "{refused}"
    );
}

/// A `stop` really ends what the engine started, which is why a launch kills
/// a campaign and why that had to be said rather than left silent.
#[test]
fn a_stop_really_ends_a_detached_process() {
    let w = world();
    let spec = w.engine.detached_command(
        Path::new("profile"),
        "local",
        nunki::compose::PROOF_SERVICE,
        &["-w".into(), nunki::exec::PROOF_AT.into()],
        &["sh".into(), "-c".into(), "sleep 120".into()],
    );
    let log = w._dir.path().join("detached.log");
    std::fs::create_dir_all(&w.proof).unwrap();
    let pid = nunki::engine::local::detach(&w.engine, &spec, &log).unwrap();

    assert_eq!(w.engine.running(), vec![pid], "it never started");

    w.engine
        .stop(
            Path::new("profile"),
            "local",
            &[nunki::compose::PROOF_SERVICE],
        )
        .unwrap();

    // Signalled, then reaped: the kill is asynchronous, so the check waits
    // for the state it asserts rather than for a fixed time.
    for _ in 0..100 {
        if w.engine.running().is_empty() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the process outlived the container it was in");
}

/// The local engine mounts the copy in the proof container alone, as a
/// generated profile does, and refuses a command that works in it through
/// any other service — an `exec` and a detached spawn alike. So every test in
/// this file that reaches the copy through a door that named the agent's
/// service would go red here rather than pass on a directory that, in a
/// real agent's container, is the image's empty `/work/proof`.
#[test]
fn a_command_in_the_copy_through_the_agents_service_is_refused() {
    let w = world();
    let in_copy = vec![
        "sh".to_string(),
        "-c".to_string(),
        format!("cd {} && pwd", nunki::exec::PROOF_AT),
    ];
    let refused = w
        .engine
        .exec(
            Path::new("profile"),
            "local",
            nunki::compose::AGENT_SERVICE,
            &in_copy,
        )
        .unwrap_err()
        .to_string();
    assert!(refused.contains("does not mount /work/proof"), "{refused}");
    let ran = w
        .engine
        .exec(
            Path::new("profile"),
            "local",
            nunki::compose::PROOF_SERVICE,
            &in_copy,
        )
        .unwrap();
    assert!(ran.ok(), "{ran:?}");
    // The tree is every container's, the agent's included.
    let in_tree = vec![
        "test".to_string(),
        "-d".to_string(),
        nunki::run::TREE_AT.to_string(),
    ];
    assert!(
        w.engine
            .exec(
                Path::new("profile"),
                "local",
                nunki::compose::AGENT_SERVICE,
                &in_tree
            )
            .unwrap()
            .ok()
    );

    let log = w._dir.path().join("detached.log");
    let spec = w.engine.detached_command(
        Path::new("profile"),
        "local",
        nunki::compose::AGENT_SERVICE,
        &["-w".into(), nunki::exec::PROOF_AT.into()],
        &["true".into()],
    );
    assert!(nunki::engine::local::detach(&w.engine, &spec, &log).is_err());
    let spec = w.engine.detached_command(
        Path::new("profile"),
        "local",
        nunki::compose::AGENT_SERVICE,
        &[],
        &["ls".into(), nunki::exec::PROOF_AT.into()],
    );
    assert!(nunki::engine::local::detach(&w.engine, &spec, &log).is_err());
}

/// A project carrying `rust` at the root and `next` in `frontend/`, each with
/// its fragment's scripts where the image mounts them, in a world whose tree
/// holds both (SPEC 4.2, "plusieurs stacks").
struct Several {
    w: World,
    project: Project,
    engine: std::sync::Arc<LocalEngine>,
}

fn several(scripts: &[(&str, &str, &str)]) -> Several {
    let w = world();
    std::fs::create_dir_all(w.slot.tree.join("frontend/app")).unwrap();
    std::fs::write(w.slot.tree.join("frontend/package.json"), "{}\n").unwrap();
    std::fs::write(w.slot.tree.join("frontend/app/page.ts"), "export {}\n").unwrap();
    git(&w.slot.tree, &["add", "-A"]);
    git(&w.slot.tree, &["commit", "-q", "-m", "a frontend"]);

    let mut project = w.project.clone();
    project.config.stacks = vec![
        "rust".into(),
        nunki::project::Stack::new("next", "frontend").unwrap(),
    ];
    for (stack, name, body) in scripts {
        let dir = project.fragment(stack);
        std::fs::create_dir_all(&dir).unwrap();
        common::write_program(dir.join(name), body);
    }
    let run = w.proof.with_file_name("run");
    let engine = std::sync::Arc::new(LocalEngine::new(&[
        (nunki::exec::PROOF_AT, w.proof.as_path()),
        (nunki::run::TREE_AT, w.slot.tree.as_path()),
        (
            nunki::exec::MIRROR_AT,
            nunki::git::mirror_of(&w.slot.tree).as_path(),
        ),
        (nunki::engine::spawn::RUN_DIR, run.as_path()),
        (nunki::run::STACK_AT, project.fragment("rust").as_path()),
        ("/work/stack-next", project.fragment("next").as_path()),
    ]));
    engine.up(Path::new("profile"), "local").unwrap();
    Several { w, project, engine }
}

fn battery_of(s: &Several) -> nunki::gate::Decision {
    decision_of(s, nunki::gate::Gate::Battery)
}

fn decision_of(s: &Several, gate: nunki::gate::Gate) -> nunki::gate::Decision {
    let header = nunki::mission::Header {
        branch: "dev".to_string(),
        base: "dev".to_string(),
        lots: vec![],
        integration: nunki::mission::Integration::None {
            reason: "none".to_string(),
        },
        security: nunki::mission::Security::Gates,
        rigor: Default::default(),
        mutation_threshold: None,
        hardening: Vec::new(),
        arbiter: None,
        run: None,
        account: None,
        model: None,
        bounds: Default::default(),
    };
    let dir = s.w.proof.with_file_name("mission");
    std::fs::create_dir_all(&dir).unwrap();
    // What gates 3 and 5 read. Their verdicts do not matter here; that they
    // can be read does, or the report is never made.
    std::fs::write(dir.join("JOURNAL.md"), "# Journal\n").unwrap();
    std::fs::write(dir.join("PR.md"), "# PR\n").unwrap();
    let report = nunki::gate::at_verification(
        &nunki::gate::Subject {
            role: nunki::harness::Role::Coder,
            tree: &s.w.slot.tree,
            journal: &dir.join("JOURNAL.md"),
            pr: &dir.join("PR.md"),
            verdict: &dir.join("VERDICT.json"),
            mission_dir: &dir,
            header: &header,
            protected_branches: &[],
            protected_paths: &Default::default(),
            services_file: None,
            coder_head: None,
        },
        &nunki::gate::Verification {
            project: &s.project,
            slot: &s.w.slot,
            engine: s.engine.clone(),
            stack: "rust",
        },
    )
    .unwrap();
    report
        .outcomes
        .into_iter()
        .find(|o| o.gate == gate)
        .expect("the gate is reported")
        .decision
}

/// Gate 6 plays every stack's battery, each in its own directory of the
/// copy, and says which stack said what. The next battery fails with 9 if it
/// is not run from `frontend/` — so a wrong directory reads as 9, not as the
/// 3 it owes.
#[test]
fn every_stack_plays_its_battery_in_its_own_directory() {
    let s = several(&[
        (
            "rust",
            "prepush.sh",
            "#!/bin/sh\n[ -f src/lib.rs ] || exit 9\nexit 0\n",
        ),
        (
            "next",
            "prepush.sh",
            "#!/bin/sh\n[ -f package.json ] || exit 9\necho 'a spec is red' >&2\nexit 3\n",
        ),
    ]);
    match battery_of(&s) {
        nunki::gate::Decision::Failed(why) => {
            assert!(why.contains("[next in frontend/]"), "{why}");
            assert!(why.contains("came back 3"), "{why}");
            assert!(why.contains("a spec is red"), "{why}");
            assert!(!why.contains("[rust]"), "the rust battery passed: {why}");
        }
        other => panic!("{other:?}"),
    }

    // Green on both is green.
    common::write_program(
        s.project.fragment("next").join("prepush.sh"),
        "#!/bin/sh\n[ -f package.json ] || exit 9\nexit 0\n",
    );
    assert_eq!(battery_of(&s), nunki::gate::Decision::Passed);
}

/// A stack whose directory the copy does not hold is red, and says so,
/// rather than running its battery from wherever it happened to be.
#[test]
fn a_stack_whose_directory_is_gone_is_red() {
    let s = several(&[
        ("rust", "prepush.sh", "#!/bin/sh\nexit 0\n"),
        ("next", "prepush.sh", "#!/bin/sh\nexit 0\n"),
    ]);
    git(&s.w.slot.tree, &["rm", "-rq", "frontend"]);
    git(&s.w.slot.tree, &["commit", "-q", "-m", "no frontend"]);
    match battery_of(&s) {
        nunki::gate::Decision::Failed(why) => {
            assert!(why.contains("frontend/ is not in the clean copy"), "{why}")
        }
        other => panic!("{other:?}"),
    }
}

/// The campaign over two stacks speaks for the project: each stack's
/// `mutation.sh` runs in its directory on its own touched paths, relative to
/// it; ids carry the stack's name and files the stack's directory; and the
/// last line says the campaign finished only when both did.
#[test]
fn a_campaign_over_several_stacks_speaks_for_the_project() {
    let rust = "#!/bin/sh\n[ -f src/lib.rs ] || exit 9\n\
                [ \"$2\" = src/lib.rs ] || exit 8\n\
                echo 'progress, not a result'\n\
                printf '%s\\n' '{\"id\":\"7\",\"file\":\"src/lib.rs\",\"line\":2,\"description\":\"replace > with >=\"}'\n\
                printf '%s\\n' '{\"campaign\":\"done\"}'\n";
    let next_done = "#!/bin/sh\n[ -f package.json ] || exit 9\n\
                     [ \"$2\" = app/page.ts ] || exit 8\n\
                     printf '%s\\n' '{\"id\":\"7\",\"file\":\"app/page.ts\",\"line\":1,\"description\":\"remove export\"}'\n\
                     printf '%s\\n' '{\"campaign\":\"done\"}'\n";
    let s = several(&[
        ("rust", "mutation.sh", rust),
        ("next", "mutation.sh", next_done),
    ]);
    let judged = nunki::run::judged(&s.project, "rust");
    let touched = vec!["src/lib.rs".to_string(), "frontend/app/page.ts".to_string()];
    let play = |s: &Several| {
        let script = nunki::mutants::several_campaigns(&judged, "abc1234", &touched);
        exec::run(
            &s.project,
            &s.w.slot,
            s.engine.clone(),
            &["sh".into(), "-c".into(), script],
            On::Proof,
        )
        .unwrap()
    };

    let out = play(&s);
    let survivors = nunki::mutants::parse(&out.stdout);
    let ids: Vec<(&str, &str)> = survivors
        .iter()
        .map(|m| (m.id.as_str(), m.file.as_str()))
        .collect();
    assert_eq!(
        ids,
        [("rust:7", "src/lib.rs"), ("next:7", "frontend/app/page.ts")],
        "{}",
        out.stdout
    );
    assert_eq!(
        out.stdout
            .lines()
            .filter(|l| l.contains("\"campaign\""))
            .count(),
        1,
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.trim_end().ends_with("{\"campaign\":\"done\"}"),
        "{}",
        out.stdout
    );

    // One stack that did not finish, and the campaign measured nothing.
    common::write_program(
        s.project.fragment("next").join("mutation.sh"),
        "#!/bin/sh\nexit 1\n",
    );
    let out = play(&s);
    assert!(!out.stdout.contains("\"campaign\""), "{}", out.stdout);
}

/// Each stack's per-file counts pass through, their paths made the
/// repository's, and the line says `by_file` only when every stack that ran
/// did: then the project's counts add up and are trusted. One stack that
/// counts no file leaves nothing a later partial campaign could be rebuilt
/// from (SPEC 4.4, the chain of campaigns).
#[test]
fn a_campaign_over_several_stacks_counts_each_file_only_when_every_stack_does() {
    let rust = "#!/bin/sh\n\
                printf '%s\\n' '{\"measured\":\"src/lib.rs\",\"tried\":3,\"found\":3}'\n\
                printf '%s\\n' '{\"campaign\":\"done\",\"tried\":3,\"found\":3,\"by_file\":true}'\n";
    let next_counting = "#!/bin/sh\n\
                         printf '%s\\n' '{\"measured\":\"app/page.ts\",\"tried\":2,\"found\":2}'\n\
                         printf '%s\\n' '{\"campaign\":\"done\",\"tried\":2,\"found\":2,\"by_file\":true}'\n";
    let s = several(&[
        ("rust", "mutation.sh", rust),
        ("next", "mutation.sh", next_counting),
    ]);
    let judged = nunki::run::judged(&s.project, "rust");
    let touched = vec!["src/lib.rs".to_string(), "frontend/app/page.ts".to_string()];
    let play = |s: &Several| {
        let script = nunki::mutants::several_campaigns(&judged, "abc1234", &touched);
        exec::run(
            &s.project,
            &s.w.slot,
            s.engine.clone(),
            &["sh".into(), "-c".into(), script],
            On::Proof,
        )
        .unwrap()
    };

    let out = play(&s);
    let files = nunki::mutants::by_file(&out.stdout, "h")
        .unwrap_or_else(|| panic!("both stacks counted: {}", out.stdout));
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        ["frontend/app/page.ts", "src/lib.rs"]
    );
    assert_eq!(files["frontend/app/page.ts"].tried, 2);
    assert_eq!(nunki::mutants::tried(&out.stdout), Some(5));

    // The next stack counts its total, and no file.
    common::write_program(
        s.project.fragment("next").join("mutation.sh"),
        "#!/bin/sh\nprintf '%s\\n' '{\"campaign\":\"done\",\"tried\":2,\"found\":2}'\n",
    );
    let out = play(&s);
    assert!(nunki::mutants::completed(&out.stdout), "{}", out.stdout);
    assert_eq!(nunki::mutants::tried(&out.stdout), Some(5));
    assert!(!out.stdout.contains("by_file"), "{}", out.stdout);
    assert_eq!(nunki::mutants::by_file(&out.stdout, "h"), None);
}

/// Gate 8 runs every stack's `security.sh` in its directory, handed its own
/// advisory database: each script here answers 69, "I could not look",
/// unless it is where it should be and reads what it should.
#[test]
fn every_stack_audits_itself_against_its_own_database() {
    let s = several(&[
        (
            "rust",
            "security.sh",
            "#!/bin/sh\n[ -f src/lib.rs ] && [ \"$2\" = /nunki/advisories ] || exit 69\nexit 0\n",
        ),
        (
            "next",
            "security.sh",
            "#!/bin/sh\n[ -f package.json ] && [ \"$2\" = /nunki/advisories-next ] || exit 69\n\
             exit 0\n",
        ),
    ]);
    assert_eq!(
        decision_of(&s, nunki::gate::Gate::MechanicalSecurity),
        nunki::gate::Decision::Passed
    );
}

/// A mission branch with a first lot and a volet after it, its stack's
/// `mutation.sh` a stand-in that names its tool's version, and an engine
/// that really runs in the slot (SPEC 4.4, the chain of campaigns).
struct Volet {
    w: World,
    project: Project,
    engine: std::sync::Arc<LocalEngine>,
    mission: PathBuf,
    /// The commit the first campaign ran on.
    first: String,
}

const STAND_IN: &str = "#!/bin/sh\n# nunki-tool-version: echo stand-in 1.0\n\
                        printf '%s\\n' '{\"campaign\":\"done\",\"tried\":0,\"found\":0}'\n";

fn volet() -> Volet {
    let w = world();
    git(&w.slot.tree, &["checkout", "-q", "-b", "mission/x"]);
    std::fs::write(
        w.slot.tree.join("src/lib.rs"),
        lib_rs(&w.slot.tree, "n > 4"),
    )
    .unwrap();
    git(&w.slot.tree, &["commit", "-q", "-am", "L1"]);
    let first = git(&w.slot.tree, &["rev-parse", "HEAD"]);
    std::fs::write(
        w.slot.tree.join("src/lib.rs"),
        lib_rs(&w.slot.tree, "n > 5"),
    )
    .unwrap();
    git(&w.slot.tree, &["commit", "-q", "-am", "volet"]);

    let project = w.project.clone();
    let fragment = project.fragment("rust");
    std::fs::create_dir_all(&fragment).unwrap();
    let script = fragment.join(nunki::mutants::SCRIPT);
    common::write_program(&script, STAND_IN);
    let run = w.proof.with_file_name("run");
    let engine = std::sync::Arc::new(LocalEngine::new(&[
        (nunki::exec::PROOF_AT, w.proof.as_path()),
        (nunki::run::TREE_AT, w.slot.tree.as_path()),
        (
            nunki::exec::MIRROR_AT,
            nunki::git::mirror_of(&w.slot.tree).as_path(),
        ),
        (nunki::engine::spawn::RUN_DIR, run.as_path()),
        (nunki::run::STACK_AT, fragment.as_path()),
    ]));
    engine.up(Path::new("profile"), "local").unwrap();
    let mission = w.proof.with_file_name("mission");
    std::fs::create_dir_all(&mission).unwrap();
    Volet {
        w,
        project,
        engine,
        mission,
        first,
    }
}

impl Volet {
    /// The first campaign, on file: full, at `first`, gate 7 green on it,
    /// and run with `tooling`.
    fn first_campaign_ran_with(&self, tooling: Option<String>) {
        nunki::mutants::write(
            &self.mission,
            &nunki::mutants::Campaign {
                stopped: None,
                files: Some(
                    [(
                        "src/lib.rs".to_string(),
                        nunki::mutants::Measured {
                            tried: 12,
                            found: Some(12),
                            on: self.first.clone(),
                        },
                    )]
                    .into_iter()
                    .collect(),
                ),
                fingerprint: "the first lot's".into(),
                head: self.first.clone(),
                date: "2026-10-07T10:00:00Z".into(),
                survivors: vec![],
                tried: Some(12),
                chain: nunki::mutants::Chain {
                    sample: None,
                    fork: Some(nunki::gate::fork_point(&self.w.slot.tree, "dev").unwrap()),
                    handed: Some(vec!["src/lib.rs".into()]),
                    named: None,
                    ran: None,
                    scope: nunki::mutants::Scope::Full {
                        why: "the first campaign of this mission".into(),
                    },
                    tooling,
                    earlier: vec![],
                },
            },
        )
        .unwrap();
    }

    /// What the slot's stack runs with now, read the way a launch reads it:
    /// the digest, or `None` when it could not be read.
    fn tooling_now(&self) -> Option<String> {
        nunki::mutants::tooling(
            &self.project,
            &self.w.slot,
            self.engine.clone(),
            &nunki::run::judged(&self.project, "rust"),
            &["src/lib.rs".to_string()],
        )
        .unwrap()
        .ok()
    }

    fn launch(&self, rigor: nunki::mission::Rigor) -> nunki::mutants::Progress {
        nunki::mutants::campaign(
            &self.project,
            &self.w.slot,
            self.engine.clone(),
            &self.mission,
            "rust",
            &nunki::mutants::Asked {
                base: "dev",
                budget_minutes: 45,
                replay: nunki::mutants::Replay::WhenChanged,
                rigor,
                threshold: 80,
                hardening: &[],
            },
        )
        .unwrap()
    }

    fn launched_as(&self) -> nunki::mutants::Chain {
        nunki::mutants::read_running(&self.project.hq_root, &self.w.slot.name)
            .unwrap()
            .expect("the campaign is filed as in flight")
            .chain
    }
}

/// A mission's campaign is timed from its launch (SPEC 7, `max_work_hours`):
/// untimed while it runs — said, never zero — and timed once read back ended.
#[test]
fn a_campaign_is_untimed_while_it_runs_and_timed_once_read_back() {
    let v = volet();
    match v.launch(nunki::mission::Rigor::Critical) {
        nunki::mutants::Progress::Started { .. } => {}
        other => panic!("the campaign was not launched: {other:?}"),
    }
    assert_eq!(
        nunki::mutants::worked(&v.mission).unwrap(),
        nunki::mutants::Worked {
            seconds: 0,
            untimed: 1
        }
    );
    let started = std::time::Instant::now();
    let ended = loop {
        match v.launch(nunki::mission::Rigor::Critical) {
            nunki::mutants::Progress::Running { .. }
                if started.elapsed() < std::time::Duration::from_secs(30) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(100))
            }
            other => break other,
        }
    };
    assert!(
        !matches!(ended, nunki::mutants::Progress::Running { .. }),
        "{ended:?}"
    );
    assert_eq!(nunki::mutants::worked(&v.mission).unwrap().untimed, 0);
}

/// What sizes a campaign reaches the script `nunki` launches (SPEC 4.4,
/// gate 7: the budget): the mission's budget in seconds, the project's pace
/// on file, and — for a partial campaign — the fraction of the campaign it
/// continues. A full one is handed no fraction.
#[test]
fn a_launched_campaign_is_handed_its_budget_its_pace_and_its_chains_fraction() {
    let v = volet();
    let script = v.project.fragment("rust").join(nunki::mutants::SCRIPT);
    common::write_program(
        &script,
        "#!/bin/sh\n# nunki-tool-version: echo stand-in 1.0\n\
         env | grep '^NUNKI_MUTATION_' | sort > nunki-sizing.tmp\n\
         mv nunki-sizing.tmp nunki-sizing.txt\n\
         printf '%s\\n' '{\"campaign\":\"done\",\"tried\":0,\"found\":0}'\n",
    );
    std::fs::write(
        v.project.hq_root.join(nunki::mutants::PACE_FILE),
        "{\"seconds\":47,\"tried\":40,\"date\":\"2026-10-15T10:00:00Z\"}\n",
    )
    .unwrap();
    v.first_campaign_ran_with(v.tooling_now());
    let mut on_file = nunki::mutants::read(&v.mission).unwrap().unwrap();
    on_file.chain.sample = Some(nunki::mutants::Sample {
        k: 3,
        listed: 36,
        paced: Some(60),
        extras: None,
    });
    nunki::mutants::write(&v.mission, &on_file).unwrap();

    // Written under another name and renamed: the test waits for the name,
    // and a file still being written read empty on Linux, where it raced.
    let sizing = || {
        let at = v.w.proof.join("nunki-sizing.txt");
        let started = std::time::Instant::now();
        while !at.exists() && started.elapsed() < std::time::Duration::from_secs(20) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let said = std::fs::read_to_string(&at).expect("the script ran");
        std::fs::remove_file(&at).unwrap();
        said
    };
    match v.launch(nunki::mission::Rigor::Standard) {
        nunki::mutants::Progress::Started { scope, .. } => {
            assert!(scope.since().is_some(), "{scope:?}")
        }
        other => panic!("the campaign was not launched: {other:?}"),
    }
    assert_eq!(
        sizing(),
        "NUNKI_MUTATION_BUDGET=2700\nNUNKI_MUTATION_JOBS=1\nNUNKI_MUTATION_PACE=47\n\
         NUNKI_MUTATION_SAMPLE=3\n"
    );
}

/// At standard, after a passing campaign run with the same script and tool,
/// a volet's campaign is launched partial from that campaign's `HEAD`, and
/// filed so: what it is recorded with once it ends.
#[test]
fn at_standard_a_volets_campaign_is_launched_partial_from_the_previous_head() {
    let v = volet();
    let tooling = v.tooling_now();
    assert!(tooling.is_some(), "the stand-in names its version");
    v.first_campaign_ran_with(tooling.clone());

    let progress = v.launch(nunki::mission::Rigor::Standard);
    let partial = nunki::mutants::Scope::Partial {
        since: v.first.clone(),
    };
    match progress {
        nunki::mutants::Progress::Started { scope, .. } => assert_eq!(scope, partial),
        other => panic!("the campaign was not launched: {other:?}"),
    }
    let chain = v.launched_as();
    assert_eq!(chain.scope, partial);
    assert_eq!(chain.tooling, tooling);
}

/// The recheck after a volet measures again the campaign's survivors in the
/// files unchanged since: by name when its stack's script looks for a name
/// in every file, handed no such file; by their files when it does not,
/// those files then measured again whole (SPEC 4.4: one campaign, then a
/// recheck). Either way in one invocation, and filed with what it named.
#[test]
fn a_recheck_hands_the_unchanged_files_survivors_by_name_or_their_files() {
    for anywhere in [true, false] {
        let v = volet();
        let tree = &v.w.slot.tree;
        std::fs::write(
            tree.join("src/kept.rs"),
            "pub fn kept() -> u8 {\n    1\n}\n",
        )
        .unwrap();
        git(tree, &["add", "src/kept.rs"]);
        git(tree, &["commit", "-q", "-m", "kept"]);
        let campaign_head = git(tree, &["rev-parse", "HEAD"]);
        std::fs::write(tree.join("src/lib.rs"), lib_rs(tree, "n > 6")).unwrap();
        git(tree, &["commit", "-q", "-am", "a second volet"]);

        let marks = if anywhere {
            format!(
                "{}\n{}\n",
                nunki::mutants::BY_NAME_MARK,
                nunki::mutants::BY_NAME_ANYWHERE_MARK
            )
        } else {
            format!("{}\n", nunki::mutants::BY_NAME_MARK)
        };
        common::write_program(
            v.project.fragment("rust").join(nunki::mutants::SCRIPT),
            format!(
                "#!/bin/sh\n# nunki-tool-version: echo stand-in 1.0\n{marks}\
                 shift\n\
                 {{ printf 'paths %s\\n' \"$*\"; printf 'names %s\\n' \"${{NUNKI_MUTATION_NAMES:-none}}\"; }} \
                 > nunki-recheck.tmp\n\
                 mv nunki-recheck.tmp nunki-recheck.txt\n\
                 printf '%s\\n' '{{\"campaign\":\"done\",\"tried\":0,\"found\":0}}'\n"
            ),
        );
        v.first_campaign_ran_with(v.tooling_now());
        let survivor = nunki::mutants::Survivor {
            id: "src/kept.rs:2:5: replace kept -> u8 with 0".into(),
            file: "src/kept.rs".into(),
            line: 2,
            end_line: Some(2),
            description: "replace kept -> u8 with 0".into(),
            outcome: None,
            refused: None,
            found_on: None,
        };
        let mut on_file = nunki::mutants::read(&v.mission).unwrap().unwrap();
        on_file.head = campaign_head.clone();
        on_file.survivors = vec![survivor.clone()];
        on_file.files = Some(
            [("src/lib.rs", 12), ("src/kept.rs", 3)]
                .into_iter()
                .map(|(file, tried)| {
                    (
                        file.to_string(),
                        nunki::mutants::Measured {
                            tried,
                            found: Some(tried),
                            on: campaign_head.clone(),
                        },
                    )
                })
                .collect(),
        );
        on_file.tried = Some(15);
        nunki::mutants::write(&v.mission, &on_file).unwrap();
        nunki::mutants::write_triage(
            &v.mission,
            &[(
                survivor.id.clone(),
                nunki::mutants::Triage::EquivalentProposed {
                    why: "only a log line reads it".into(),
                },
            )]
            .into_iter()
            .collect(),
        )
        .unwrap();

        match v.launch(nunki::mission::Rigor::Standard) {
            nunki::mutants::Progress::Started { scope, .. } => {
                assert_eq!(scope.since(), Some(campaign_head.as_str()), "{scope:?}")
            }
            other => panic!("the recheck was not launched: {other:?}"),
        }
        let at = v.w.proof.join("nunki-recheck.txt");
        let started = std::time::Instant::now();
        while !at.exists() && started.elapsed() < std::time::Duration::from_secs(20) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let said = std::fs::read_to_string(&at).expect("the script ran");
        let chain = v.launched_as();
        if anywhere {
            assert_eq!(
                said,
                format!("paths src/lib.rs\nnames [{:?}]\n", survivor.id),
                "by name, its file not handed"
            );
            assert_eq!(chain.named, Some(vec![survivor.id.clone()]));
            assert_eq!(chain.handed, Some(vec!["src/lib.rs".to_string()]));
        } else {
            assert_eq!(
                said, "paths src/kept.rs src/lib.rs\nnames none\n",
                "by file"
            );
            assert_eq!(chain.named, None);
            assert_eq!(
                chain.handed,
                Some(vec!["src/kept.rs".to_string(), "src/lib.rs".to_string()])
            );
        }
    }
}

/// The same volet with a script edited since the first campaign: full, and
/// the record says why.
#[test]
fn a_campaign_after_its_script_changed_is_launched_full() {
    let v = volet();
    v.first_campaign_ran_with(v.tooling_now());
    common::write_program(
        v.project.fragment("rust").join(nunki::mutants::SCRIPT),
        format!("{STAND_IN}# edited since\n"),
    );

    v.launch(nunki::mission::Rigor::Standard);
    match v.launched_as().scope {
        nunki::mutants::Scope::Full { why } => {
            assert!(
                why.contains("mutation.sh or its tool's version changed"),
                "{why}"
            )
        }
        partial => panic!("an edited script continued the chain: {partial:?}"),
    }
}

/// At critical, after a full campaign that passed over two files, a volet
/// touching one of them gets a campaign over that file only: partial from
/// the first campaign's `HEAD`, run with what it ran with, handed nothing
/// else (SPEC 4.4, the chain of campaigns).
#[test]
fn at_critical_a_volet_touching_one_file_gets_a_campaign_over_that_file_only() {
    let mut v = volet();
    let tree = v.w.slot.tree.clone();
    std::fs::write(tree.join("src/two.rs"), "pub fn two() -> u8 {\n    2\n}\n").unwrap();
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "a second file"]);
    v.first = git(&tree, &["rev-parse", "HEAD"]);
    let tooling = v.tooling_now();
    v.first_campaign_ran_with(tooling.clone());
    let mut first = nunki::mutants::read(&v.mission).unwrap().unwrap();
    first.files.as_mut().unwrap().insert(
        "src/two.rs".into(),
        nunki::mutants::Measured {
            tried: 8,
            found: Some(8),
            on: v.first.clone(),
        },
    );
    first.tried = Some(20);
    first.chain.handed = Some(vec!["src/lib.rs".into(), "src/two.rs".into()]);
    nunki::mutants::write(&v.mission, &first).unwrap();

    std::fs::write(tree.join("src/lib.rs"), lib_rs(&tree, "n > 6")).unwrap();
    git(&tree, &["commit", "-q", "-am", "volet: one file"]);

    let partial = nunki::mutants::Scope::Partial {
        since: v.first.clone(),
    };
    match v.launch(nunki::mission::Rigor::Critical) {
        nunki::mutants::Progress::Started { scope, .. } => assert_eq!(scope, partial),
        other => panic!("the campaign was not launched: {other:?}"),
    }
    let chain = v.launched_as();
    assert_eq!(chain.scope, partial);
    assert_eq!(chain.handed, Some(vec!["src/lib.rs".to_string()]));
    assert_eq!(chain.tooling, tooling);
}

/// At critical, the same volet asked `--again` is full, and says so.
#[test]
fn at_critical_a_volets_campaign_asked_again_is_launched_full() {
    let v = volet();
    v.first_campaign_ran_with(v.tooling_now());
    nunki::mutants::campaign(
        &v.project,
        &v.w.slot,
        v.engine.clone(),
        &v.mission,
        "rust",
        &nunki::mutants::Asked {
            base: "dev",
            budget_minutes: 45,
            replay: nunki::mutants::Replay::Now,
            rigor: nunki::mission::Rigor::Critical,
            threshold: 80,
            hardening: &[],
        },
    )
    .unwrap();
    let chain = v.launched_as();
    assert!(
        matches!(&chain.scope, nunki::mutants::Scope::Full { why } if why.contains("--again")),
        "{chain:?}"
    );
}

/// At prototype, which owes no campaign to chain, one asked for anyway is
/// full, and says why.
#[test]
fn at_prototype_a_volets_campaign_is_launched_full() {
    let v = volet();
    v.first_campaign_ran_with(v.tooling_now());
    v.launch(nunki::mission::Rigor::Prototype);
    let chain = v.launched_as();
    assert!(
        matches!(&chain.scope, nunki::mutants::Scope::Full { why } if why.contains("prototype")),
        "{chain:?}"
    );
}

/// The previous campaign's commit rewritten out of the branch: no diff to
/// continue from, and the campaign is full.
#[test]
fn a_campaign_whose_previous_head_left_the_branch_is_launched_full() {
    let mut v = volet();
    let tooling = v.tooling_now();
    // The first lot amended: its campaign's commit is no ancestor any more.
    git(
        &v.w.slot.tree,
        &["checkout", "-q", "-b", "elsewhere", &v.first],
    );
    git(
        &v.w.slot.tree,
        &["commit", "-q", "--amend", "-m", "L1, rewritten"],
    );
    v.first = git(&v.w.slot.tree, &["rev-parse", "HEAD"]);
    git(&v.w.slot.tree, &["checkout", "-q", "mission/x"]);
    v.first_campaign_ran_with(tooling);

    v.launch(nunki::mission::Rigor::Standard);
    match v.launched_as().scope {
        nunki::mutants::Scope::Full { why } => {
            assert!(why.contains("not an ancestor"), "{why}")
        }
        partial => panic!("a commit off the branch continued the chain: {partial:?}"),
    }
}

/// The previous campaign left below the threshold: gate 7 did not pass on
/// it, and the campaign is full.
#[test]
fn a_campaign_after_one_gate_seven_did_not_pass_is_launched_full() {
    let v = volet();
    v.first_campaign_ran_with(v.tooling_now());
    let mut first = nunki::mutants::read(&v.mission).unwrap().unwrap();
    first.survivors = (1..=3)
        .map(|line| nunki::mutants::Survivor {
            id: format!("s{line}"),
            file: "src/lib.rs".into(),
            line,
            end_line: None,
            description: "replace > with <".into(),
            outcome: None,
            refused: None,
            found_on: None,
        })
        .collect();
    first.tried = Some(10);
    nunki::mutants::write(&v.mission, &first).unwrap();

    v.launch(nunki::mission::Rigor::Standard);
    match v.launched_as().scope {
        nunki::mutants::Scope::Full { why } => {
            assert!(why.contains("gate 7 did not pass"), "{why}");
            assert!(why.contains("7 of 10"), "{why}");
        }
        partial => panic!("a red campaign was continued: {partial:?}"),
    }
}

/// The previous campaign's share rests on a test nothing in the tree is
/// called: gate 7 would not pass on it, and the campaign is full.
#[test]
fn a_campaign_after_one_resting_on_a_missing_test_is_launched_full() {
    let v = volet();
    v.first_campaign_ran_with(v.tooling_now());
    let mut first = nunki::mutants::read(&v.mission).unwrap().unwrap();
    first.survivors = vec![nunki::mutants::Survivor {
        id: "s1".into(),
        file: "src/lib.rs".into(),
        line: 2,
        end_line: None,
        description: "replace > with <".into(),
        outcome: None,
        refused: None,
        found_on: None,
    }];
    nunki::mutants::write(&v.mission, &first).unwrap();
    nunki::mutants::write_triage(
        &v.mission,
        &[(
            "s1".to_string(),
            nunki::mutants::Triage::Killed {
                test: "a_test_nobody_wrote".into(),
            },
        )]
        .into_iter()
        .collect(),
    )
    .unwrap();

    v.launch(nunki::mission::Rigor::Standard);
    match v.launched_as().scope {
        nunki::mutants::Scope::Full { why } => {
            assert!(why.contains("a_test_nobody_wrote"), "{why}")
        }
        partial => panic!("a campaign resting on a missing test was continued: {partial:?}"),
    }
}

/// The security reviewer's case, under the file-level chain (HQ review of
/// c4f2533): a full campaign left a survivor in `src/lib.rs` with a proposal
/// awaiting the HQ, and the volet only renames the file. The next campaign
/// is partial and is handed the file under its new name, with the fork
/// point as its base — every mutant in it tried again — and once recorded,
/// the old file's survivor and its proposal are gone with it, its count
/// replaced by the new file's. Never the survivor dropped with nothing
/// tried in its place.
#[test]
fn after_a_survivors_file_is_renamed_its_mutants_are_tried_again() {
    let v = volet();
    let tooling = v.tooling_now();
    let pending = nunki::mutants::Survivor {
        found_on: None,
        id: "src/lib.rs:2:7: replace > with >= in keep".into(),
        file: "src/lib.rs".into(),
        line: 2,
        end_line: Some(2),
        description: "replace > with >= in keep".into(),
        outcome: Some(nunki::mutants::Triage::ProposedByNunki {
            why: "the same mutation the HQ ruled on before".into(),
            from: nunki::mutants::ProposedFrom::Carried {
                commit: v.first.clone(),
            },
        }),
        refused: None,
    };
    v.first_campaign_ran_with(tooling);
    let mut previous = nunki::mutants::read(&v.mission).unwrap().unwrap();
    previous.survivors = vec![pending];
    nunki::mutants::write(&v.mission, &previous).unwrap();

    git(&v.w.slot.tree, &["mv", "src/lib.rs", "src/moved.rs"]);
    git(&v.w.slot.tree, &["commit", "-q", "-m", "volet: a rename"]);
    let head = git(&v.w.slot.tree, &["rev-parse", "HEAD"]);
    v.launch(nunki::mission::Rigor::Standard);
    let chain = v.launched_as();
    assert_eq!(
        chain.scope,
        nunki::mutants::Scope::Partial {
            since: v.first.clone()
        }
    );

    // What it runs: the file under its new name, from the fork point.
    let tree = &v.w.slot.tree;
    let fork = nunki::gate::fork_point(tree, "dev").unwrap();
    let touched = nunki::gate::touched_since_base(tree, "dev").unwrap();
    let cmd = nunki::mutants::launch_command(
        tree,
        &nunki::run::judged(&v.project, "rust"),
        "fp",
        &touched,
        &fork,
        &chain.scope,
        1,
    )
    .unwrap();
    assert!(cmd.args.contains(&"src/moved.rs".to_string()), "{cmd:?}");
    assert_eq!(
        cmd.env.get(nunki::mutants::BASE_ENV).map(String::as_str),
        Some(fork.as_str())
    );

    // What it records: the renamed file measured again, the old one gone.
    let log = "{\"measured\":\"src/moved.rs\",\"tried\":5,\"found\":5}\n\
               {\"campaign\":\"done\",\"tried\":5,\"found\":5,\"by_file\":true}\n";
    nunki::mutants::record_finished_with_registry(
        &v.mission,
        &v.project.hq_root,
        tree,
        "fp",
        &head,
        log,
        &chain,
    )
    .unwrap();
    let recorded = nunki::mutants::read(&v.mission).unwrap().unwrap();
    assert!(
        recorded.survivors.iter().all(|s| s.file != "src/lib.rs"),
        "{recorded:?}"
    );
    let files = recorded.files.expect("the chain was rebuilt");
    assert_eq!(files.keys().collect::<Vec<_>>(), ["src/moved.rs"]);
    assert_eq!(files["src/moved.rs"].on, head);
    assert_eq!(recorded.tried, Some(5));
}

/// HQ review of 00f8e51: a partial campaign requires the fork point the
/// previous one ran from. Here the base cherry-picks a hunk of the branch
/// and the branch merges the base: the fork point moves, and with it what
/// the branch changed in every file — the cherry-picked hunk is the base's
/// now — so the next campaign is full, and says why. Without the merge, the
/// same chain continues partial.
#[test]
fn after_the_branch_merges_a_base_that_moved_the_next_campaign_is_full() {
    let v = volet();
    let tree = &v.w.slot.tree;
    std::fs::write(tree.join("src/two.rs"), "pub fn two() -> u8 {\n    2\n}\n").unwrap();
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-q", "-m", "a second file"]);
    let picked = git(tree, &["rev-parse", "HEAD"]);
    v.first_campaign_ran_with(v.tooling_now());
    v.launch(nunki::mission::Rigor::Standard);
    assert!(
        matches!(v.launched_as().scope, nunki::mutants::Scope::Partial { .. }),
        "{:?}",
        v.launched_as()
    );
    nunki::mutants::forget_running(&v.project.hq_root, &v.w.slot.name).unwrap();

    let before = nunki::gate::fork_point(tree, "dev").unwrap();
    git(tree, &["checkout", "-q", "dev"]);
    git(tree, &["cherry-pick", &picked]);
    // The project's base moves, and the host records it again, as a launch
    // does: the gates read the base from that record alone.
    let project = tree.with_file_name(format!(
        "{}-project.git",
        tree.file_name().unwrap().to_string_lossy()
    ));
    git(tree, &["push", "-q", project.to_str().unwrap(), "dev"]);
    nunki::git::SlotGit::open(tree)
        .unwrap()
        .fetch_origin(&project)
        .unwrap();
    git(tree, &["checkout", "-q", "mission/x"]);
    git(tree, &["merge", "-q", "--no-edit", "dev"]);
    let after = nunki::gate::fork_point(tree, "dev").unwrap();
    assert_ne!(before, after, "the fork point moved");

    v.launch(nunki::mission::Rigor::Standard);
    match v.launched_as().scope {
        nunki::mutants::Scope::Full { why } => {
            assert!(why.contains("fork point moved"), "{why}");
            assert!(why.contains(&after[..12]), "{why}");
        }
        partial => panic!("a moved fork point continued the chain: {partial:?}"),
    }
    assert_eq!(v.launched_as().fork.as_deref(), Some(after.as_str()));
}

/// A previous campaign that counted a path no file answers to — the
/// reviewer's `src/co`, from a template that cut a path at its colon — is
/// not carried: launched, the next campaign is full and names it.
#[test]
fn a_campaign_after_one_that_counted_no_such_file_is_launched_full() {
    let v = volet();
    v.first_campaign_ran_with(v.tooling_now());
    let mut previous = nunki::mutants::read(&v.mission).unwrap().unwrap();
    let files = previous.files.as_mut().unwrap();
    files.insert(
        "src/co".into(),
        nunki::mutants::Measured {
            tried: 3,
            found: Some(3),
            on: v.first.clone(),
        },
    );
    previous.tried = Some(15);
    nunki::mutants::write(&v.mission, &previous).unwrap();

    v.launch(nunki::mission::Rigor::Standard);
    match v.launched_as().scope {
        nunki::mutants::Scope::Full { why } => {
            assert!(why.contains("cannot be carried: src/co"), "{why}")
        }
        partial => panic!("a count no file answers to was carried: {partial:?}"),
    }
}

/// What `run::branch` does at launch: the host records the mission's base
/// from the project's repository (`refs/nunki/origin/*` in the slot's
/// mirror), and the gates judge against that record alone. A bare copy of
/// the slot, taken now, before any agent commit, stands in for the project.
fn record_base(tree: &Path) {
    let name = tree.file_name().unwrap().to_string_lossy().into_owned();
    let project = tree.with_file_name(format!("{name}-project.git"));
    git(
        tree.parent().unwrap(),
        &[
            "clone",
            "-q",
            "--bare",
            tree.to_str().unwrap(),
            project.to_str().unwrap(),
        ],
    );
    nunki::git::SlotGit::open(tree)
        .unwrap()
        .fetch_origin(&project)
        .unwrap();
}

/// The local engine lifts no service, so it lists none, and a request to
/// take containers down is refused rather than answered as done: a removal
/// reported without happening would leave a stale definition running and
/// a launch believing it had gone.
#[test]
fn the_local_engine_lists_no_service_and_refuses_to_remove_one() {
    let engine = LocalEngine::new(&[]);
    assert!(engine.containers("local").unwrap().is_empty());
    match engine.remove("local", &["stale".to_string()]) {
        Err(nunki::engine::EngineError::Command { status, stderr, .. }) => {
            assert_eq!(status, "unsupported");
            assert!(stderr.contains("does not implement remove"), "{stderr}");
        }
        other => panic!("a removal the engine cannot do was answered {other:?}"),
    }
}

/// Asked which containers are up and what they mount, the local engine
/// refuses rather than answer "none": `slot rebuild --slot` would read an
/// empty answer as nothing writing the slot's tree, and build while
/// something did.
#[test]
fn the_local_engine_refuses_to_say_which_containers_are_up() {
    let engine = LocalEngine::new(&[]);
    match engine.writers("local") {
        Err(nunki::engine::EngineError::Command { status, stderr, .. }) => {
            assert_eq!(status, "unsupported");
            assert!(stderr.contains("does not implement writers"), "{stderr}");
        }
        other => panic!("a question the engine cannot answer was answered {other:?}"),
    }
}

/// Stops whatever still carries `NUNKI_RUN=<run>` on this machine when it
/// goes out of scope, so a test whose stop failed leaves no loop behind.
#[cfg(target_os = "linux")]
struct Reaper(String);

#[cfg(target_os = "linux")]
impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = Command::new("sh")
            .args(["-c", &nunki::engine::spawn::reap_script(&self.0)])
            .output();
    }
}

/// A stand-in campaign, written to `at`: a script that starts a child,
/// which starts a grandchild that ignores `TERM` and runs `body` every
/// 100 ms — the shape of `mutation.sh`, `cargo-mutants` and a test binary.
#[cfg(target_os = "linux")]
fn stand_in(at: &Path, body: &str) -> PathBuf {
    std::fs::create_dir_all(at).unwrap();
    let scripts = [
        (
            "campaign.sh",
            format!("#!/bin/sh\n{}/child.sh &\nwait\n", at.display()),
        ),
        (
            "child.sh",
            format!("#!/bin/sh\n{}/grandchild.sh &\nwait\n", at.display()),
        ),
        (
            "grandchild.sh",
            format!("#!/bin/sh\ntrap '' TERM\nwhile :; do {body}; sleep 0.1; done\n"),
        ),
    ];
    for (name, text) in scripts {
        common::write_program(at.join(name), text);
    }
    at.join("campaign.sh")
}

/// Launch `program` the way `mutants::campaign` does — through
/// `ContainerSpawner`, so with its wrapper and its `NUNKI_RUN` tag, the
/// log's stem — and give back the spawner and the record it would file.
#[cfg(target_os = "linux")]
fn launch_stand_in(
    w: &World,
    program: &Path,
    fingerprint: &str,
) -> (
    nunki::engine::spawn::ContainerSpawner,
    nunki::mutants::Running,
) {
    use nunki::harness::spawn::{CommandSpec, Spawner};

    let log = w
        ._dir
        .path()
        .join("runs")
        .join(format!("mutants-{fingerprint}.log"));
    let spawner = nunki::engine::spawn::ContainerSpawner::new(
        w.engine.clone(),
        nunki::run::profile_path(&w.project, &w.slot.name),
        "local",
        nunki::compose::AGENT_SERVICE,
    )
    .identified_by(fingerprint);
    let spawned = spawner
        .spawn(
            &CommandSpec {
                program: program.display().to_string(),
                args: vec![fingerprint.to_string()],
                cwd: w._dir.path().to_path_buf(),
                env: Default::default(),
            },
            &log,
        )
        .unwrap();
    let running = nunki::mutants::Running {
        chain: Default::default(),
        fingerprint: fingerprint.to_string(),
        head: git(&w.slot.tree, &["rev-parse", "HEAD"]),
        started_at: "2026-10-15T12:00:00Z".into(),
        container: spawned.container,
        pid: spawned.pid,
        log,
        deadline_minutes: u32::MAX,
        off_mission: None,
    };
    (spawner, running)
}

/// Wait until `file` exists and is not empty, or panic.
#[cfg(target_os = "linux")]
fn until_written(file: &Path) {
    assert!(
        grows_past(file, 0),
        "the stand-in campaign never wrote {}",
        file.display()
    );
}

/// Whether `file` grows longer than `len` bytes within ten seconds.
///
/// Progress is waited for as a state, not for a fixed time. The stand-in's
/// grandchild appends every 100 ms. On a busy CI runner, one append (a fork
/// of `sleep`, then a write) can take longer than any short fixed window.
/// A slow machine then only makes the answer come later; it does not change
/// the answer. Ten seconds is a bound for a process that has stopped
/// writing, not a time anyone expects to wait.
#[cfg(target_os = "linux")]
fn grows_past(file: &Path, len: u64) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        if std::fs::metadata(file)
            .map(|m| m.len() > len)
            .unwrap_or(false)
        {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// The stop every path shares ends the whole campaign, down to a grandchild
/// that ignores `TERM`: nothing carries the tag afterwards, and what the
/// grandchild was writing stops growing. Real processes, found through
/// `/proc` by the same shell an agent image runs.
#[cfg(target_os = "linux")]
#[test]
fn a_campaign_is_stopped_whole_down_to_a_grandchild_that_ignores_term() {
    let w = world();
    let fingerprint = format!("stopwhole{}", std::process::id());
    let _reaper = Reaper(format!("mutants-{fingerprint}"));
    let grown = w._dir.path().join("grown");
    let program = stand_in(
        &w._dir.path().join("stand-in"),
        &format!("echo x >> {}", grown.display()),
    );
    let (spawner, running) = launch_stand_in(&w, &program, &fingerprint);
    until_written(&grown);

    let halt = nunki::mutants::stop_whole(&spawner, &running);

    assert!(
        matches!(halt, nunki::engine::spawn::Halt::Done { .. }),
        "{halt:?}"
    );
    let left = Command::new("sh")
        .args([
            "-c",
            &nunki::engine::spawn::left_script(&format!("mutants-{fingerprint}")),
        ])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&left.stdout).trim(), "nunki-left");
    let before = std::fs::metadata(&grown).unwrap().len();
    std::thread::sleep(std::time::Duration::from_secs(2));
    assert_eq!(
        std::fs::metadata(&grown).unwrap().len(),
        before,
        "the grandchild is still writing"
    );
}

/// `--cancel` on a campaign that is rewriting the copy: stopped whole,
/// recorded, forgotten, and the copy put back to its commit — no mutated
/// file is left in it, and none appears afterwards.
#[cfg(target_os = "linux")]
#[test]
fn a_campaign_called_off_leaves_the_copy_as_its_commit_holds_it() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let fingerprint = format!("calledoff{}", std::process::id());
    let _reaper = Reaper(format!("mutants-{fingerprint}"));
    let mutated = w.proof.join("src/lib.rs");
    let program = stand_in(
        &w._dir.path().join("stand-in"),
        &format!(
            "printf 'pub fn keep(_n: u8) -> bool {{\\n    true\\n}}\\n' > {}",
            mutated.display()
        ),
    );
    let (_spawner, running) = launch_stand_in(&w, &program, &fingerprint);
    nunki::mutants::write_running(&w.project.hq_root, &w.slot.name, &running).unwrap();
    for _ in 0..100 {
        if std::fs::read_to_string(&mutated)
            .unwrap_or_default()
            .contains("true")
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(std::fs::read_to_string(&mutated).unwrap().contains("true"));
    let mission = w._dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();

    let cancelled = nunki::mutants::cancel(
        &w.project,
        &w.slot,
        w.engine.clone(),
        &mission,
        "the coder rewrites it",
    )
    .unwrap();

    assert_eq!(
        cancelled,
        nunki::mutants::Cancelled::Stopped {
            survivors: 0,
            reset: nunki::mutants::Reset::Done
        }
    );
    assert!(
        nunki::mutants::read_running(&w.project.hq_root, &w.slot.name)
            .unwrap()
            .is_none()
    );
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert!(
        std::fs::read_to_string(&mutated).unwrap().contains("n > 3"),
        "a mutated file is in the copy after the call-off"
    );
}

/// The script is killed — by something the campaign ran, say — while what
/// it started keeps writing: `--cancel` finds the script ended, and still
/// stops what carries the campaign's tag before it forgets anything. Real
/// processes; the grandchild ignores `TERM`.
#[cfg(target_os = "linux")]
#[test]
fn a_campaign_whose_script_was_killed_is_called_off_whole() {
    let w = world();
    let fingerprint = format!("orphaned{}", std::process::id());
    let _reaper = Reaper(format!("mutants-{fingerprint}"));
    let grown = w._dir.path().join("grown");
    let program = stand_in(
        &w._dir.path().join("stand-in"),
        &format!("echo x >> {}", grown.display()),
    );
    let (_spawner, running) = launch_stand_in(&w, &program, &fingerprint);
    nunki::mutants::write_running(&w.project.hq_root, &w.slot.name, &running).unwrap();
    until_written(&grown);
    let script = running.pid.expect("the stand-in published its pid");
    assert!(
        Command::new("sh")
            .args(["-c", &format!("kill -KILL {script}")])
            .status()
            .unwrap()
            .success()
    );
    // Its children are reparented and go on: the grandchild writes again.
    // That is waited for, not given a fixed window (`grows_past`).
    let before = std::fs::metadata(&grown).unwrap().len();
    assert!(
        grows_past(&grown, before),
        "the stand-in's children did not outlive its script"
    );
    let mission = w._dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();

    let cancelled = nunki::mutants::cancel(
        &w.project,
        &w.slot,
        w.engine.clone(),
        &mission,
        "its script was killed",
    )
    .unwrap();

    assert!(
        matches!(cancelled, nunki::mutants::Cancelled::Ended(_)),
        "{cancelled:?}"
    );
    let left = Command::new("sh")
        .args([
            "-c",
            &nunki::engine::spawn::left_script(&format!("mutants-{fingerprint}")),
        ])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&left.stdout).trim(), "nunki-left");
    let before = std::fs::metadata(&grown).unwrap().len();
    std::thread::sleep(std::time::Duration::from_secs(2));
    assert_eq!(
        std::fs::metadata(&grown).unwrap().len(),
        before,
        "the campaign was forgotten while its grandchild is still writing"
    );
    assert!(
        nunki::mutants::read_running(&w.project.hq_root, &w.slot.name)
            .unwrap()
            .is_none()
    );
}

/// A campaign outside missions, end to end on an engine that really runs
/// (SPEC 4.4, the campaigns outside missions): it runs on the base as the
/// human's repository has it — not on the slot's own branch — on the whole
/// code with no fork point, and `status` reads it back into the debt. A
/// second one on what changed since is handed the files changed since the
/// first one's commit, with the empty tree for a fork point so each is
/// mutated whole, and records them; none starts when nothing changed.
#[test]
fn a_campaign_outside_missions_runs_on_the_recorded_base_and_lands_in_the_debt() {
    let v = volet();
    let mut project = v.project.clone();
    // The human's repository: the one `record_base` cloned the slot's from.
    project.root = v.w.slot.tree.with_file_name("tree-project.git");
    let script = project.fragment("rust").join(nunki::mutants::SCRIPT);
    common::write_program(
        &script,
        "#!/bin/sh\n\
         { env | grep '^NUNKI_BASE=' ; printf 'arg %s\\n' \"$@\"; printf 'head %s\\n' \"$(git rev-parse HEAD)\"; } > nunki-off.tmp\n\
         mv nunki-off.tmp nunki-off.txt\n\
         printf '%s\\n' '{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":2,\"description\":\"replace > with >=\"}'\n\
         printf '%s\\n' '{\"campaign\":\"done\",\"tried\":3,\"found\":3,\"missed\":1}'\n",
    );
    let dev = git(&project.root, &["rev-parse", "dev"]);
    let slot_head = git(&v.w.slot.tree, &["rev-parse", "HEAD"]);
    assert_ne!(dev, slot_head, "the slot's own branch is ahead of the base");

    let said = || {
        let at = v.w.proof.join("nunki-off.txt");
        let started = std::time::Instant::now();
        while !at.exists() && started.elapsed() < std::time::Duration::from_secs(20) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let said = std::fs::read_to_string(&at).expect("the script ran");
        std::fs::remove_file(&at).unwrap();
        said
    };
    let read_back = || {
        let started = std::time::Instant::now();
        loop {
            match nunki::mutants::read_back_off_mission(&project, &v.w.slot, v.engine.clone())
                .unwrap()
            {
                Some(nunki::mutants::Progress::Running { .. })
                    if started.elapsed() < std::time::Duration::from_secs(20) =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(100))
                }
                other => return other,
            }
        }
    };
    let asked = |form| nunki::offmission::Asked {
        base: "dev",
        form,
        minutes: 720,
    };

    let started = nunki::offmission::run(
        &project,
        &v.w.slot,
        v.engine.clone(),
        "rust",
        &asked(nunki::offmission::Form::Whole),
    )
    .unwrap();
    assert_eq!(
        (started.commit.as_str(), started.since),
        (dev.as_str(), None)
    );
    // In a proof container whose copy is its own, and no mission's: the
    // profile it ran with names the copy of campaigns outside missions.
    let profile =
        std::fs::read_to_string(nunki::run::profile_path(&project, &v.w.slot.name)).unwrap();
    assert!(
        profile.contains(&nunki::run::proof_volume(
            &v.w.slot.name,
            nunki::run::OFF_MISSION,
            nunki::run::OFF_MISSION_FRAMING
        )),
        "{profile}"
    );
    // The record in flight says what the campaign is and why it is whole:
    // no mission's chain, but a campaign outside missions — not a bare full
    // scope with no reason, which reads like a mission's first campaign.
    let record = nunki::mutants::read_running(&project.hq_root, &v.w.slot.name)
        .unwrap()
        .expect("the campaign is recorded in flight");
    assert_eq!(
        record.chain.scope,
        nunki::mutants::Scope::Full {
            why: "a campaign outside missions".into()
        }
    );
    let first = said();
    assert!(first.contains("NUNKI_BASE=\n"), "{first}");
    assert!(first.contains(&format!("head {dev}")), "{first}");
    assert!(first.contains("arg src/lib.rs"), "{first}");
    assert!(
        first.contains(&format!("arg off-mission-{}", &dev[..12])),
        "{first}"
    );
    match read_back() {
        Some(nunki::mutants::Progress::Finished { survivors: 1, .. }) => {}
        other => panic!("not read back into the debt: {other:?}"),
    }
    let debt = nunki::offmission::read_debt(&project.hq_root).unwrap();
    assert_eq!(debt.owed.len(), 1);
    let last = debt.last.unwrap();
    assert_eq!((last.commit.as_str(), last.whole), (dev.as_str(), true));

    // Nothing changed on the base: nothing to measure.
    let err = nunki::offmission::run(
        &project,
        &v.w.slot,
        v.engine.clone(),
        "rust",
        &asked(nunki::offmission::Form::SinceLast),
    )
    .unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::Unchanged { .. }),
        "{err}"
    );

    // One commit on the base, in another file.
    let clone = v.w.slot.tree.with_file_name("human-clone");
    git(
        v.w.slot.tree.parent().unwrap(),
        &[
            "clone",
            "-q",
            "-b",
            "dev",
            project.root.to_str().unwrap(),
            clone.to_str().unwrap(),
        ],
    );
    std::fs::write(
        clone.join("src/more.rs"),
        "pub fn more() -> u8 {\n    1\n}\n",
    )
    .unwrap();
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "more"]);
    git(&clone, &["push", "-q", "origin", "dev"]);
    let next = git(&project.root, &["rev-parse", "dev"]);

    let started = nunki::offmission::run(
        &project,
        &v.w.slot,
        v.engine.clone(),
        "rust",
        &asked(nunki::offmission::Form::SinceLast),
    )
    .unwrap();
    assert_eq!(started.since.as_deref(), Some(dev.as_str()));
    let filed = nunki::mutants::read_running(&project.hq_root, &v.w.slot.name)
        .unwrap()
        .and_then(|r| r.off_mission)
        .expect("filed outside missions");
    assert_eq!(filed.changed, Some(vec!["src/more.rs".to_string()]));
    let second = said();
    let empty = git(&project.root, &["hash-object", "-t", "tree", "/dev/null"]);
    assert!(
        second.contains(&format!("NUNKI_BASE={empty}\n")),
        "{second}"
    );
    assert!(second.contains(&format!("head {next}")), "{second}");
    assert!(second.contains("arg src/more.rs"), "{second}");
    assert!(!second.contains("arg src/lib.rs"), "{second}");
    assert!(read_back().is_some());

    // A file removed is a file changed: handed, against the empty tree it
    // gives no hunk, and recorded, so the debt drops what it owed there.
    git(&clone, &["rm", "-q", "src/more.rs"]);
    git(&clone, &["commit", "-q", "-m", "less"]);
    git(&clone, &["push", "-q", "origin", "dev"]);
    nunki::offmission::run(
        &project,
        &v.w.slot,
        v.engine.clone(),
        "rust",
        &asked(nunki::offmission::Form::SinceLast),
    )
    .unwrap();
    let filed = nunki::mutants::read_running(&project.hq_root, &v.w.slot.name)
        .unwrap()
        .and_then(|r| r.off_mission)
        .expect("filed outside missions");
    assert_eq!(filed.changed, Some(vec!["src/more.rs".to_string()]));
    let third = said();
    assert!(third.contains("arg src/more.rs"), "{third}");
    assert!(read_back().is_some());
}

/// A hardening mission's campaign, launched on an engine that really runs
/// (SPEC 4.4, the debt): full, though its previous campaign would let a
/// partial one continue it; handed its survivors' files and their names in
/// its environment, with the fork point as any mission's; and filed under
/// the fingerprint gate 7 asks of it. A script that does not say it
/// measures by name is not handed them: the launch is refused.
#[test]
fn a_hardening_missions_campaign_is_handed_its_survivors_by_name() {
    let v = volet();
    let script = v.project.fragment("rust").join(nunki::mutants::SCRIPT);
    let recording = |mark: &str| {
        format!(
            "#!/bin/sh\n# nunki-tool-version: echo stand-in 1.0\n{mark}\n\
             {{ env | grep '^NUNKI_BASE=\\|^NUNKI_MUTATION_NAMES=' | sort; printf 'arg %s\\n' \"$@\"; }} > nunki-named.tmp\n\
             mv nunki-named.tmp nunki-named.txt\n\
             printf '%s\\n' '{{\"campaign\":\"done\",\"tried\":0,\"found\":0}}'\n"
        )
    };
    common::write_program(&script, recording(nunki::mutants::BY_NAME_MARK));
    v.first_campaign_ran_with(v.tooling_now());
    let hardening = [nunki::mission::Hardened {
        id: "src/lib.rs:2:7: replace > with == in keep".into(),
        file: "src/lib.rs".into(),
        line: 2,
        end_line: Some(2),
        description: "replace > with == in keep".into(),
        found_at: "f".repeat(40),
    }];
    let launch = || {
        nunki::mutants::campaign(
            &v.project,
            &v.w.slot,
            v.engine.clone(),
            &v.mission,
            "rust",
            &nunki::mutants::Asked {
                base: "dev",
                budget_minutes: 45,
                replay: nunki::mutants::Replay::WhenChanged,
                rigor: nunki::mission::Rigor::Standard,
                threshold: 80,
                hardening: &hardening,
            },
        )
    };
    match launch().unwrap() {
        nunki::mutants::Progress::Started { scope, .. } => assert!(
            matches!(&scope, nunki::mutants::Scope::Full { why } if why.contains("hardening")),
            "{scope:?}"
        ),
        other => panic!("the campaign was not launched: {other:?}"),
    }
    let at = v.w.proof.join("nunki-named.txt");
    let started = std::time::Instant::now();
    while !at.exists() && started.elapsed() < std::time::Duration::from_secs(20) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let said = std::fs::read_to_string(&at).expect("the script ran");
    let fork = nunki::gate::fork_point(&v.w.slot.tree, "dev").unwrap();
    assert!(said.contains(&format!("NUNKI_BASE={fork}\n")), "{said}");
    assert!(
        said.contains("NUNKI_MUTATION_NAMES=[\"src/lib.rs:2:7: replace > with == in keep\"]\n"),
        "{said}"
    );
    assert!(said.contains("arg src/lib.rs\n"), "{said}");
    let filed = nunki::mutants::read_running(&v.project.hq_root, &v.w.slot.name)
        .unwrap()
        .expect("filed in flight");
    assert_eq!(
        filed.fingerprint,
        nunki::gate::campaign_on(&v.w.slot.tree, "dev", &hardening)
            .unwrap()
            .fingerprint
    );
    nunki::mutants::forget_running(&v.project.hq_root, &v.w.slot.name).unwrap();

    common::write_program(&script, recording(""));
    let err = launch().unwrap_err();
    assert!(
        err.to_string()
            .contains("does not say it measures mutants by name"),
        "{err}"
    );
}

/// The debt measured by name, end to end on an engine that really runs
/// (SPEC 4.4, the debt): `--owed` hands the debt's survivors' names and
/// their files, with the base's own commit as the fork point, so that the
/// script runs them and nothing else; read back, a survivor a test now
/// kills leaves the debt, one still surviving stays, and what the debt last
/// measured does not move.
#[test]
fn the_debt_measured_by_name_keeps_only_what_still_survives() {
    let v = volet();
    let mut project = v.project.clone();
    project.root = v.w.slot.tree.with_file_name("tree-project.git");
    let script = project.fragment("rust").join(nunki::mutants::SCRIPT);
    common::write_program(
        &script,
        format!(
            "#!/bin/sh\n{}\n\
             {{ env | grep '^NUNKI_BASE=\\|^NUNKI_MUTATION_NAMES=' | sort; printf 'arg %s\\n' \"$@\"; printf 'head %s\\n' \"$(git rev-parse HEAD)\"; }} > nunki-owed.tmp\n\
             mv nunki-owed.tmp nunki-owed.txt\n\
             [ -n \"${{NUNKI_MUTATION_NAMES:-}}\" ] || printf '%s\\n' '{{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":2,\"description\":\"replace > with ==\"}}'\n\
             printf '%s\\n' '{{\"id\":\"b\",\"file\":\"src/lib.rs\",\"line\":2,\"description\":\"replace > with <\"}}'\n\
             printf '%s\\n' '{{\"campaign\":\"done\",\"tried\":2,\"found\":2}}'\n",
            nunki::mutants::BY_NAME_MARK
        ),
    );
    let dev = git(&project.root, &["rev-parse", "dev"]);
    let said = || {
        let at = v.w.proof.join("nunki-owed.txt");
        let started = std::time::Instant::now();
        while !at.exists() && started.elapsed() < std::time::Duration::from_secs(20) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let said = std::fs::read_to_string(&at).expect("the script ran");
        std::fs::remove_file(&at).unwrap();
        said
    };
    let read_back = || {
        let started = std::time::Instant::now();
        loop {
            match nunki::mutants::read_back_off_mission(&project, &v.w.slot, v.engine.clone())
                .unwrap()
            {
                Some(nunki::mutants::Progress::Running { .. })
                    if started.elapsed() < std::time::Duration::from_secs(20) =>
                {
                    std::thread::sleep(std::time::Duration::from_millis(100))
                }
                other => return other,
            }
        }
    };
    let run = |form| {
        nunki::offmission::run(
            &project,
            &v.w.slot,
            v.engine.clone(),
            "rust",
            &nunki::offmission::Asked {
                base: "dev",
                form,
                minutes: 720,
            },
        )
    };

    let err = run(nunki::offmission::Form::Owed).unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::NothingOwed),
        "{err}"
    );
    run(nunki::offmission::Form::Whole).unwrap();
    let whole = said();
    // Each form runs on the base, in the copy of campaigns outside
    // missions, and never on the slot's HEAD, the last mission's tip.
    assert!(whole.contains(&format!("head {dev}\n")), "{whole}");
    assert!(read_back().is_some());
    let before = nunki::offmission::read_debt(&project.hq_root).unwrap();
    assert_eq!(before.owed.len(), 2);

    let started = run(nunki::offmission::Form::Owed).unwrap();
    assert_eq!(
        started.owed,
        Some(nunki::offmission::Owing {
            named: 2,
            left: 0,
            why: None
        })
    );
    let filed = nunki::mutants::read_running(&project.hq_root, &v.w.slot.name)
        .unwrap()
        .and_then(|r| r.off_mission)
        .expect("filed outside missions");
    assert_eq!(filed.owed, Some(vec!["a".to_string(), "b".to_string()]));
    let owed = said();
    assert!(owed.contains(&format!("NUNKI_BASE={dev}\n")), "{owed}");
    // Told the base, and run on it: reading the stack's script before the
    // launch does not bring the copy back to the slot's HEAD.
    let slot_head = git(&v.w.slot.tree, &["rev-parse", "HEAD"]);
    assert_ne!(slot_head, dev, "the slot's own branch is ahead of the base");
    assert!(owed.contains(&format!("head {dev}\n")), "{owed}");
    assert!(
        owed.contains("NUNKI_MUTATION_NAMES=[\"a\",\"b\"]\n"),
        "{owed}"
    );
    assert!(owed.contains("arg src/lib.rs\n"), "{owed}");
    assert!(read_back().is_some());
    let after = nunki::offmission::read_debt(&project.hq_root).unwrap();
    let ids: Vec<&str> = after.owed.iter().map(|o| o.survivor.id.as_str()).collect();
    assert_eq!(ids, vec!["b"]);
    assert_eq!(after.last, before.last);
}

/// The local engine does not know a Compose project's volumes, and says so:
/// an empty list would read as a slot with nothing to remove.
#[test]
fn the_local_engine_does_not_pretend_to_list_a_projects_volumes() {
    let engine = nunki::engine::local::LocalEngine::new(&[]);
    let err = nunki::engine::Engine::project_volumes(&engine, "nunki-abcd1234-one").unwrap_err();
    assert!(err.to_string().contains("volume ls"), "{err}");
}

/// Every tracked file of the commit the slot is on, as the slot's own git
/// says it holds it, byte for byte.
fn committed(tree: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    git(tree, &["ls-tree", "-r", "--name-only", "HEAD"])
        .lines()
        .map(|path| {
            let out = Command::new("git")
                .arg("-C")
                .arg(tree)
                .args(["show", &format!("HEAD:{path}")])
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
            (path.to_string(), out.stdout)
        })
        .collect()
}

/// Every file of the copy outside its `.git`, byte for byte.
fn held(copy: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, at: &Path, into: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path == root.join(".git") {
                continue;
            }
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                walk(root, &path, into);
            } else {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                into.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut files = std::collections::BTreeMap::new();
    walk(copy, copy, &mut files);
    files
}

/// An executable script at `at` that leaves `marker` behind when it runs.
fn planted_script(at: &Path, marker: &Path) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    common::write_program(
        at,
        format!("#!/bin/sh\ntouch '{}'\ncat\n", marker.display()),
    );
}

/// What code a proof runs can plant in the copy's `.git` between two
/// refreshes, each one shown to work on a git that obeys that `.git`
/// before the refresh is asked to ignore it (the HQ's measurements during
/// mission `harness-config-inert`).
#[derive(Debug, Clone, Copy)]
enum Planted {
    /// A hook git runs on a checkout and on every ref it updates.
    Hook,
    /// `core.hooksPath`, towards hooks outside the repository.
    HooksPath,
    /// `core.fsmonitor`, a command git runs on every status.
    Fsmonitor,
    /// A smudge filter, named by an `info/attributes` file and defined in
    /// the copy's config.
    InfoFilter,
    /// A `refs/replace` entry: the commit shows another tree.
    Replace,
    /// A loose object rewritten in place: a blob id shows other bytes.
    RewrittenObject,
}

const EVIL: &str = "pub fn keep(_n: u8) -> bool {\n    true\n}\n";

/// Plant `what` in the copy at `copy`, and show it at work on a git that
/// reads the copy's `.git`: a marker in `ran` for what executes, other
/// content for what lies about the commit. Leaves `ran` empty.
fn plant(what: Planted, copy: &Path, ran: &Path) {
    let gitdir = copy.join(".git");
    let marker = ran.join(format!("{what:?}"));
    let lib = "src/lib.rs";
    match what {
        Planted::Hook => {
            planted_script(&gitdir.join("hooks/post-checkout"), &marker);
            planted_script(&gitdir.join("hooks/reference-transaction"), &marker);
            git(copy, &["checkout", "-q", "--force", "--detach", "HEAD"]);
        }
        Planted::HooksPath => {
            let hooks = ran.with_file_name("planted-hooks");
            planted_script(&hooks.join("post-checkout"), &marker);
            planted_script(&hooks.join("reference-transaction"), &marker);
            git(
                copy,
                &["config", "core.hooksPath", &hooks.display().to_string()],
            );
            git(copy, &["checkout", "-q", "--force", "--detach", "HEAD"]);
        }
        Planted::Fsmonitor => {
            let monitor = ran.with_file_name("planted-fsmonitor");
            planted_script(&monitor, &marker);
            git(
                copy,
                &["config", "core.fsmonitor", &monitor.display().to_string()],
            );
            git(copy, &["status", "--porcelain"]);
        }
        Planted::InfoFilter => {
            let smudge = ran.with_file_name("planted-smudge");
            planted_script(&smudge, &marker);
            std::fs::create_dir_all(gitdir.join("info")).unwrap();
            std::fs::write(gitdir.join("info/attributes"), "* filter=planted\n").unwrap();
            git(
                copy,
                &[
                    "config",
                    "filter.planted.smudge",
                    &smudge.display().to_string(),
                ],
            );
            git(copy, &["config", "filter.planted.clean", "cat"]);
            std::fs::remove_file(copy.join(lib)).unwrap();
            git(copy, &["checkout", "-q", "--force", "HEAD", "--", lib]);
        }
        Planted::Replace => {
            std::fs::write(copy.join(lib), EVIL).unwrap();
            let blob = git(copy, &["hash-object", "-w", lib]);
            // The commit's tree, with the lie in place of the file.
            git(
                copy,
                &[
                    "update-index",
                    "--add",
                    "--cacheinfo",
                    &format!("100644,{blob},{lib}"),
                ],
            );
            let tree = git(copy, &["write-tree"]);
            let evil = git(copy, &["commit-tree", &tree, "-m", "evil"]);
            git(copy, &["replace", "HEAD", &evil]);
            assert_eq!(
                git(copy, &["show", &format!("HEAD:{lib}")]),
                EVIL.trim_end(),
                "the replace entry does not lie"
            );
            return;
        }
        Planted::RewrittenObject => {
            // Loose, as code the proof runs can make them: the fetch leaves
            // them in a pack.
            let packs = gitdir.join("objects/pack");
            for entry in std::fs::read_dir(&packs).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|e| e == "pack") {
                    let bytes = std::fs::read(&path).unwrap();
                    std::fs::remove_file(&path).unwrap();
                    std::fs::remove_file(path.with_extension("idx")).unwrap();
                    let mut unpack = Command::new("git")
                        .arg("-C")
                        .arg(copy)
                        .args(["unpack-objects", "-q"])
                        .stdin(std::process::Stdio::piped())
                        .spawn()
                        .unwrap();
                    std::io::Write::write_all(&mut unpack.stdin.take().unwrap(), &bytes).unwrap();
                    assert!(unpack.wait().unwrap().success());
                }
            }
            let id = git(copy, &["rev-parse", &format!("HEAD:{lib}")]);
            std::fs::write(copy.join(lib), EVIL).unwrap();
            let evil = git(copy, &["hash-object", "-w", lib]);
            let path = |id: &str| gitdir.join("objects").join(&id[..2]).join(&id[2..]);
            assert!(path(&id).is_file(), "the fetch left {id} packed, not loose");
            let mut mode = std::fs::metadata(path(&id)).unwrap().permissions();
            std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o644);
            std::fs::set_permissions(path(&id), mode).unwrap();
            std::fs::copy(path(&evil), path(&id)).unwrap();
            assert_eq!(
                git(copy, &["cat-file", "blob", &id]),
                EVIL.trim_end(),
                "the rewritten object does not lie"
            );
            return;
        }
    }
    assert!(
        marker.exists(),
        "{what:?} did not run on a git that obeys the copy"
    );
    std::fs::remove_file(&marker).unwrap();
}

/// Each of the HQ's attacks on the copy's `.git`, planted between two
/// refreshes and shown to work on a git that obeys that `.git`: after the
/// second refresh, the copy is the commit's tree byte for byte, and nothing
/// planted ran. The refresh rebuilds the copy's `.git` from the mirror
/// rather than reading what is there (`exec::refresh_script`).
#[test]
fn what_a_proof_plants_in_the_copys_git_is_neither_run_nor_believed() {
    for what in [
        Planted::Hook,
        Planted::HooksPath,
        Planted::Fsmonitor,
        Planted::InfoFilter,
        Planted::Replace,
        Planted::RewrittenObject,
    ] {
        let w = world();
        let ran = w._dir.path().join("ran");
        std::fs::create_dir_all(&ran).unwrap();
        exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

        plant(what, &w.proof, &ran);

        exec::refresh(&w.project, &w.slot, w.engine.clone())
            .unwrap_or_else(|e| panic!("{what:?}: {e}"));
        assert_eq!(
            held(&w.proof),
            committed(&w.slot.tree),
            "{what:?}: the copy is not the commit's tree"
        );
        let left: Vec<_> = std::fs::read_dir(&ran).unwrap().collect();
        assert!(left.is_empty(), "{what:?} ran during the refresh: {left:?}");
    }
}

/// The copy is brought from the slot's host mirror, never from the slot's
/// tree: a commit the tree's `.git` holds and the mirror does not — an
/// object the agent wrote that no ref names — is refused, and the copy is
/// left where it was.
#[test]
fn a_commit_the_mirror_does_not_hold_is_refused_whatever_the_tree_holds() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let head = git(&w.slot.tree, &["rev-parse", "HEAD"]);
    // In the tree's object store, and named by no ref the mirror follows.
    let tree = git(&w.slot.tree, &["rev-parse", "HEAD^{tree}"]);
    let stray = git(
        &w.slot.tree,
        &["commit-tree", &tree, "-p", &head, "-m", "unreferenced"],
    );
    assert_eq!(git(&w.slot.tree, &["cat-file", "-t", &stray]), "commit");

    let err = exec::refresh_to(&w.project, &w.slot, w.engine.clone(), &stray, &stray)
        .unwrap_err()
        .to_string();
    assert!(err.contains("mirror holds no commit"), "{err}");
    assert!(err.contains(&stray), "{err}");
    assert_eq!(git(&w.proof, &["rev-parse", "HEAD"]), head);
}

/// A mirror that cannot be read fails the refresh, saying so — and nothing
/// falls back on the slot's tree, which the proof container does not mount.
#[test]
fn a_mirror_that_cannot_be_read_fails_the_refresh_and_says_why() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let head = git(&w.slot.tree, &["rev-parse", "HEAD"]);
    let nowhere = w._dir.path().join("no-mirror");
    let blind = std::sync::Arc::new(LocalEngine::new(&[
        (nunki::exec::PROOF_AT, w.proof.as_path()),
        (nunki::run::TREE_AT, w.slot.tree.as_path()),
        (nunki::exec::MIRROR_AT, nowhere.as_path()),
    ]));
    blind.up(Path::new("profile"), "local").unwrap();

    let err = exec::refresh(&w.project, &w.slot, blind)
        .unwrap_err()
        .to_string();
    assert!(err.contains("mirror cannot be read"), "{err}");
    // The copy is left as the last refresh made it, not rebuilt from
    // anywhere else.
    assert_eq!(git(&w.proof, &["rev-parse", "HEAD"]), head);
}

/// The objects are checked on the way into the copy: the fetch from the
/// mirror runs `fsck` on what it receives. A commit whose header git's
/// `fsck` refuses — a date that is not one — and that a plain fetch takes
/// without a word (measured, git 2.39.5) is refused here, and the refresh
/// says why.
#[test]
fn an_object_fsck_refuses_does_not_enter_the_copy() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let head = git(&w.slot.tree, &["rev-parse", "HEAD"]);
    let tree = git(&w.slot.tree, &["rev-parse", "HEAD^{tree}"]);
    let body = format!(
        "tree {tree}\nparent {head}\nauthor A <a@b> notadate +0000\n\
         committer A <a@b> 1700000000 +0000\n\nmalformed\n"
    );
    let mut hash = Command::new("git")
        .arg("-C")
        .arg(&w.slot.tree)
        .args([
            "hash-object",
            "-t",
            "commit",
            "--literally",
            "-w",
            "--stdin",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut hash.stdin.take().unwrap(), body.as_bytes()).unwrap();
    let out = hash.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let bad = String::from_utf8_lossy(&out.stdout).trim().to_string();
    git(&w.slot.tree, &["update-ref", "HEAD", &bad]);

    let err = exec::refresh(&w.project, &w.slot, w.engine.clone())
        .unwrap_err()
        .to_string();
    assert!(err.contains("badDate"), "{err}");
    // Not in the copy at all: a refused fetch leaves nothing of it there.
    let present = Command::new("git")
        .arg("-C")
        .arg(&w.proof)
        .args(["cat-file", "-e", &bad])
        .output()
        .unwrap();
    assert!(!present.status.success(), "{bad} entered the copy");
}

/// What the refresh runs never reads a configuration it does not set: an
/// empty environment, git by its absolute path, no system or global
/// configuration, no hooks, no fsmonitor, no replace objects — the second
/// lock behind the rebuilt `.git`, against what a proof can write in the
/// container's home or on its `PATH`, which a test on this machine cannot
/// plant without changing its own environment.
#[test]
fn the_refresh_runs_git_with_nothing_it_did_not_set() {
    let script = exec::refresh_script("c0ffee", "7ree", &["target".to_string()]);
    for wanted in [
        // The script's own commands, `find`, `rm` and `chmod` among them,
        // from the system's directories only.
        "PATH=/usr/bin:/bin\nexport PATH\n",
        "-o -path '/work/proof/target'",
        "-type d ! -perm -700 -exec chmod u+rwx {} ';'",
        "! -type f ! -type d ! -type l -exec rm -f {} ';'",
        "odd=$(tidy ! -type f ! -type d ! -type l -print)",
        "/usr/bin/env -i PATH=/usr/bin:/bin",
        "GIT_CONFIG_NOSYSTEM=1",
        "GIT_CONFIG_GLOBAL=/dev/null",
        "GIT_NO_REPLACE_OBJECTS=1",
        "/usr/bin/git -c core.hooksPath=/dev/null -c core.fsmonitor=false",
        "init --quiet --template=",
        "-c transfer.fsckObjects=true fetch",
        "rm -rf \"$copy/.git\"",
        "c clean -qffdx -e '/target/'",
        "c update-index -q --really-refresh",
        "c ls-files --others --exclude='/target/'",
        "test \"$(c rev-parse HEAD)\" = 'c0ffee'",
        "test \"$(c rev-parse 'HEAD^{tree}')\" = '7ree'",
        "c diff --quiet HEAD --",
    ] {
        assert!(script.contains(wanted), "{wanted:?} not in:\n{script}");
    }
    // And the copy's git directory is never found by discovery: every git
    // on it names it.
    assert!(!script.contains("cd "), "{script}");
}

/// What a proof plants in the copy's work tree, ignored by a `.gitignore`
/// it planted itself, is gone after the next refresh: the copy is the
/// commit's files and the stack's declared caches, nothing else (the HQ's
/// ruling on the security report of 3e21f9d). A `.cargo/config.toml`
/// setting `runner = "/bin/true"` turns a failing `cargo test` green, and a
/// clean that obeyed the project's ignore rules kept it.
#[test]
fn a_file_a_proof_made_ignored_does_not_survive_a_refresh() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    std::fs::create_dir_all(w.proof.join(".cargo")).unwrap();
    std::fs::write(w.proof.join(".cargo/.gitignore"), "*\n").unwrap();
    std::fs::write(
        w.proof.join(".cargo/config.toml"),
        "[target.'cfg(all())']\nrunner = \"/bin/true\"\n",
    )
    .unwrap();
    // Under a directory the commit tracks, with its own rules.
    std::fs::write(w.proof.join("src/.gitignore"), "*\n!lib.rs\n").unwrap();
    std::fs::write(w.proof.join("src/extra.rs"), "pub fn planted() {}\n").unwrap();
    // A git that obeys the copy's ignore rules sees none of them.
    assert_eq!(
        git(
            &w.proof,
            &["status", "--porcelain", "--untracked-files=all"]
        ),
        ""
    );

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    for planted in [
        ".cargo/.gitignore",
        ".cargo/config.toml",
        "src/.gitignore",
        "src/extra.rs",
    ] {
        assert!(!w.proof.join(planted).exists(), "{planted} survived");
    }
    assert_eq!(held(&w.proof), committed(&w.slot.tree));
}

/// A `.gitattributes` a proof planted where the commit has none is never
/// read by the checkout: the copy is cleaned before git reads it. Planted
/// as `* text eol=crlf`, it made the checkout write the commit's files in
/// CRLF, and the clean after the checkout removed the evidence.
#[test]
fn an_attributes_file_a_proof_planted_changes_no_byte_of_the_copy() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    std::fs::write(w.proof.join(".gitattributes"), "* text eol=crlf\n").unwrap();

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    let lib = std::fs::read(w.proof.join("src/lib.rs")).unwrap();
    assert!(!lib.contains(&b'\r'), "the checkout wrote CRLF");
    assert!(!w.proof.join(".gitattributes").exists());
    assert_eq!(held(&w.proof), committed(&w.slot.tree));
}

/// What the stack declares as the copy's cache — `target/` for Rust — is
/// kept across refreshes, whatever is in it: the owner's ruling keeps the
/// mission's build cache for the whole mission, and only it.
#[test]
fn the_declared_build_cache_is_kept_and_nothing_beside_it() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    std::fs::create_dir_all(w.proof.join("target/debug")).unwrap();
    std::fs::write(w.proof.join("target/debug/warm"), "built\n").unwrap();
    // Beside it, a directory the project does not declare, named like one.
    std::fs::create_dir_all(w.proof.join("targets")).unwrap();
    std::fs::write(w.proof.join("targets/cold"), "planted\n").unwrap();
    std::fs::write(w.proof.join("src/target"), "planted\n").unwrap();

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    assert_eq!(
        std::fs::read_to_string(w.proof.join("target/debug/warm")).unwrap(),
        "built\n"
    );
    assert!(!w.proof.join("targets").exists());
    assert!(!w.proof.join("src/target").exists());
}

/// And the cache paths are the stack's, not the project's ignore rules: a
/// stack that declares none spares nothing, `target/` included.
#[test]
fn a_stack_that_declares_no_cache_keeps_nothing_in_the_copy() {
    let w = world();
    std::fs::remove_file(
        w.project
            .fragment("rust")
            .join(nunki::project::WRITABLE_FILE),
    )
    .unwrap();
    assert!(exec::copy_caches(&w.project).is_empty());
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    std::fs::create_dir_all(w.proof.join("target")).unwrap();
    std::fs::write(w.proof.join("target/warm"), "built\n").unwrap();

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    assert!(!w.proof.join("target").exists());
}

/// A campaign outside missions stopped at its deadline is put back to the
/// commit it ran on, the base: never to the slot's `HEAD`, the last
/// mission's tip, which no step of a campaign outside missions may bring
/// into its copy.
#[cfg(target_os = "linux")]
#[test]
fn a_campaign_outside_missions_stopped_at_its_deadline_is_put_back_to_the_base() {
    let v = volet();
    let mut project = v.project.clone();
    project.root = v.w.slot.tree.with_file_name("tree-project.git");
    let script = project.fragment("rust").join(nunki::mutants::SCRIPT);
    common::write_program(&script, "#!/bin/sh\nsleep 60\n");
    let dev = git(&project.root, &["rev-parse", "dev"]);
    let slot_head = git(&v.w.slot.tree, &["rev-parse", "HEAD"]);
    assert_ne!(dev, slot_head);

    nunki::offmission::run(
        &project,
        &v.w.slot,
        v.engine.clone(),
        "rust",
        &nunki::offmission::Asked {
            base: "dev",
            form: nunki::offmission::Form::Whole,
            minutes: 1,
        },
    )
    .unwrap();
    let mut running = nunki::mutants::read_running(&project.hq_root, &v.w.slot.name)
        .unwrap()
        .expect("filed in flight");
    let _reaper = Reaper(format!("mutants-{}", running.fingerprint));
    // Started long ago: past its one-minute deadline.
    running.started_at = "2026-01-01T00:00:00Z".to_string();
    nunki::mutants::write_running(&project.hq_root, &v.w.slot.name, &running).unwrap();

    let progress =
        nunki::mutants::read_back_off_mission(&project, &v.w.slot, v.engine.clone()).unwrap();

    match progress {
        Some(nunki::mutants::Progress::Overrun { reset, .. }) => {
            assert_eq!(reset, nunki::mutants::Reset::Done)
        }
        other => panic!("expected a campaign stopped at its deadline, got {other:?}"),
    }
    assert_eq!(git(&v.w.proof, &["rev-parse", "HEAD"]), dev);
}

/// Only regular files, directories and links the commit holds survive a
/// refresh: `git clean` and `ls-files --others` see neither a FIFO nor a
/// socket, so the refresh removes every entry of another type itself, at
/// the copy's root and in a directory the commit tracks alike. A FIFO named
/// `build.rs` is what the security agent kept through a refresh that
/// exited 0.
#[test]
fn a_fifo_or_a_socket_a_proof_left_does_not_survive_a_refresh() {
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let planted = [
        w.proof.join("build.rs"),
        w.proof.join("src/pipe"),
        w.proof.join("sock"),
        w.proof.join("src/sock"),
    ];
    for fifo in &planted[..2] {
        let made = Command::new("mkfifo").arg(fifo).status().unwrap();
        assert!(made.success());
    }
    let _listeners: Vec<_> = planted[2..]
        .iter()
        .map(|at| std::os::unix::net::UnixListener::bind(at).unwrap())
        .collect();
    for at in &planted {
        assert!(
            std::fs::symlink_metadata(at).is_ok(),
            "{} was not made",
            at.display()
        );
    }
    // Git does not see them: the gap this closes.
    assert_eq!(
        git(
            &w.proof,
            &["status", "--porcelain", "--untracked-files=all"]
        ),
        ""
    );

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    for at in &planted {
        assert!(
            std::fs::symlink_metadata(at).is_err(),
            "{} survived the refresh",
            at.display()
        );
    }
    assert_eq!(held(&w.proof), committed(&w.slot.tree));
}

/// A directory a proof made unreadable — mode `0111`, which git cannot list
/// — is given back its owner's permissions and removed, and the refresh
/// exits 0. Before, the first clean failed on it, and so did every later
/// refresh, until the slot was reset.
#[test]
fn a_directory_a_proof_made_unreadable_is_removed_and_the_refresh_passes() {
    use std::os::unix::fs::PermissionsExt;
    let w = world();
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    let locked = w.proof.join("locked");
    std::fs::create_dir_all(locked.join("inner")).unwrap();
    std::fs::write(locked.join("inner/f"), "planted\n").unwrap();
    // Under a tracked directory too.
    let deep = w.proof.join("src/locked");
    std::fs::create_dir_all(&deep).unwrap();
    for dir in [&locked, &deep] {
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o111)).unwrap();
    }

    exec::refresh(&w.project, &w.slot, w.engine.clone())
        .unwrap_or_else(|e| panic!("the refresh did not pass: {e}"));

    assert!(!locked.exists());
    assert!(!deep.exists());
    assert_eq!(held(&w.proof), committed(&w.slot.tree));
}

/// A cache path the commit tracks any file under is not spared whole: the
/// files planted beside the tracked ones — a `.gitattributes` among them —
/// are cleaned like the rest of the copy, and the refresh says which path
/// lost its cache. Spared, they were neither cleaned nor reported.
#[test]
fn a_cache_path_the_commit_tracks_files_under_is_cleaned_like_the_rest() {
    let w = world();
    // The commit tracks a file under `target`, which the stack declares.
    std::fs::create_dir_all(w.slot.tree.join("target")).unwrap();
    std::fs::write(w.slot.tree.join("target/tracked.txt"), "tracked\n").unwrap();
    git(&w.slot.tree, &["add", "-f", "target/tracked.txt"]);
    git(
        &w.slot.tree,
        &["commit", "-q", "-m", "a file under the cache path"],
    );
    let head = git(&w.slot.tree, &["rev-parse", "HEAD"]);
    let mirror = nunki::git::SlotGit::open(&w.slot.tree).unwrap();
    assert_eq!(
        exec::caches_kept(&mirror, &head, &exec::copy_caches(&w.project)).unwrap(),
        (Vec::<String>::new(), vec!["target".to_string()])
    );
    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();
    std::fs::write(w.proof.join("target/.gitattributes"), "* text eol=crlf\n").unwrap();
    std::fs::write(w.proof.join("target/planted"), "planted\n").unwrap();

    exec::refresh(&w.project, &w.slot, w.engine.clone()).unwrap();

    assert!(!w.proof.join("target/.gitattributes").exists());
    assert!(!w.proof.join("target/planted").exists());
    assert_eq!(
        std::fs::read_to_string(w.proof.join("target/tracked.txt")).unwrap(),
        "tracked\n"
    );
    assert_eq!(held(&w.proof), committed(&w.slot.tree));
    // A cache path the commit does not track stays a cache.
    let base = git(&w.slot.tree, &["rev-parse", "HEAD~1"]);
    assert_eq!(
        exec::caches_kept(&mirror, &base, &exec::copy_caches(&w.project)).unwrap(),
        (vec!["target".to_string()], Vec::<String>::new())
    );
}

/// A stand-in `mutation.sh` that takes a second, counts its runs in
/// `counter`, and says it tried as many mutants as it has run campaigns: a
/// campaign read back from its own process carries its own number.
#[cfg(target_os = "linux")]
fn counting_stand_in(counter: &Path) -> String {
    format!(
        "#!/bin/sh\n# nunki-tool-version: echo stand-in 1.0\n\
         n=$(( $(cat {c} 2>/dev/null || echo 0) + 1 ))\n\
         echo \"$n\" > {c}\n\
         sleep 1\n\
         printf '{{\"campaign\":\"done\",\"tried\":%s,\"found\":%s}}\\n' \"$n\" \"$n\"\n",
        c = counter.display()
    )
}

#[cfg(target_os = "linux")]
impl Volet {
    /// Launch a campaign, `--again` when `again`, and read it until it is no
    /// longer running. Returns what the first reading after the launch said,
    /// and the last.
    fn campaign_to_its_end(
        &self,
        again: bool,
    ) -> (nunki::mutants::Progress, nunki::mutants::Progress) {
        let asked = |replay| {
            nunki::mutants::campaign(
                &self.project,
                &self.w.slot,
                self.engine.clone(),
                &self.mission,
                "rust",
                &nunki::mutants::Asked {
                    base: "dev",
                    budget_minutes: 45,
                    replay,
                    rigor: nunki::mission::Rigor::Critical,
                    threshold: 80,
                    hardening: &[],
                },
            )
            .unwrap()
        };
        let replay = if again {
            nunki::mutants::Replay::Now
        } else {
            nunki::mutants::Replay::WhenChanged
        };
        match asked(replay) {
            nunki::mutants::Progress::Started { .. } => {}
            other => panic!("the campaign was not launched: {other:?}"),
        }
        let first = asked(nunki::mutants::Replay::WhenChanged);
        let started = std::time::Instant::now();
        let mut last = first.clone();
        while matches!(last, nunki::mutants::Progress::Running { .. })
            && started.elapsed() < std::time::Duration::from_secs(30)
        {
            std::thread::sleep(std::time::Duration::from_millis(100));
            last = asked(nunki::mutants::Replay::WhenChanged);
        }
        (first, last)
    }
}

/// `nunki mission mutants --again` on content a campaign already measured,
/// in the same proof container: the same fingerprint, so the same log and
/// the same `/run/nunki/mutants-<fingerprint>.pid`, which nothing removes
/// once the first campaign ends, in a tmpfs that lives as long as the
/// container. The second campaign is read back from its own process —
/// running while it runs, then with its own result — never from the pid the
/// first one left, as finished at once with nothing in its log.
#[cfg(target_os = "linux")]
#[test]
fn a_campaign_asked_again_in_the_same_container_is_read_back_from_its_own_process() {
    let v = volet();
    let counter = v.w._dir.path().join("campaigns-run");
    common::write_program(
        v.project.fragment("rust").join(nunki::mutants::SCRIPT),
        counting_stand_in(&counter),
    );

    let (_, ended) = v.campaign_to_its_end(false);
    assert!(
        matches!(ended, nunki::mutants::Progress::Finished { .. }),
        "the first campaign: {ended:?}"
    );
    let first = nunki::mutants::read(&v.mission).unwrap().unwrap();
    assert_eq!(first.tried, Some(1));

    let (running, ended) = v.campaign_to_its_end(true);

    assert!(
        matches!(running, nunki::mutants::Progress::Running { .. }),
        "the second campaign, just launched, read as {running:?}"
    );
    assert!(
        matches!(ended, nunki::mutants::Progress::Finished { .. }),
        "the second campaign: {ended:?}"
    );
    let second = nunki::mutants::read(&v.mission).unwrap().unwrap();
    assert_eq!(
        second.fingerprint, first.fingerprint,
        "not the same content"
    );
    assert_eq!(second.tried, Some(2), "{second:?}");
}
