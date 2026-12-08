//! The mutation campaign and gate 7 (SPEC 4.4).
//!
//! The campaign is deliberately not run against `cargo-mutants` here: what
//! has to be right is the fingerprint, the three outcomes and the staleness
//! rule, and a stub campaign that prints the tool's line shape exercises all
//! of them. Which tool the stack declares is the stack's business.

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

use nunki::mutants::{self, Campaign, Survivor, Triage};

/// A command that starts without the variables a campaign is handed
/// ([`mutants::CAMPAIGN_ENV`]): run by a campaign of `nunki` on itself, a
/// script these tests run would read that campaign's — measured, an
/// inherited `NUNKI_MUTATION_BUDGET` fails tests that expect none.
fn bare(mut command: Command) -> Command {
    for variable in mutants::CAMPAIGN_ENV {
        command.env_remove(variable);
    }
    command
}

fn git(at: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=Mutants Test", "-c", "user.email=m@test"])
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

fn write(at: &Path, path: &str, body: &str) {
    let full = at.join(path);
    if let Some(dir) = full.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(full, body).unwrap();
}

fn repo(dir: &Path) -> PathBuf {
    let tree = dir.join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    git(&tree, &["init", "-q", "-b", "dev"]);
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "base"]);
    git(&tree, &["checkout", "-q", "-b", "mission/x"]);
    record_base(&tree);
    tree
}

/// The fingerprint is over **content**, not over `HEAD`. A commit that
/// rewrites history without changing a byte of the touched files must not
/// cost an hour of campaign — SPEC section 7 counts that hour.
#[test]
fn the_fingerprint_follows_the_content_and_not_the_commit() {
    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 2 }\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "L1"]);
    let touched = vec!["src/lib.rs".to_string()];
    let before = mutants::fingerprint(&tree, &touched).unwrap();

    // A new commit, the same bytes in the touched file.
    write(&tree, "README.md", "unrelated\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "something else"]);
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), "");
    assert_eq!(
        mutants::fingerprint(&tree, &touched).unwrap(),
        before,
        "HEAD moved and the touched file did not: the campaign must not replay"
    );

    // The bytes change: so does the fingerprint.
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 3 }\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "L2"]);
    assert_ne!(mutants::fingerprint(&tree, &touched).unwrap(), before);
}

#[test]
fn the_order_the_paths_arrive_in_does_not_change_the_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    write(&tree, "src/a.rs", "pub fn a() {}\n");
    write(&tree, "src/b.rs", "pub fn b() {}\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "two files"]);
    let one = mutants::fingerprint(&tree, &["src/a.rs".into(), "src/b.rs".into()]).unwrap();
    let other = mutants::fingerprint(&tree, &["src/b.rs".into(), "src/a.rs".into()]).unwrap();
    assert_eq!(one, other);
    // And a path repeated is a path, not two.
    let twice = mutants::fingerprint(
        &tree,
        &["src/a.rs".into(), "src/b.rs".into(), "src/a.rs".into()],
    )
    .unwrap();
    assert_eq!(one, twice);
}

/// A campaign's stdout carries the tool's own chatter as well as its
/// survivors. One malformed line is not a lost campaign.
#[test]
fn the_survivors_are_read_out_of_whatever_else_the_tool_printed() {
    let text = "Found 12 mutants to test\n\
        {\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one with 0\"}\n\
        ok  src/lib.rs:9 caught\n\
        {\"id\":\"b\",\"file\":\"src/gate.rs\",\"line\":7}\n\
        \n";
    let survivors = mutants::parse(text);
    assert_eq!(survivors.len(), 2);
    assert_eq!(survivors[0].file, "src/lib.rs");
    assert_eq!(survivors[1].line, 7);
    // Nobody has answered for either of them yet.
    assert!(survivors.iter().all(|s| s.outcome.is_none()));
}

/// A campaign that stopped is read back as lost, not as a green gate.
///
/// The half that matters: `mutants::campaign` finding the process gone. It
/// used to parse whatever the log held and write a `Campaign` from it, so a
/// killed campaign became "no survivor" and gate 7 passed. Now nothing is
/// written, the in-flight record is cleared so no gate stands down for ever,
/// and the next `verify` runs a real one.
#[test]
fn a_campaign_found_stopped_writes_no_result() {
    use nunki::engine::{ExecOutput, fake::FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = slot.tree.clone();
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();

    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");
    // What it printed before it died: a survivor, and no line saying it
    // reached the end.
    std::fs::write(
        &log,
        "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n",
    )
    .unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: git(&tree, &["rev-parse", "HEAD"]),
            started_at: "2026-09-19T02:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: log.clone(),
            deadline_minutes: 45,
        },
    )
    .unwrap();

    // The container is up and the process is not — the shape a kill leaves.
    let engine: std::sync::Arc<dyn nunki::engine::Engine> = std::sync::Arc::new(
        stops_whole(FakeEngine::default())
            .with_liveness("cafe1234", nunki::engine::Liveness::Running)
            .with_exec(ExecOutput {
                status: 0,
                stdout: "nunki-run-ended\n".into(),
                stderr: String::new(),
            }),
    );

    let progress = mutants::campaign(
        &project,
        &slot,
        engine,
        &mission,
        "rust",
        &mutants::Asked {
            base: "dev",
            budget_minutes: 45,
            replay: mutants::Replay::WhenChanged,
            rigor: nunki::mission::Rigor::Critical,
            threshold: 80,
            hardening: &[],
        },
    )
    .unwrap();

    let mutants::Progress::Lost(why) = progress else {
        panic!("a campaign that never said it finished was read as one: {progress:?}");
    };
    assert!(why.contains("without saying it had finished"), "{why}");
    // Nothing recorded, so gate 7 keeps asking rather than passing.
    assert_eq!(mutants::read(&mission).unwrap(), None);
    // And the in-flight record is gone, so no gate stands down for it.
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
}

/// A campaign that stopped **and said why** on stderr is the branch's defect,
/// not a machine's, and it is told apart from one that vanished.
///
/// When a guard fails inside `mutants/` and the stderr names it, a monitor
/// that stops on "lost" leaves the volet gate 7 would send waiting for a
/// human to type `nunki verify`.
#[test]
fn a_campaign_that_stopped_and_said_why_goes_back_to_the_branch() {
    use nunki::engine::{ExecOutput, fake::FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = slot.tree.clone();
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();

    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");
    // What it printed before it died: a survivor, and no line saying it
    // reached the end.
    std::fs::write(
        &log,
        "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n",
    )
    .unwrap();
    // And why, on stderr: what a guard failing inside `mutants/` leaves.
    std::fs::write(
        log.with_extension("err"),
        "FAILED tests/test_register_delivery_boundaries.py::test_br16\n\
         nunki: the campaign could not run, so no mutant was tested\n",
    )
    .unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: git(&tree, &["rev-parse", "HEAD"]),
            started_at: "2026-09-19T02:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: log.clone(),
            deadline_minutes: 45,
        },
    )
    .unwrap();

    // The container is up and the process is not — the shape a kill leaves.
    let engine: std::sync::Arc<dyn nunki::engine::Engine> = std::sync::Arc::new(
        stops_whole(FakeEngine::default())
            .with_liveness("cafe1234", nunki::engine::Liveness::Running)
            .with_exec(ExecOutput {
                status: 0,
                stdout: "nunki-run-ended\n".into(),
                stderr: String::new(),
            }),
    );

    let progress = mutants::campaign(
        &project,
        &slot,
        engine,
        &mission,
        "rust",
        &mutants::Asked {
            base: "dev",
            budget_minutes: 45,
            replay: mutants::Replay::WhenChanged,
            rigor: nunki::mission::Rigor::Critical,
            threshold: 80,
            hardening: &[],
        },
    )
    .unwrap();

    // Not lost: it said why, gate 7 will read that as red, and the monitor
    // goes on to the volet rather than stopping for a human.
    let mutants::Progress::CouldNotRun(why) = progress else {
        panic!("a campaign that stopped and said why was read as {progress:?}");
    };
    assert!(why.contains("without saying it had finished"), "{why}");
    // Nothing recorded, so gate 7 keeps asking rather than passing.
    assert_eq!(mutants::read(&mission).unwrap(), None);
    // And the in-flight record is gone, so no gate stands down for it.
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
}

/// A project and a slot a campaign can be launched in, on a real repository.
fn context(dir: &Path) -> (nunki::project::Project, nunki::slot::Slot) {
    let tree = repo(dir);
    let project = nunki::project::Project::at(
        tree.clone(),
        nunki::project::Config {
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
        dir.join("nunki"),
    );
    let slot = nunki::slot::Slot {
        name: "one".into(),
        tree,
    };
    (project, slot)
}

/// What a launch does with the campaign it is about to kill.
///
/// `run::launch` recreates the agent's container, and a campaign is a
/// detached process inside it: it dies either way. Three states, three
/// answers, and only one of them is a killing.
#[test]
fn a_launch_ends_the_campaign_it_would_have_killed_anyway() {
    use nunki::engine::{ExecOutput, Liveness, fake::FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");
    std::fs::write(&log, "").unwrap();

    let file = |what: &str| -> std::sync::Arc<dyn nunki::engine::Engine> {
        mutants::write_running(
            &project.hq_root,
            &slot.name,
            &mutants::Running {
                off_mission: None,
                chain: Default::default(),
                fingerprint: "abc1234".into(),
                head: "def5678".into(),
                started_at: "2026-09-18T22:52:37Z".into(),
                container: "cafe1234".into(),
                pid: Some(41),
                log: log.clone(),
                // Never overrun, so that "still running" stays the answer
                // however long after `started_at` this test is played: the
                // deadline has its own arm, and it is not what this is about.
                deadline_minutes: u32::MAX,
            },
        )
        .unwrap();
        std::sync::Arc::new(
            stops_whole(FakeEngine::default())
                .with_liveness("cafe1234", Liveness::Running)
                .with_exec(ExecOutput {
                    status: 0,
                    stdout: format!("{what}\n"),
                    stderr: String::new(),
                }),
        )
    };

    // Nothing filed: nothing to end, and nothing said.
    let engine: std::sync::Arc<dyn nunki::engine::Engine> =
        std::sync::Arc::new(FakeEngine::default());
    assert_eq!(
        nunki::run::end_campaign_before_switching(&project, &slot, engine, &mission).unwrap(),
        None
    );

    // Filed, and already over: read back, cleared, and nothing to end. This
    // is what the check mostly does — a record outlives its campaign whenever
    // something stopped before reading it.
    assert_eq!(
        nunki::run::end_campaign_before_switching(
            &project,
            &slot,
            file("nunki-run-ended"),
            &mission
        )
        .unwrap(),
        None
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );

    // Genuinely running: ended, and said since when — and still filed, until
    // the switch has removed its container.
    assert_eq!(
        nunki::run::end_campaign_before_switching(
            &project,
            &slot,
            file("nunki-run-running"),
            &mission
        )
        .unwrap(),
        Some("2026-09-18T22:52:37Z".to_string())
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "the campaign was forgotten before its container was removed"
    );
    assert_eq!(
        mutants::read(&mission).unwrap(),
        None,
        "a campaign cut short was recorded as a measurement"
    );
}

/// `end` stops the campaign and records nothing — nor forgets it.
///
/// What `run::launch` does when it finds one genuinely running: the switch it
/// performs recreates the container the campaign lives in, so the campaign
/// dies either way — and a campaign cut short measured nothing, so gate 7
/// must ask for another rather than read this one. Its record goes with the
/// container (`run::switch_out`), not before.
#[test]
fn ending_a_campaign_records_no_result() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");
    // It had found something, and said nothing about being finished.
    std::fs::write(
        &log,
        "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n",
    )
    .unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: "def5678".into(),
            started_at: "2026-09-18T22:52:37Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log,
            deadline_minutes: 45,
        },
    )
    .unwrap();
    let engine: std::sync::Arc<dyn nunki::engine::Engine> =
        std::sync::Arc::new(FakeEngine::default());

    mutants::end(&project, &slot, engine).unwrap();

    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "`end` forgot the campaign before its container was removed"
    );
    assert_eq!(
        mutants::read(&mission).unwrap(),
        None,
        "a campaign cut short was recorded as a measurement"
    );
}

/// A campaign is only a measurement once it has said it finished.
///
/// Three failures leave the same evidence — a log that parses to zero
/// survivors: a campaign killed halfway, one whose container went away, and
/// one that never compiled. `nunki` read all three as "nothing survived" and
/// gate 7 went green on a measurement nobody made, which is the one thing
/// SPEC 4.4 forbids it: "une porte 7 qui ne peut pas dire « je n'ai pas pu
/// mesurer » ment".
///
/// The exit status cannot carry this. The spawner runs `echo $$ > pid; exec
/// "$@"` so that the pid it publishes is the campaign's own, and a shell that
/// has been replaced cannot write `$?`; dropping the `exec` would take the
/// identity check for every harness run with it.
#[test]
fn a_log_without_the_last_line_is_not_a_finished_campaign() {
    // What a campaign that ran to the end prints, survivors or not.
    assert!(mutants::completed("{\"campaign\":\"done\"}\n"));
    assert!(mutants::completed(
        "Found 12 mutants to test\n\
         {\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n\
         {\"campaign\":\"done\"}\n"
    ));

    // And the three that stopped. Each parses to a campaign with no survivor,
    // which is exactly what a green gate 7 would have been read from.
    for stopped in [
        "",
        "Found 12 mutants to test\n",
        "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n",
        "{\"campaign\":\"started\"}\n",
    ] {
        assert!(
            !mutants::completed(stopped),
            "a campaign that never said it finished read as one: {stopped:?}"
        );
    }
}

#[test]
fn a_campaign_round_trips_through_the_mission_folder() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(mutants::read(dir.path()).unwrap(), None);
    let campaign = Campaign {
        stopped: None,
        files: None,
        chain: Default::default(),
        fingerprint: "abc1234".into(),
        head: "def5678".into(),
        tried: None,
        date: "2026-09-10T12:00:00Z".into(),
        survivors: vec![Survivor {
            found_on: None,
            id: "src/lib.rs:3".into(),
            file: "src/lib.rs".into(),
            line: 3,
            end_line: None,
            description: "replace one with 0".into(),
            outcome: Some(Triage::Equivalent {
                why: "the branch is unreachable from any caller".into(),
                carried_from: None,
            }),
            refused: None,
        }],
    };
    mutants::write(dir.path(), &campaign).unwrap();
    assert_eq!(mutants::read(dir.path()).unwrap(), Some(campaign));
}

#[test]
fn only_two_of_the_three_outcomes_rest_on_a_test() {
    assert_eq!(
        Triage::Killed {
            test: "a_reverted_commit_is_still_caught".into()
        }
        .test(),
        Some("a_reverted_commit_is_still_caught")
    );
    assert_eq!(
        Triage::Bug {
            test: "the_known_hole".into()
        }
        .test(),
        Some("the_known_hole")
    );
    // The one no gate can check, and SPEC gives its counter-check to the HQ.
    assert_eq!(
        Triage::Equivalent {
            why: "x".into(),
            carried_from: None,
        }
        .test(),
        None
    );
}

/// Whether this machine has an engine to lift a container with: the compose
/// command `HQ_COMPOSE` names (or `docker compose`), and `docker` itself.
/// Without them a live test skips; it does not fail.
fn an_engine_is_there() -> bool {
    let raw = std::env::var("HQ_COMPOSE").unwrap_or_else(|_| "docker compose".to_string());
    let mut words = raw.split_whitespace();
    let Some(program) = words.next() else {
        return false;
    };
    let answers = |mut command: Command| {
        command
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    };
    let mut compose = Command::new(program);
    compose.args(words).arg("version");
    let mut docker = Command::new("docker");
    docker.arg("info");
    answers(compose) && answers(docker)
}

/// A campaign stopped in a real container is stopped whole.
///
/// A stand-in campaign is spawned through `ContainerSpawner` exactly as
/// `mutants::campaign` spawns one — the same wrapper, the same `NUNKI_RUN`
/// tag, its log's stem: a script that starts a child, which starts a
/// grandchild that appends to a file every 100 ms and ignores `TERM`. It is
/// then stopped through the function every stopping path shares
/// ([`mutants::stop_whole`]): nothing carrying the tag is left, and the file
/// stops growing.
///
/// On `debian:bookworm-slim`, which ships no `procps` — neither `ps` nor
/// `pkill` — as the agent image does not: the stop works with a POSIX
/// shell, `tr` and `grep`. Its PID 1 is a `sleep` that reaps nothing, so
/// what the stop kills stays a zombie, which the check after it must not
/// count.
///
/// Flip check: put back today's `signal(Terminate)` on the recorded pid in
/// `stop_whole`, and the grandchild is still writing.
///
/// ```text
/// cargo test --test mutants -- --ignored live_a_campaign_is_stopped_whole --nocapture
/// HQ_COMPOSE=/path/to/docker-compose-2.38.2 cargo test --test mutants -- --ignored live_a_campaign_is_stopped_whole
/// ```
#[test]
#[ignore = "lifts real containers; run by hand"]
fn live_a_campaign_is_stopped_whole_in_its_container() {
    use nunki::harness::spawn::{CommandSpec, Spawner};

    if !an_engine_is_there() {
        eprintln!("skipped: no container engine on this machine");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    // World-writable: the container's user writes the file the host reads.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o777)).unwrap();
    }
    let scripts = [
        ("campaign.sh", "#!/bin/sh\n/work/out/child.sh &\nwait\n"),
        ("child.sh", "#!/bin/sh\n/work/out/grandchild.sh &\nwait\n"),
        (
            "grandchild.sh",
            "#!/bin/sh\ntrap '' TERM\nwhile :; do echo x >> /work/out/grown; sleep 0.1; done\n",
        ),
    ];
    for (name, text) in scripts {
        let file = out.join(name);
        std::fs::write(&file, text).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let profile = dir.path().join("profile.yml");
    std::fs::write(
        &profile,
        format!(
            "services:\n\
             \x20 agent:\n\
             \x20   image: debian:bookworm-slim\n\
             \x20   volumes:\n\
             \x20     - {out}:/work/out\n\
             \x20   tmpfs:\n\
             \x20     - {run_dir}\n\
             \x20   command: [\"sleep\", \"600\"]\n",
            out = out.display(),
            run_dir = nunki::engine::spawn::RUN_DIR,
        ),
    )
    .unwrap();

    let engine: std::sync::Arc<dyn nunki::engine::Engine> =
        std::sync::Arc::new(nunki::engine::docker::Docker::real());
    let compose_project =
        nunki::compose::project_name("11111111-2222-4333-8444-555555555555", "stopwhole").unwrap();
    let _ = engine.down(&profile, &compose_project, true);
    let down = common::taken_down(engine.clone(), &[&profile], &compose_project);
    engine.up(&profile, &compose_project).unwrap();

    // `ps` is not there: the stop below cannot have leaned on it.
    let ps = engine
        .exec(
            &profile,
            &compose_project,
            "agent",
            &[
                "sh".into(),
                "-c".into(),
                "command -v ps pkill || echo none".into(),
            ],
        )
        .unwrap();

    let fingerprint = "stopwhole1234567";
    let log = dir.path().join("runs").join("mutants-stopwhole.log");
    let spawner = nunki::engine::spawn::ContainerSpawner::new(
        engine.clone(),
        profile.clone(),
        &compose_project,
        nunki::compose::AGENT_SERVICE,
    )
    .identified_by(fingerprint);
    let spawned = spawner
        .spawn(
            &CommandSpec {
                program: "/work/out/campaign.sh".into(),
                args: vec![fingerprint.into()],
                cwd: PathBuf::from("/work/out"),
                env: Default::default(),
            },
            &log,
        )
        .unwrap();
    let grown = out.join("grown");
    for _ in 0..100 {
        if std::fs::metadata(&grown)
            .map(|m| m.len() > 0)
            .unwrap_or(false)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let started = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);
    let running = mutants::Running {
        off_mission: None,
        chain: Default::default(),
        fingerprint: fingerprint.into(),
        head: "0000000".into(),
        started_at: "2026-10-15T12:00:00Z".into(),
        container: spawned.container.clone(),
        pid: spawned.pid,
        log,
        deadline_minutes: u32::MAX,
    };

    let halt = mutants::stop_whole(&spawner, &running);

    let left = engine
        .exec(
            &profile,
            &compose_project,
            "agent",
            &[
                "sh".into(),
                "-c".into(),
                nunki::engine::spawn::left_script("mutants-stopwhole"),
            ],
        )
        .unwrap();
    let before = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);
    std::thread::sleep(std::time::Duration::from_secs(2));
    let after = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);
    down.now().unwrap();

    assert_eq!(ps.stdout.trim(), "none", "the image ships procps: {ps:?}");
    assert!(started > 0, "the stand-in campaign never wrote");
    assert!(
        matches!(halt, nunki::engine::spawn::Halt::Done { .. }),
        "{halt:?}"
    );
    assert_eq!(left.stdout.trim(), "nunki-left", "{left:?}");
    assert_eq!(before, after, "the grandchild is still writing");
}

/// The script of a real campaign is killed while what it started keeps
/// writing — what code the campaign runs can do to its own ancestor — and
/// `--cancel` is asked to call it off. The script is over, its children are
/// not: the cancel stops them by the campaign's tag before it forgets the
/// record, and the file stops growing.
///
/// The same stand-in as [`live_a_campaign_is_stopped_whole_in_its_container`]
/// (a grandchild that ignores `TERM`), on the same image without `procps`,
/// launched as `mutants::cancel` finds a campaign: the record filed where
/// it reads it, the spawner built as it builds it.
///
/// Flip check: in `mutants::read_back`, forget a campaign whose script has
/// ended without `stop_whole`, as before, and the grandchild is still
/// writing.
///
/// ```text
/// cargo test --test mutants -- --ignored live_a_campaign_whose_script_was_killed --nocapture
/// HQ_COMPOSE=/path/to/docker-compose-2.38.2 cargo test --test mutants -- --ignored live_a_campaign_whose_script_was_killed
/// ```
#[test]
#[ignore = "lifts real containers; run by hand"]
fn live_a_campaign_whose_script_was_killed_is_called_off_whole_in_its_container() {
    use nunki::harness::spawn::{CommandSpec, Presence, Spawned, Spawner};

    if !an_engine_is_there() {
        eprintln!("skipped: no container engine on this machine");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let slot = nunki::slot::Slot {
        name: "killedscript".into(),
        ..slot
    };
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o777)).unwrap();
    }
    let scripts = [
        ("campaign.sh", "#!/bin/sh\n/work/out/child.sh &\nwait\n"),
        ("child.sh", "#!/bin/sh\n/work/out/grandchild.sh &\nwait\n"),
        (
            "grandchild.sh",
            "#!/bin/sh\ntrap '' TERM\nwhile :; do echo x >> /work/out/grown; sleep 0.1; done\n",
        ),
    ];
    for (name, text) in scripts {
        let file = out.join(name);
        std::fs::write(&file, text).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(
        &profile,
        format!(
            "services:\n\
             \x20 proof:\n\
             \x20   image: debian:bookworm-slim\n\
             \x20   volumes:\n\
             \x20     - {out}:/work/out\n\
             \x20   tmpfs:\n\
             \x20     - {run_dir}\n\
             \x20   command: [\"sleep\", \"600\"]\n",
            out = out.display(),
            run_dir = nunki::engine::spawn::RUN_DIR,
        ),
    )
    .unwrap();

    let engine: std::sync::Arc<dyn nunki::engine::Engine> =
        std::sync::Arc::new(nunki::engine::docker::Docker::real());
    let compose_project = nunki::compose::project_name(&project.session(), &slot.name).unwrap();
    let _ = engine.down(&profile, &compose_project, true);
    let down = common::taken_down(engine.clone(), &[&profile], &compose_project);
    engine.up(&profile, &compose_project).unwrap();

    let fingerprint = "killedscript1234";
    let log = dir.path().join("runs").join("mutants-killedscript.log");
    let spawner = nunki::engine::spawn::ContainerSpawner::new(
        engine.clone(),
        profile.clone(),
        &compose_project,
        nunki::compose::PROOF_SERVICE,
    )
    .identified_by(fingerprint);
    let spawned = spawner
        .spawn(
            &CommandSpec {
                program: "/work/out/campaign.sh".into(),
                args: vec![fingerprint.into()],
                cwd: PathBuf::from("/work/out"),
                env: Default::default(),
            },
            &log,
        )
        .unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: fingerprint.into(),
            head: "0000000".into(),
            started_at: "2026-10-15T12:00:00Z".into(),
            container: spawned.container.clone(),
            pid: spawned.pid,
            log,
            deadline_minutes: u32::MAX,
        },
    )
    .unwrap();
    let grown = out.join("grown");
    for _ in 0..100 {
        if std::fs::metadata(&grown)
            .map(|m| m.len() > 0)
            .unwrap_or(false)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let started = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);

    // The script, and only the script, is killed.
    let pid = spawned.pid.expect("the stand-in published its pid");
    let killed = engine
        .exec(
            &profile,
            &compose_project,
            nunki::compose::PROOF_SERVICE,
            &["sh".into(), "-c".into(), format!("kill -KILL {pid}")],
        )
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(500));
    let presence = spawner
        .alive(&Spawned {
            pid: spawned.pid,
            container: spawned.container.clone(),
        })
        .unwrap();
    let orphaned = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);
    std::thread::sleep(std::time::Duration::from_millis(500));
    let still_growing = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0) > orphaned;

    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let cancelled = mutants::cancel(
        &project,
        &slot,
        engine.clone(),
        &mission,
        "its script was killed",
    );

    let left = engine
        .exec(
            &profile,
            &compose_project,
            nunki::compose::PROOF_SERVICE,
            &[
                "sh".into(),
                "-c".into(),
                nunki::engine::spawn::left_script("mutants-killedscript"),
            ],
        )
        .unwrap();
    let before = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);
    std::thread::sleep(std::time::Duration::from_secs(2));
    let after = std::fs::metadata(&grown).map(|m| m.len()).unwrap_or(0);
    let filed = mutants::read_running(&project.hq_root, &slot.name).unwrap();
    down.now().unwrap();

    assert!(started > 0, "the stand-in campaign never wrote");
    assert!(killed.ok(), "the script could not be killed: {killed:?}");
    assert_eq!(presence, Presence::Ended, "the script is not seen as ended");
    assert!(still_growing, "its children did not outlive the script");
    assert!(
        matches!(cancelled, Ok(mutants::Cancelled::Ended(_))),
        "{cancelled:?}"
    );
    assert_eq!(left.stdout.trim(), "nunki-left", "{left:?}");
    assert_eq!(before, after, "the grandchild is still writing");
    assert!(filed.is_none(), "a campaign confirmed over is still filed");
}

/// A campaign, launched detached in a real container and watched to its end,
/// then read back — which is the whole shape SPEC 4.4 gives gate 7.
///
/// The campaign here is a stub that prints the tool's line shape. What has to
/// be right is the launching, the watching, the file it produces and the
/// staleness rule; which tool a stack declares is the stack's business, and
/// `cargo-mutants` is not in this image.
///
/// ```text
/// cargo test --test mutants -- --ignored --nocapture
/// ```
#[test]
#[ignore = "lifts real containers; run by hand"]
fn live_a_campaign_is_launched_watched_and_read_back() {
    use nunki::mutants::Progress;

    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    // In the project's home, where the stack lives, and mounted read-only
    // into the container below: never in the tree the campaign runs on.
    let script = dir.path().join("nunki/stacks/rust").join(mutants::SCRIPT);
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(
        &script,
        "#!/bin/sh\n\
         # A stand-in campaign: the shape nunki reads, without the tool.\n\
         echo \"campaign $1 on $# path(s)\" >&2\n\
         sleep 2\n\
         echo \"{\\\"id\\\":\\\"src/lib.rs:1\\\",\\\"file\\\":\\\"src/lib.rs\\\",\\\"line\\\":1,\
         \\\"description\\\":\\\"replace one with 0 since $NUNKI_BASE\\\"}\"\n\
         echo 'not a survivor, just chatter'\n\
         echo '{\"id\":\"src/lib.rs:1b\",\"file\":\"src/lib.rs\",\"line\":1,\
         \"description\":\"replace one with 255\"}'\n\
         echo '{\"campaign\":\"done\"}'\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    // Changed on the branch, so it is a touched file and the campaign has
    // something to run on.
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 2 }\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "L1"]);

    let project = nunki::project::Project::at(
        dir.path().join("repo"),
        nunki::project::Config {
            root: None,
            harness: "claude-code".into(),
            forge: vec![],
            stacks: vec!["rust".into()],
            protected_branches: vec!["main".into(), "dev".into()],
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
        dir.path().join("nunki"),
    );
    let slot = nunki::slot::Slot {
        name: "mutlive".into(),
        tree: tree.clone(),
    };
    let volume = nunki::run::proof_volume(&slot.name, "m1", "live");
    // The mirror exists before anything mounts it, as it does for every
    // slot nunki makes: the proof container fetches the copy from it.
    let mirror = nunki::git::SlotGit::open(&tree)
        .unwrap()
        .mirror()
        .to_path_buf();
    let file = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let script_at = format!("{}/{}", nunki::run::STACK_AT, mutants::SCRIPT);
    // `safe.directory` for the reason `tests/exec.rs` gives: the fixture
    // runs as root so `apk` can install git, and on Linux git then refuses
    // the mounted tree as "dubious ownership" (measured on the ubuntu
    // runner); a real profile runs as the host's uid and is never asked.
    std::fs::write(
        &file,
        format!(
            "services:\n\
             \x20 agent:\n\
             \x20   image: alpine:3.20\n\
             \x20   volumes:\n\
             \x20     - {tree}:{tree_at}\n\
             \x20   command: [\"sleep\", \"600\"]\n\
             \x20 proof:\n\
             \x20   image: alpine:3.20\n\
             \x20   volumes:\n\
             \x20     - {volume}:{proof}\n\
             \x20     - {mirror}:{mirror_at}:ro\n\
             \x20     - {script}:{script_at}:ro\n\
             \x20   tmpfs:\n\
             \x20     - /run/nunki\n\
             \x20   command: [\"sh\", \"-c\", \"apk add --no-cache git > /dev/null && \
             git config --global --add safe.directory '*' && sleep 600\"]\n\
             \x20   healthcheck:\n\
             \x20     test: [\"CMD-SHELL\", \"command -v git > /dev/null\"]\n\
             \x20     interval: 1s\n\
             \x20     timeout: 2s\n\
             \x20     retries: 60\n\
             \x20     start_period: 1s\n\
             volumes:\n\
             \x20 {volume}:\n",
            tree = tree.display(),
            tree_at = nunki::run::TREE_AT,
            proof = nunki::exec::PROOF_AT,
            mirror = mirror.display(),
            mirror_at = nunki::exec::MIRROR_AT,
            script = script.display(),
        ),
    )
    .unwrap();

    let engine: std::sync::Arc<dyn nunki::engine::Engine> =
        std::sync::Arc::new(nunki::engine::docker::Docker::real());
    let compose_project = nunki::compose::project_name(&project.session(), &slot.name).unwrap();
    let _ = engine.down(&file, &compose_project, true);
    let down = common::taken_down(engine.clone(), &[&file], &compose_project);
    engine.up(&file, &compose_project).unwrap();

    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    // The base by name, the way `campaign` reads it now: it works the paths
    // out itself, so a launcher cannot mean something else by them than the
    // gate that judges what it produced.
    let touched = nunki::gate::touched_since_base(&tree, "dev").unwrap();
    assert!(touched.contains(&"src/lib.rs".to_string()), "{touched:?}");

    let go = || {
        mutants::campaign(
            &project,
            &slot,
            engine.clone(),
            &mission,
            "rust",
            &mutants::Asked {
                base: "dev",
                budget_minutes: 45,
                replay: mutants::Replay::WhenChanged,
                rigor: nunki::mission::Rigor::Critical,
                threshold: 80,
                hardening: &[],
            },
        )
        .unwrap()
    };

    match go() {
        Progress::Started { fingerprint, .. } => println!("started {fingerprint}"),
        other => panic!("expected a launch, got {other:?}"),
    }
    // While it runs, the record is beside the campaign — never in the mission
    // state, which holds the agent's run and only that.
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some()
    );

    let mut finished = None;
    for _ in 0..60 {
        match go() {
            Progress::Running { lines, .. } => {
                println!("running, {lines} line(s)");
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            other => {
                finished = Some(other);
                break;
            }
        }
    }
    match finished.expect("the campaign ended") {
        Progress::Finished { survivors, .. } => assert_eq!(survivors, 2),
        other => panic!("expected a finished campaign, got {other:?}"),
    }
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none(),
        "the record is cleared when the campaign is on file"
    );

    let campaign = mutants::read(&mission).unwrap().expect("it is on file");
    assert_eq!(campaign.survivors.len(), 2, "the chatter is not a survivor");
    assert_eq!(
        campaign.fingerprint,
        mutants::fingerprint(&tree, &touched).unwrap()
    );
    assert!(campaign.survivors.iter().all(|s| s.outcome.is_none()));
    // The fork point reached the script inside the container, through the
    // engine's own `exec -e`, and not only the command nunki built.
    let fork = nunki::gate::fork_point(&tree, "dev").unwrap();
    assert!(
        campaign
            .survivors
            .iter()
            .any(|s| s.description == format!("replace one with 0 since {fork}")),
        "{:?}",
        campaign.survivors
    );

    // Asked again on the same content, it does not spend another campaign.
    match go() {
        Progress::Fresh { survivors } => assert_eq!(survivors, 2),
        other => panic!("it replays only when the touched files change: {other:?}"),
    }

    // And forced to run again on that same content — what a human does when
    // a campaign's answer looked wrong — it reports what **this** run found,
    // not that plus what the one before it found.
    //
    // Several campaigns on one fingerprint write into one log, because the
    // spawner appends and the name carries the fingerprint. If the runs find
    // 5, then 1, then none, `MUTANTS.json` must not say six, every one of them
    // dead — or gate 7 sends a coder back for mutants that no longer exist.
    std::fs::remove_file(mission.join(mutants::FILE)).unwrap();
    let again = loop {
        match go() {
            Progress::Running { .. } | Progress::Started { .. } => {
                std::thread::sleep(std::time::Duration::from_millis(500))
            }
            other => break other,
        }
    };
    match again {
        Progress::Finished { survivors, .. } => assert_eq!(
            survivors, 2,
            "the same two, and not four: the log is this campaign's alone"
        ),
        other => panic!("expected a finished campaign, got {other:?}"),
    }
    assert_eq!(mutants::read(&mission).unwrap().unwrap().survivors.len(), 2);

    down.now().unwrap();
}

/// The HQ's ruling is a verb, not an invitation to hand-edit JSON: the one
/// outcome nobody can check should be given on purpose.
#[test]
fn an_equivalence_is_ruled_by_a_verb_and_lands_in_the_hqs_own_file() {
    let dir = tempfile::tempdir().unwrap();
    // Nothing to rule on yet, and it says so rather than inventing a campaign.
    let err = mutants::rule_equivalent(dir.path(), "src/lib.rs:3", "unreachable").unwrap_err();
    assert!(err.to_string().contains("no campaign"), "{err}");

    mutants::write(
        dir.path(),
        &Campaign {
            stopped: None,
            files: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: "def5678".into(),
            tried: None,
            date: "2026-09-10T12:00:00Z".into(),
            survivors: vec![Survivor {
                found_on: None,
                id: "src/lib.rs:3".into(),
                file: "src/lib.rs".into(),
                line: 3,
                end_line: None,
                description: "replace one with 0".into(),
                outcome: None,
                refused: None,
            }],
        },
    )
    .unwrap();

    let err = mutants::rule_equivalent(dir.path(), "src/lib.rs:9", "unreachable").unwrap_err();
    assert!(err.to_string().contains("no survivor is called"), "{err}");

    mutants::rule_equivalent(dir.path(), "src/lib.rs:3", "no caller reaches it").unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::Equivalent {
            why: "no caller reaches it".into(),
            carried_from: None,
        })
    );
    // And it landed in the HQ's file, not in the agent's.
    assert!(mutants::read_triage(dir.path()).unwrap().is_empty());
}

fn one(id: &str, line: u32, description: &str) -> Survivor {
    Survivor {
        found_on: None,
        id: id.into(),
        file: "src/cells.py".into(),
        line,
        end_line: None,
        description: description.into(),
        outcome: None,
        refused: None,
    }
}

fn ruled(mut survivor: Survivor, why: &str) -> Survivor {
    survivor.outcome = Some(Triage::Equivalent {
        why: why.into(),
        carried_from: None,
    });
    survivor
}

fn ruled_before(dir: &std::path::Path, survivors: Vec<Survivor>) {
    mutants::write(
        dir,
        &Campaign {
            stopped: None,
            files: None,
            chain: Default::default(),
            fingerprint: "old0000".into(),
            head: "def5678".into(),
            date: "2026-09-10T12:00:00Z".into(),
            survivors,
            tried: None,
        },
    )
    .unwrap();
}

fn log_of(survivors: &[Survivor]) -> String {
    let mut text: String = survivors
        .iter()
        .map(|s| serde_json::to_string(s).unwrap() + "\n")
        .collect();
    text.push_str("{\"campaign\":\"done\"}\n");
    text
}

const F_TO_UPPER: &str = "survived: number = format(cell, \"f\") -> number = format(cell, \"F\")";

/// A commit above a ruled survivor moves its line and nothing else. The line
/// is what a commit moves; the mutation is what was ruled on — and the next
/// campaign proposes the ruling, never gives it (HQ review 4).
#[test]
fn a_ruling_follows_its_mutant_to_the_next_campaign_when_only_the_line_moved() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![ruled(
            one("cells.x_json__mutmut_7", 112, F_TO_UPPER),
            "'f' and 'F' agree on finite decimals",
        )],
    );
    let count = mutants::record_finished(
        dir.path(),
        "new1111",
        "abc9999",
        &log_of(&[one("cells.x_json__mutmut_7", 123, F_TO_UPPER)]),
    )
    .unwrap();
    assert_eq!(count, 1);
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.fingerprint, "new1111");
    assert_eq!(campaign.survivors[0].line, 123);
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            why: "'f' and 'F' agree on finite decimals".into(),
            from: mutants::ProposedFrom::Carried {
                commit: "def5678".into()
            },
        })
    );
}

/// A tool that renumbers its mutants must not lose the ruling either, as long
/// as the mutation is told apart: under another id the HQ is proposed its own
/// ruling, and confirms it with one verb.
#[test]
fn a_renamed_mutant_whose_mutation_is_unique_is_proposed_the_ruling() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![ruled(
            one("cells.x_json__mutmut_7", 112, F_TO_UPPER),
            "same output",
        )],
    );
    mutants::record_finished(
        dir.path(),
        "new1111",
        "abc9999",
        &log_of(&[one("cells.x_json__mutmut_9", 118, F_TO_UPPER)]),
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    // Under another id, the match is a heuristic: it proposes, for the HQ to
    // ratify, and never rules (HQ review 2, B).
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            why: "same output".into(),
            from: mutants::ProposedFrom::Carried {
                commit: "def5678".into()
            },
        })
    );
    assert_eq!(mutants::awaiting_ruling(dir.path()).unwrap().len(), 1);
}

/// A different mutation is a different question, and that includes a status
/// that moved: `no tests` is code nothing reaches, which a ruling about a
/// survivor never spoke for.
#[test]
fn a_ruling_does_not_follow_a_mutation_that_changed() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![ruled(
            one("cells.x_json__mutmut_7", 112, F_TO_UPPER),
            "same output",
        )],
    );
    let moved = F_TO_UPPER.replacen("survived", "no tests", 1);
    mutants::record_finished(
        dir.path(),
        "new1111",
        "abc9999",
        &log_of(&[one("cells.x_json__mutmut_7", 112, &moved)]),
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.survivors[0].outcome, None);
}

/// The same `x = False -> x = None` twice in one file is two mutants the
/// ruling may not speak for alike. Ruled again rather than guessed.
#[test]
fn a_ruling_does_not_follow_a_mutation_it_cannot_tell_apart() {
    let dir = tempfile::tempdir().unwrap();
    let flag = "survived: quarantined = False -> quarantined = None";
    ruled_before(
        dir.path(),
        vec![ruled(
            one("run.x_once__mutmut_64", 795, flag),
            "only truth is read",
        )],
    );
    mutants::record_finished(
        dir.path(),
        "new1111",
        "abc9999",
        &log_of(&[
            one("run.x_once__mutmut_70", 801, flag),
            one("run.x_other__mutmut_3", 40, flag),
        ]),
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert!(
        campaign.survivors.iter().all(|s| s.outcome.is_none()),
        "{campaign:?}"
    );

    // The same id still carries, ambiguity or not: it is the same mutant.
    ruled_before(
        dir.path(),
        vec![ruled(
            one("run.x_once__mutmut_64", 795, flag),
            "only truth is read",
        )],
    );
    mutants::record_finished(
        dir.path(),
        "new2222",
        "abc9999",
        &log_of(&[
            one("run.x_once__mutmut_64", 801, flag),
            one("run.x_other__mutmut_3", 40, flag),
        ]),
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert!(campaign.survivors[0].outcome.is_some());
    assert_eq!(campaign.survivors[1].outcome, None);
}

/// A ruling proposed twice still names the campaign it was first given on.
#[test]
fn a_ruling_carried_again_keeps_the_campaign_it_was_given_on() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![ruled(
            one("cells.x_json__mutmut_7", 112, F_TO_UPPER),
            "same output",
        )],
    );
    mutants::record_finished(
        dir.path(),
        "new1111",
        "abc9999",
        &log_of(&[one("cells.x_json__mutmut_7", 123, F_TO_UPPER)]),
    )
    .unwrap();
    mutants::record_finished(
        dir.path(),
        "new2222",
        "fff0000",
        &log_of(&[one("cells.x_json__mutmut_7", 130, F_TO_UPPER)]),
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert!(matches!(
        &campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { commit },
            ..
        }) if commit == "def5678"
    ));
}

/// The log is printed inside the agent's container. An `equivalent` in it
/// would reach the HQ's file with no human having given it.
#[test]
fn an_outcome_written_in_the_campaigns_log_is_never_taken() {
    let injected = ruled(one("cells.x_json__mutmut_7", 112, F_TO_UPPER), "trust me");
    assert_eq!(
        mutants::parse(&log_of(std::slice::from_ref(&injected)))[0].outcome,
        None
    );

    let dir = tempfile::tempdir().unwrap();
    mutants::record_finished(dir.path(), "new1111", "abc9999", &log_of(&[injected])).unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.survivors[0].outcome, None);
}

/// A carried ruling is written with where it came from, and a campaign file
/// written before the field existed still reads.
#[test]
fn where_a_ruling_came_from_round_trips_and_older_files_still_read() {
    let carried = Triage::Equivalent {
        why: "same output".into(),
        carried_from: Some("def5678".into()),
    };
    let text = serde_json::to_string(&carried).unwrap();
    assert_eq!(serde_json::from_str::<Triage>(&text).unwrap(), carried);

    let older = r#"{"kind":"equivalent","why":"same output"}"#;
    assert_eq!(
        serde_json::from_str::<Triage>(older).unwrap(),
        Triage::Equivalent {
            why: "same output".into(),
            carried_from: None,
        }
    );
    // And a ruling given on this campaign writes no empty field.
    let fresh = serde_json::to_string(&Triage::Equivalent {
        why: "same output".into(),
        carried_from: None,
    })
    .unwrap();
    assert!(!fresh.contains("carried_from"), "{fresh}");
}

/// Carried rulings outlive every replay, so a wrong one needs a way back.
#[test]
fn a_ruling_can_be_lifted_and_only_a_ruling() {
    let dir = tempfile::tempdir().unwrap();
    let err = mutants::lift_equivalent(dir.path(), "cells.x_json__mutmut_7").unwrap_err();
    assert!(err.to_string().contains("no campaign"), "{err}");

    ruled_before(
        dir.path(),
        vec![
            ruled(
                one("cells.x_json__mutmut_7", 112, F_TO_UPPER),
                "same output",
            ),
            one("cells.x_json__mutmut_8", 113, "survived: a -> b"),
        ],
    );
    let err = mutants::lift_equivalent(dir.path(), "cells.x_json__mutmut_8").unwrap_err();
    assert!(err.to_string().contains("no `equivalent` ruling"), "{err}");
    let err = mutants::lift_equivalent(dir.path(), "nobody").unwrap_err();
    assert!(err.to_string().contains("no survivor is called"), "{err}");

    mutants::lift_equivalent(dir.path(), "cells.x_json__mutmut_7").unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.survivors[0].outcome, None);

    // And a lifted ruling is not carried by the next campaign.
    mutants::record_finished(
        dir.path(),
        "new1111",
        "abc9999",
        &log_of(&[one("cells.x_json__mutmut_7", 123, F_TO_UPPER)]),
    )
    .unwrap();
    assert_eq!(
        mutants::read(dir.path()).unwrap().unwrap().survivors[0].outcome,
        None
    );
}

#[test]
fn only_the_two_outcomes_that_rest_on_a_test_are_the_coders_to_give() {
    assert!(Triage::Killed { test: "x".into() }.is_the_coders_to_give());
    assert!(Triage::Bug { test: "x".into() }.is_the_coders_to_give());
    // The judgement nobody can check.
    assert!(
        !Triage::Equivalent {
            why: "x".into(),
            carried_from: None,
        }
        .is_the_coders_to_give()
    );
    assert_eq!(
        Triage::Equivalent {
            why: "x".into(),
            carried_from: None,
        }
        .kind(),
        "equivalent"
    );
}

#[test]
fn a_triage_file_the_coder_wrote_and_hq_cannot_read_is_said_not_ignored() {
    let dir = tempfile::tempdir().unwrap();
    assert!(mutants::read_triage(dir.path()).unwrap().is_empty());
    // Created empty by `nunki mission new`, and empty is not an error.
    std::fs::write(dir.path().join("MUTANTS.triage.json"), "").unwrap();
    assert!(mutants::read_triage(dir.path()).unwrap().is_empty());
    // Written and unreadable is another matter: silently treating it as no
    // triage would lose every answer the coder wrote.
    std::fs::write(dir.path().join("MUTANTS.triage.json"), "{not json").unwrap();
    assert!(mutants::read_triage(dir.path()).is_err());
}

/// The mutation script `nunki init` ships, run against the real cargo-mutants
/// (SPEC 4.4, gate 7).
///
/// A test of gate 7 that uses a stub echoing a JSON line proves nothing about
/// the shipped script, which can be wrong in two ways that only running it
/// shows — measured against cargo-mutants 27.1.0:
///
/// 1. `--output DIR` writes into `DIR/mutants.out/`, not into `DIR`. The
///    script read `DIR/missed.txt`, found nothing, and exited 1: every
///    campaign would have failed with "the campaign left no …".
/// 2. Several mutants share one **position** — `> ==`, `> <` and `> >=` are
///    all at `src/lib.rs:2:7` — so neither `file:line` nor `file:line:col`
///    tells them apart, and the coder would have been handed survivors it
///    cannot answer one by one in a file whose whole purpose is that. The
///    identifier is the whole line, which is the tool's own name for a
///    mutant.
/// 3. `--output` creates its own directory and not the path above it, so a
///    clean copy of `HEAD` that has never been built — which is exactly what
///    gate 7 runs in — failed with "create output parent directory".
#[test]
#[ignore = "runs a real mutation campaign; needs cargo-mutants; run by hand"]
fn live_the_shipped_mutation_script_reads_a_real_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("crate");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    // `keep` has no test at all, so its mutants survive; `double` has one, so
    // some of its are caught. A campaign where everything survives would not
    // prove the script reads `missed.txt` rather than every mutant.
    std::fs::write(
        root.join("src/lib.rs"),
        "pub fn keep(n: u8) -> bool {\n    n > 3\n}\n\n\
         pub fn double(n: u8) -> u8 {\n    n * 2\n}\n\n\
         #[cfg(test)]\nmod tests {\n    #[test]\n    fn double_works() {\n        \
         assert_eq!(super::double(2), 4);\n    }\n}\n",
    )
    .unwrap();

    // The script exactly as `nunki init` deposits it, not a copy of it.
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();
    let script = dir
        .path()
        .join("nunki/stacks/rust")
        .join(nunki::mutants::SCRIPT);
    assert!(script.is_file());

    let out = bare(std::process::Command::new(&script))
        .arg("campaign-1")
        .arg("src/lib.rs")
        .current_dir(&root)
        .output()
        .expect("the script runs; cargo-mutants must be installed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // What `nunki` reads is what the script printed, through the very parser
    // gate 7 uses.
    let survivors = nunki::mutants::parse(&stdout);
    assert!(
        survivors.len() >= 4,
        "a crate with an untested function has survivors: {stdout}"
    );
    assert!(
        survivors.iter().all(|s| s.file == "src/lib.rs"),
        "{survivors:?}"
    );
    assert!(
        survivors.iter().any(|s| s.description.contains("replace")),
        "{survivors:?}"
    );

    // The identifiers are distinct, which is the second defect: three mutants
    // of one line differ only by their column.
    let mut ids: Vec<&str> = survivors.iter().map(|s| s.id.as_str()).collect();
    let total = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), total, "two survivors share an id: {survivors:?}");
    let same_line = survivors.iter().filter(|s| s.line == 2).collect::<Vec<_>>();
    assert!(
        same_line.len() >= 2,
        "line 2 carries several mutants: {survivors:?}"
    );

    // And what `double` proves: the script reads the missed list, not every
    // mutant the campaign tried.
    assert!(
        !survivors
            .iter()
            .any(|s| s.description.contains("replace * with /")),
        "that one is caught by the test, and a caught mutant is not a survivor: {survivors:?}"
    );

    // Every survivor carries the span of the code it replaces, from the
    // tool's own listing: one line for an operator, the whole body for a
    // body replaced whole (HQ review, the class rule).
    for s in &survivors {
        assert!(s.span().is_some(), "a span the listing named once: {s:?}");
    }
    let operator = survivors
        .iter()
        .find(|s| s.description.starts_with("replace > with"))
        .expect("an operator survives in `keep`");
    assert_eq!(operator.span(), Some((2, 2)), "{operator:?}");
}

/// The Rust stack's script carries each survivor's span from cargo-mutants'
/// own account of it, the outcome's mutant in `outcomes.json`: its `name`,
/// its `file`, its `span` — the code replaced. Run as `nunki init` deposits
/// it, with a `cargo` that writes what cargo-mutants 27.1.0 was measured to
/// write: a body replaced whole spanning lines 6 to 7. Two mutants under
/// one name keep each its own span, as each outcome names its own.
#[cfg(unix)]
#[test]
fn the_rust_campaign_carries_each_survivors_span_from_the_tools_listing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("crate");
    std::fs::create_dir_all(root.join("src")).unwrap();
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();
    let script = dir
        .path()
        .join("nunki/stacks/rust")
        .join(nunki::mutants::SCRIPT);

    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let mutant = |name: &str, (from, to): (u32, u32)| {
        format!(
            r#"{{"name":"{name}","file":"src/lib.rs","span":{{"start":{{"line":{from},"column":5}},"end":{{"line":{to},"column":10}}}}}}"#
        )
    };
    let mutants = [
        mutant("src/lib.rs:6:5: replace body -> u8 with 0", (6, 7)),
        mutant("src/lib.rs:2:7: replace > with < in keep", (2, 2)),
        mutant("src/lib.rs:9:1: twice", (9, 9)),
        mutant("src/lib.rs:9:1: twice", (9, 12)),
    ];
    let listing = format!("[{}]", mutants.join(","));
    let outcomes = format!(
        r#"{{"outcomes":[{{"scenario":"Baseline","summary":"Success"}},{}],"total_mutants":4,"missed":4,"caught":0,"timeout":0,"unviable":0}}"#,
        mutants
            .iter()
            .map(|m| format!(r#"{{"scenario":{{"Mutant":{m}}},"summary":"MissedMutant"}}"#))
            .collect::<Vec<_>>()
            .join(",")
    );
    std::fs::write(dir.path().join("listing.json"), listing).unwrap();
    std::fs::write(dir.path().join("outcomes.json"), outcomes).unwrap();
    std::fs::write(
        bin.join("cargo"),
        format!(
            "#!/bin/sh\n\
             out=''\n\
             while [ $# -gt 0 ]; do [ \"$1\" = --output ] && out=$2; shift; done\n\
             mkdir -p \"$out/mutants.out\"\n\
             cp {listing} \"$out/mutants.out/mutants.json\"\n\
             cp {outcomes} \"$out/mutants.out/outcomes.json\"\n\
             exit 2\n",
            listing = dir.path().join("listing.json").display(),
            outcomes = dir.path().join("outcomes.json").display(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(
        bin.join("cargo"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();

    let out = bare(std::process::Command::new("sh"))
        .arg(&script)
        .arg("campaign-1")
        .arg("src/lib.rs")
        .current_dir(&root)
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && mutants::completed(&stdout),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let survivors = mutants::parse(&stdout);
    let span = |id: &str| {
        survivors
            .iter()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("{id} in {stdout}"))
            .span()
    };
    assert_eq!(
        span("src/lib.rs:6:5: replace body -> u8 with 0"),
        Some((6, 7))
    );
    assert_eq!(
        span("src/lib.rs:2:7: replace > with < in keep"),
        Some((2, 2))
    );
    let twice: Vec<_> = survivors
        .iter()
        .filter(|s| s.id == "src/lib.rs:9:1: twice")
        .map(|s| s.span())
        .collect();
    assert_eq!(twice, [Some((9, 9)), Some((9, 12))], "{stdout}");
    assert_eq!(mutants::unmeasured(&stdout), None, "{stdout}");
}

/// A campaign that killed everything has nobody to triage, and says so.
///
/// A sentence that asks for "one of the three outcomes" whatever the
/// campaign found makes a clean campaign demand outcomes for nobody. A line that reads the same
/// whatever happened is a line that stops being read.
#[test]
fn a_campaign_with_no_survivor_asks_for_no_outcome() {
    let clean = mutants::ended(0);
    assert!(
        !clean.contains("outcome"),
        "there is nobody to give one: {clean}"
    );
    assert!(clean.contains("no survivor"), "{clean}");

    let three = mutants::ended(3);
    assert!(three.contains("3 survivor(s)"), "{three}");
    assert!(
        three.contains("each needs one of the three outcomes"),
        "{three}"
    );
    // Both name the file the answers are read from, so a human knows where
    // to look either way.
    for said in [&clean, &three] {
        assert!(said.contains(mutants::FILE), "{said}");
    }
}

/// Every sentence this module hands a human is one line, with no run of
/// spaces in the middle of it.
///
/// Without this, `nunki verify` can print
///
/// ```text
/// started; it runs detached, and `nunki verify`                    again reads it back
/// ```
///
/// A multi-line string literal in `main.rs` had been joined by `cargo fmt`,
/// which kept the continuation's indentation **inside** the string. The five
/// gates were green — formatting a literal is not a warning, and no test read
/// the sentence. This one does.
#[test]
fn what_a_campaign_says_is_a_sentence_and_not_a_layout() {
    for said in [mutants::started("m1"), mutants::ended(0), mutants::ended(3)] {
        assert!(!said.contains("  "), "two spaces in a row: {said:?}");
        assert!(!said.contains('\n'), "a line break: {said:?}");
        assert_eq!(said.trim(), said, "space at either end: {said:?}");
    }
    // And it names the mission, because the verb it suggests takes one.
    assert!(mutants::started("m1").contains("nunki verify m1"));
}

fn on_file(dir: &std::path::Path, fingerprint: &str, survivors: usize) {
    let survivors = (0..survivors)
        .map(|i| mutants::Survivor {
            found_on: None,
            id: format!("src/lib.rs:{i}:1: replace a with b"),
            file: "src/lib.rs".into(),
            line: i as u32 + 1,
            end_line: None,
            description: "replace a with b".into(),
            outcome: None,
            refused: None,
        })
        .collect();
    mutants::write(
        dir,
        &mutants::Campaign {
            stopped: None,
            files: None,
            chain: Default::default(),
            fingerprint: fingerprint.into(),
            head: "0".repeat(40),
            date: "2026-09-17T00:00:00Z".into(),
            survivors,
            tried: None,
        },
    )
    .unwrap();
}

/// A campaign costs an hour (SPEC § 7), so one on the same content is not run
/// again. That is the default and it stays the default.
#[test]
fn a_campaign_on_the_same_content_is_not_run_again() {
    let dir = tempfile::tempdir().unwrap();
    on_file(dir.path(), "abc", 2);

    let answer =
        mutants::already_answered(dir.path(), "abc", mutants::Replay::WhenChanged, 45).unwrap();

    assert_eq!(answer, Some(mutants::Progress::Fresh { survivors: 2 }));
}

/// The fingerprint is over the **touched files**. It cannot see a change to
/// the stack's `mutation.sh`, to the tool's version, or to an exclusion added
/// since — and every one of those changes the answer.
///
/// Without it the only way past is deleting `MUTANTS.json` by hand, which is
/// easily done with `MUTANTS.triage.json` alongside: the engine then replaces
/// the missing file with a directory and the mission comes down on
/// `Is a directory (os error 21)`. A verb is cheaper than the workaround it
/// replaces.
#[test]
fn a_campaign_is_run_again_when_the_human_says_something_changed() {
    let dir = tempfile::tempdir().unwrap();
    on_file(dir.path(), "abc", 2);

    let answer = mutants::already_answered(dir.path(), "abc", mutants::Replay::Now, 45).unwrap();

    assert_eq!(answer, None, "the campaign on file was taken anyway");
    // And the file is left where it is: asking again is not deleting.
    assert!(mutants::read(dir.path()).unwrap().is_some());
}

/// Content that moved is run again whoever asks, which is the rule that was
/// already there.
#[test]
fn a_campaign_on_content_that_moved_is_run_again() {
    let dir = tempfile::tempdir().unwrap();
    on_file(dir.path(), "abc", 2);

    let answer =
        mutants::already_answered(dir.path(), "def", mutants::Replay::WhenChanged, 45).unwrap();

    assert_eq!(answer, None);
}

/// Nothing on file is nothing to reuse.
#[test]
fn a_campaign_that_never_ran_is_run() {
    let dir = tempfile::tempdir().unwrap();

    let answer =
        mutants::already_answered(dir.path(), "abc", mutants::Replay::WhenChanged, 45).unwrap();

    assert_eq!(answer, None);
}

/// The campaign is told the commit its branch forked from, so a stack can
/// answer for the lines the branch changed rather than for whole files
/// (SPEC 4.4).
///
/// The fork point and not the base's tip: the base moves on after the
/// branch leaves it, and diffing against the tip would hand the campaign
/// every line merged there since.
#[test]
fn a_campaign_is_told_the_commit_its_branch_forked_from() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = &slot.tree;
    let forked = git(tree, &["rev-parse", "dev"]);
    write(tree, "src/lib.rs", "pub fn one() -> u8 { 2 }\n");
    git(tree, &["commit", "-q", "-am", "L1"]);
    // The base moves on after the branch left it.
    git(tree, &["checkout", "-q", "dev"]);
    write(tree, "src/other.rs", "pub fn other() {}\n");
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-q", "-m", "merged meanwhile"]);
    git(tree, &["checkout", "-q", "mission/x"]);

    let fork = nunki::gate::fork_point(tree, "dev").unwrap();
    assert_eq!(fork, forked, "the fork point, not the base's tip");

    let touched = nunki::gate::touched_since_base(tree, "dev").unwrap();
    let judged = nunki::run::judged(&project, "rust");
    let one = mutants::command(&judged, "abc123", &touched, &fork, 1);
    assert_eq!(
        one.env.get(mutants::BASE_ENV).map(String::as_str),
        Some(forked.as_str()),
        "{one:?}"
    );
    assert_eq!(
        one.args,
        vec!["abc123".to_string(), "src/lib.rs".to_string()]
    );

    // Several stacks run through one shell, whose children inherit the same
    // environment: the variable is set on that shell.
    let mut two = judged.clone();
    two.push(nunki::run::Judged {
        stack: nunki::project::Stack::new("next", "frontend").unwrap(),
        scripts_at: "/work/stack-next".to_string(),
        advisories_at: "/nunki/advisories-next".to_string(),
    });
    let several = mutants::command(&two, "abc123", &touched, &fork, 1);
    assert_eq!(several.program, "sh");
    assert_eq!(
        several.env.get(mutants::BASE_ENV).map(String::as_str),
        Some(forked.as_str())
    );
}

/// The project's `mutation_jobs` reaches the campaign the way the fork point
/// does, in its environment: one stack's script, the shell several run
/// through, and a partial campaign as well as a full one.
#[test]
fn a_campaign_is_told_how_many_mutants_it_may_run_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = &slot.tree;
    let fork = git(tree, &["rev-parse", "dev"]);
    write(tree, "src/lib.rs", "pub fn one() -> u8 { 2 }\n");
    git(tree, &["commit", "-q", "-am", "L1"]);
    let first = git(tree, &["rev-parse", "HEAD"]);
    write(tree, "src/lib.rs", "pub fn one() -> u8 { 3 }\n");
    git(tree, &["commit", "-q", "-am", "volet"]);
    let touched = nunki::gate::touched_since_base(tree, "dev").unwrap();
    let judged = nunki::run::judged(&project, "rust");
    let jobs = |cmd: &nunki::harness::spawn::CommandSpec| cmd.env.get(mutants::JOBS_ENV).cloned();

    for n in [1, 4, 12] {
        let one = mutants::command(&judged, "abc123", &touched, &fork, n);
        assert_eq!(jobs(&one), Some(n.to_string()), "{one:?}");
    }
    let mut two = judged.clone();
    two.push(nunki::run::Judged {
        stack: nunki::project::Stack::new("next", "frontend").unwrap(),
        scripts_at: "/work/stack-next".to_string(),
        advisories_at: "/nunki/advisories-next".to_string(),
    });
    let several = mutants::command(&two, "abc123", &touched, &fork, 3);
    assert_eq!(several.program, "sh");
    assert_eq!(jobs(&several), Some("3".to_string()));

    let partial = Scope::Partial { since: first };
    let full = Scope::Full { why: "x".into() };
    for scope in [partial, full] {
        let cmd = mutants::launch_command(tree, &judged, "fp", &touched, &fork, &scope, 5).unwrap();
        assert_eq!(jobs(&cmd), Some("5".to_string()), "{scope:?}");
    }
}

/// With the fork point, the shipped script answers for the lines the branch
/// changed, against the real tool (SPEC 4.4).
///
/// `keep` has no test and is not touched: its mutants would all survive a
/// whole-file campaign, and must not appear here. `double` is changed on the
/// branch: its mutants are the campaign's, and one of them survives.
///
/// ```text
/// cargo test --test mutants live_the_shipped_mutation_script_answers -- --ignored
/// ```
#[test]
#[ignore = "runs a real mutation campaign; needs cargo-mutants; run by hand"]
fn live_the_shipped_mutation_script_answers_for_the_changed_lines() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("crate");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let lib = |double: &str| {
        format!(
            "pub fn keep(n: u8) -> bool {{\n    n > 3\n}}\n\n\
             pub fn double(n: u8) -> u8 {{\n    {double}\n}}\n\n\
             #[cfg(test)]\nmod tests {{\n    #[test]\n    fn double_works() {{\n        \
             assert!(super::double(2) > 0);\n    }}\n}}\n"
        )
    };
    std::fs::write(root.join("src/lib.rs"), lib("n * 2")).unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    git(&root, &["init", "-q", "-b", "dev"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("src/lib.rs"), lib("n + n")).unwrap();
    git(&root, &["commit", "-q", "-am", "L1"]);

    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();
    let script = dir
        .path()
        .join("nunki/stacks/rust")
        .join(nunki::mutants::SCRIPT);

    let out = bare(std::process::Command::new(&script))
        .arg("campaign-1")
        .arg("src/lib.rs")
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&root)
        .output()
        .expect("the script runs; cargo-mutants must be installed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        nunki::mutants::completed(&stdout),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let survivors = nunki::mutants::parse(&stdout);
    assert!(
        survivors.iter().all(|s| s.description.contains("double")),
        "a mutant outside the changed function: {survivors:?}"
    );
    assert!(
        !survivors.is_empty(),
        "`double` is only checked for being positive: {stdout}"
    );

    // Then a commit that touches only `tests/`, which no campaign mutates,
    // and the partial campaign since, at its chain's fraction of 1/3, as
    // `followup-fixes`' was: it reaches no mutant, and that is a campaign
    // without survivors — not one that measured nothing.
    std::fs::create_dir_all(root.join("tests")).unwrap();
    std::fs::write(
        root.join("tests/engine.rs"),
        "#[test]\nfn doubles() {\n    assert_eq!(tiny::double(2), 4);\n}\n",
    )
    .unwrap();
    git(&root, &["add", "tests/engine.rs"]);
    git(&root, &["commit", "-q", "-m", "a test only"]);
    let out = bare(std::process::Command::new(&script))
        .arg("campaign-2")
        .arg("tests/engine.rs")
        .env(nunki::mutants::BASE_ENV, &base)
        .env(nunki::mutants::SAMPLE_ENV, "3")
        .env(nunki::mutants::BUDGET_ENV, "2700")
        .current_dir(&root)
        .output()
        .expect("the script runs; cargo-mutants must be installed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(nunki::mutants::completed(&stdout), "{stdout}\n{stderr}");
    assert_eq!(nunki::mutants::unmeasured(&stdout), None, "{stdout}");
    assert_eq!(nunki::mutants::tried(&stdout), Some(0), "{stdout}");
    assert_eq!(
        nunki::mutants::sampled(&stdout)
            .unwrap()
            .map(|s| (s.sampled, s.listed)),
        Some((3, 0)),
        "{stdout}"
    );
}

/// The key the Rust stack's script samples a mutant by — the file and the
/// description, as one JSON string — hashed as its `jq` hashes it.
fn sample_key_hash(file: &str, description: &str) -> u64 {
    serde_json::to_string(&[file, description])
        .unwrap()
        .chars()
        .fold(5381u64, |h, c| (h * 33 + u64::from(c)) % 1_000_003)
}

/// Against the real tool, whose 27.1.0 runs its `StructField` mutants
/// whatever `-F` says (sourcefrog/cargo-mutants#632), the shipped script
/// judges the mutants its campaign chose and no other (SPEC 4.4, gate 7):
///
/// - handed one name and no path, at a sample of 1/3, as a recheck is: it
///   ends `done`, judges that mutant alone, and of the `StructField` mutants
///   the tool adds runs only those of the named mutant's file — not the one
///   in `src/far.rs`;
/// - over a diff that reaches the struct expression and `double`, at a
///   sample that leaves the `StructField` mutant out: it ends `done`, and its
///   counts are the sample's.
///
/// ```text
/// cargo test --test mutants live_the_shipped_mutation_script_judges_only_the_mutants_it_chose -- --ignored
/// ```
#[test]
#[ignore = "runs a real mutation campaign; needs cargo-mutants; run by hand"]
fn live_the_shipped_mutation_script_judges_only_the_mutants_it_chose() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("crate");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let lib = |x: &str, double: &str| {
        format!(
            "pub mod far;\n\n\
             #[derive(Default)]\npub struct Point {{\n    pub x: i32,\n    pub y: i32,\n}}\n\n\
             pub fn origin() -> Point {{\n    Point {{\n        x: {x},\n        \
             ..Default::default()\n    }}\n}}\n\n\
             pub fn double(n: i32) -> i32 {{\n    {double}\n}}\n\n\
             #[cfg(test)]\nmod tests {{\n    #[test]\n    fn double_works() {{\n        \
             assert!(super::double(2) > 0);\n    }}\n}}\n"
        )
    };
    std::fs::write(root.join("src/lib.rs"), lib("0", "n * 2")).unwrap();
    std::fs::write(
        root.join("src/far.rs"),
        "pub fn far() -> crate::Point {\n    crate::Point {\n        y: 1,\n        \
         ..Default::default()\n    }\n}\n",
    )
    .unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    git(&root, &["init", "-q", "-b", "dev"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    std::fs::write(root.join("src/lib.rs"), lib("1", "n + n")).unwrap();
    git(&root, &["commit", "-q", "-am", "L1"]);

    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();
    let script = dir
        .path()
        .join("nunki/stacks/rust")
        .join(nunki::mutants::SCRIPT);
    let outcomes = |campaign: &str| -> Vec<String> {
        let text = std::fs::read_to_string(root.join(format!(
            "target/mutants-{campaign}/mutants.out/outcomes.json"
        )))
        .unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        value["outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|o| o["scenario"]["Mutant"]["name"].as_str().map(str::to_string))
            .collect()
    };

    // The whole crate, as the tool lists it: the leak is there to measure.
    let listing = bare(std::process::Command::new("cargo"))
        .args(["mutants", "--no-config", "--list", "--json"])
        .current_dir(&root)
        .output()
        .expect("cargo-mutants must be installed");
    let listing: Vec<serde_json::Value> = serde_json::from_slice(&listing.stdout).unwrap();
    let genre = |g: &str| -> Vec<String> {
        listing
            .iter()
            .filter(|m| m["genre"] == g)
            .map(|m| m["name"].as_str().unwrap().to_string())
            .collect()
    };
    let fields = genre("StructField");
    assert_eq!(fields.len(), 2, "one in each file: {fields:?}");
    let named = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap())
        .find(|n| n.ends_with("replace double -> i32 with 1"))
        .expect("a mutant of double that survives")
        .to_string();

    let names = serde_json::to_string(&[&named]).unwrap();
    let out = bare(std::process::Command::new(&script))
        .arg("campaign-1")
        .env(nunki::mutants::NAMES_ENV, &names)
        .env(nunki::mutants::BASE_ENV, &base)
        .env(nunki::mutants::SAMPLE_ENV, "3")
        .env(nunki::mutants::BUDGET_ENV, "2700")
        .current_dir(&root)
        .output()
        .expect("the script runs; cargo-mutants must be installed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(nunki::mutants::completed(&stdout), "{stdout}\n{stderr}");
    assert_eq!(nunki::mutants::unmeasured(&stdout), None, "{stdout}");
    assert_eq!(nunki::mutants::tried(&stdout), Some(1), "{stdout}");
    assert_eq!(
        nunki::mutants::parse(&stdout)
            .into_iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        vec![named.clone()],
        "{stdout}"
    );
    let said = nunki::mutants::sampled(&stdout).unwrap().unwrap();
    assert_eq!((said.listed, said.extras), (1, Some(1)), "{stdout}");
    let ran = outcomes("campaign-1");
    assert!(
        ran.iter().all(|n| !n.starts_with("src/far.rs")),
        "a StructField mutant outside the campaign's files ran: {ran:?}"
    );
    assert_eq!(
        ran.len(),
        2,
        "the named mutant and its file's leak: {ran:?}"
    );

    // Over the diff, at a sample that leaves the struct expression's
    // `StructField` mutant out: it is listed by the diff, leaks past the
    // sample's filter, runs, and is not judged.
    let field = fields
        .iter()
        .find(|f| f.starts_with("src/lib.rs:"))
        .unwrap()
        .clone();
    let description = field.splitn(4, ':').nth(3).unwrap().trim_start();
    let k = (2..10)
        .find(|k| !sample_key_hash("src/lib.rs", description).is_multiple_of(*k))
        .unwrap();
    let out = bare(std::process::Command::new(&script))
        .arg("campaign-2")
        .arg("src/lib.rs")
        .env(nunki::mutants::BASE_ENV, &base)
        .env(nunki::mutants::SAMPLE_ENV, k.to_string())
        .env(nunki::mutants::BUDGET_ENV, "2700")
        .current_dir(&root)
        .output()
        .expect("the script runs; cargo-mutants must be installed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(nunki::mutants::completed(&stdout), "{stdout}\n{stderr}");
    assert_eq!(nunki::mutants::unmeasured(&stdout), None, "{stdout}");
    let listed: Vec<serde_json::Value> = serde_json::from_str(
        &std::fs::read_to_string(root.join("target/mutants-campaign-2/listed.json")).unwrap(),
    )
    .unwrap();
    assert!(
        listed.iter().any(|m| m["name"] == field.as_str()),
        "the diff reaches the struct expression: {listed:?}"
    );
    let chosen: std::collections::BTreeSet<String> = listed
        .iter()
        .filter(|m| {
            let name = m["name"].as_str().unwrap();
            let description = name.splitn(4, ':').nth(3).unwrap().trim_start();
            sample_key_hash(m["file"].as_str().unwrap(), description).is_multiple_of(k)
        })
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let leaked = usize::from(!chosen.contains(&field));
    assert!(!chosen.is_empty(), "the sample of 1/{k} holds a mutant");
    let said = nunki::mutants::sampled(&stdout).unwrap().unwrap();
    assert_eq!(
        (said.sampled, said.listed as usize),
        (k as u32, listed.len()),
        "{stdout}"
    );
    assert_eq!(said.extras, Some(1), "{stdout}");
    assert_eq!(leaked, 1);
    assert_eq!(
        nunki::mutants::tried(&stdout),
        Some(chosen.len() as u32),
        "{stdout}"
    );
    let survivors: std::collections::BTreeSet<String> = nunki::mutants::parse(&stdout)
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert!(survivors.is_subset(&chosen), "{stdout}");
    let ran = outcomes("campaign-2");
    assert!(ran.contains(&field), "the leak ran: {ran:?}");
    assert_eq!(ran.len(), chosen.len() + 1, "{ran:?}");
}

// ---------------------------------------------------------------------------
// How many mutants a campaign tried, for a `standard` mission's gate 7.
// ---------------------------------------------------------------------------

/// The count is the script's own word on its terminal line, and nothing
/// else: a line without it, a log without a terminal line, or a count on a
/// line that is not the terminal one all say "I do not know".
#[test]
fn the_tried_count_is_read_from_the_terminal_line_only() {
    let log = "Found 12 mutants to test\n\
               {\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"x\"}\n\
               {\"campaign\":\"done\",\"tried\":12}\n";
    assert!(mutants::completed(log), "a count does not hide the end");
    assert_eq!(mutants::tried(log), Some(12));
    assert_eq!(mutants::parse(log).len(), 1);

    assert_eq!(mutants::tried("{\"campaign\":\"done\"}\n"), None);
    assert_eq!(
        mutants::tried("{\"campaign\":\"started\",\"tried\":4}\n"),
        None
    );
    assert_eq!(mutants::tried(""), None);
    assert_eq!(
        mutants::tried("{\"campaign\":\"done\",\"tried\":0}\n"),
        Some(0)
    );
}

/// A finished campaign keeps its count in `MUTANTS.json`; one without a
/// count writes no `tried` at all, so a campaign file is byte for byte what
/// it was before the count existed, and an older file reads as `None`.
#[test]
fn a_campaign_records_how_many_mutants_it_tried_and_an_older_file_still_reads() {
    let dir = tempfile::tempdir().unwrap();
    mutants::record_finished(
        dir.path(),
        "abc1234",
        "def5678",
        "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"x\"}\n\
         {\"campaign\":\"done\",\"tried\":7}\n",
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.tried, Some(7));
    assert_eq!(campaign.survivors.len(), 1);

    let older = tempfile::tempdir().unwrap();
    mutants::record_finished(
        older.path(),
        "abc1234",
        "def5678",
        "{\"campaign\":\"done\"}\n",
    )
    .unwrap();
    let text = std::fs::read_to_string(older.path().join(mutants::FILE)).unwrap();
    assert!(!text.contains("tried"), "{text}");
    assert_eq!(mutants::read(older.path()).unwrap().unwrap().tried, None);

    std::fs::write(
        older.path().join(mutants::FILE),
        "{\"fingerprint\":\"f\",\"head\":\"h\",\"date\":\"d\",\"survivors\":[]}\n",
    )
    .unwrap();
    assert_eq!(mutants::read(older.path()).unwrap().unwrap().tried, None);
}

/// Two stacks, each with a `mutation.sh` of its own, run by the script
/// `nunki` hands a project that carries both.
struct TwoStacks {
    _dir: tempfile::TempDir,
    tree: PathBuf,
    judged: Vec<nunki::run::Judged>,
}

impl TwoStacks {
    fn new(root_script: &str, frontend_script: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let tree = dir.path().join("tree");
        std::fs::create_dir_all(tree.join("frontend/app")).unwrap();
        let mut judged = Vec::new();
        for (name, sub, body) in [
            ("rust", "", root_script),
            ("next", "frontend", frontend_script),
        ] {
            let at = dir.path().join(format!("stack-{name}"));
            std::fs::create_dir_all(&at).unwrap();
            let script = at.join(mutants::SCRIPT);
            std::fs::write(&script, body).unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
            judged.push(nunki::run::Judged {
                stack: nunki::project::Stack::new(name, sub).unwrap(),
                scripts_at: at.display().to_string(),
                advisories_at: String::new(),
            });
        }
        Self {
            _dir: dir,
            tree,
            judged,
        }
    }

    fn run(&self) -> String {
        let touched = vec!["src/lib.rs".to_string(), "frontend/app/page.ts".to_string()];
        let script = mutants::several_campaigns(&self.judged, "abc1234", &touched);
        let out = bare(Command::new("sh"))
            .args(["-c", &script])
            .current_dir(&self.tree)
            .output()
            .expect("sh runs the campaign");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }
}

fn says(lines: &[&str]) -> String {
    let mut script = String::from("#!/bin/sh\n");
    for line in lines {
        script.push_str(&format!("printf '%s\\n' '{line}'\n"));
    }
    script
}

/// Over several stacks, what the Rust stack's campaign ran at reaches
/// `nunki`: its line passes through as it said it, and the campaign keeps
/// its fraction (SPEC 4.4, gate 7: the budget).
#[cfg(unix)]
#[test]
fn a_campaign_over_several_stacks_passes_on_what_its_sample_ran_at() {
    let rust = says(&[
        r#"{"sampled":3,"listed":12,"paced":60,"pace":20}"#,
        r#"{"campaign":"done","tried":4}"#,
    ]);
    let next = says(&[r#"{"campaign":"done","tried":5}"#]);
    let out = TwoStacks::new(&rust, &next).run();
    assert!(mutants::completed(&out), "{out}");
    let said = mutants::sampled(&out)
        .unwrap()
        .expect("the sample line passed on");
    assert_eq!(
        (said.sampled, said.listed, said.pace),
        (3, 12, Some(20)),
        "{out}"
    );
}

/// Over several stacks the count is the sum of theirs, and only when every
/// stack that ran gave one: a sum missing one stack's mutants is a share of
/// the wrong whole.
#[cfg(unix)]
#[test]
fn a_campaign_over_several_stacks_adds_up_what_each_tried() {
    let rust = says(&[
        r#"{"id":"1","file":"src/lib.rs","line":2,"description":"x"}"#,
        r#"{"campaign":"done","tried":3}"#,
    ]);
    let next = says(&[r#"{"campaign":"done","tried":4}"#]);
    let out = TwoStacks::new(&rust, &next).run();
    assert!(mutants::completed(&out), "{out}");
    assert_eq!(mutants::tried(&out), Some(7), "{out}");
    assert_eq!(mutants::parse(&out).len(), 1, "{out}");

    // One stack whose script predates the count: the campaign finished, and
    // says it does not know how many were tried.
    let older = says(&[r#"{"campaign":"done"}"#]);
    let out = TwoStacks::new(&rust, &older).run();
    assert!(mutants::completed(&out), "{out}");
    assert_eq!(mutants::tried(&out), None, "{out}");
}

/// A stack that printed nothing did not finish, whatever jq's exit status
/// says: jq 1.6 — Debian bookworm's — exits 0 under `-e` on an empty input,
/// and the check that relied on it counted a silent stack as done.
#[cfg(unix)]
#[test]
fn a_stack_that_printed_nothing_has_not_finished_the_campaign() {
    let rust = says(&[r#"{"campaign":"done","tried":3}"#]);
    let out = TwoStacks::new(&rust, "#!/bin/sh\nexit 0\n").run();
    assert!(!mutants::completed(&out), "{out}");
    let out = TwoStacks::new(&rust, "#!/bin/sh\necho progress\nexit 1\n").run();
    assert!(!mutants::completed(&out), "{out}");
}

// ---------------------------------------------------------------------------
// A campaign that found mutants and tried none did not measure (security
// round 1 on the rigor mission, HQ ruling).
// ---------------------------------------------------------------------------

/// Found some, tried none: not measured, whatever the terminal line says.
/// Found none, or a line that does not say, is not this rule's to judge.
#[test]
fn a_campaign_that_found_mutants_and_tried_none_did_not_measure() {
    let log = "{\"campaign\":\"done\",\"tried\":0,\"found\":78}\n";
    assert!(mutants::completed(log));
    assert_eq!(mutants::found(log), Some(78));
    let why = mutants::unmeasured(log).expect("78 found and none tried");
    assert!(
        why.contains("found 78") && why.contains("measured nothing"),
        "{why}"
    );

    // One mutant found and none tried is as unmeasured as 78.
    assert!(mutants::unmeasured("{\"campaign\":\"done\",\"tried\":0,\"found\":1}\n").is_some());
    // A count of found without one of tried is no count at all, which gate 7
    // judges as `critical` does, and not a campaign that said it tried
    // nothing (HQ review).
    assert_eq!(
        mutants::unmeasured("{\"campaign\":\"done\",\"found\":3}\n"),
        None
    );
    for measured in [
        "{\"campaign\":\"done\",\"tried\":0,\"found\":0}\n",
        "{\"campaign\":\"done\",\"tried\":1,\"found\":78}\n",
        "{\"campaign\":\"done\",\"tried\":5}\n",
        "{\"campaign\":\"done\"}\n",
        "",
    ] {
        assert_eq!(mutants::unmeasured(measured), None, "{measured:?}");
    }
}

/// Settling one appends the reason to the campaign's stderr, where gate 7
/// reads why a campaign could not run, and leaves a measured one alone.
#[test]
fn an_unmeasured_campaign_leaves_its_reason_where_gate_seven_reads_it() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("mutants-abc1234.log");
    let err = log.with_extension("err");
    std::fs::write(&err, "Found 78 mutants to test\n").unwrap();

    let why =
        mutants::settle_unmeasured(&log, "{\"campaign\":\"done\",\"tried\":0,\"found\":78}\n")
            .unwrap()
            .expect("not measured");
    assert!(why.contains("measured nothing"), "{why}");
    let said = std::fs::read_to_string(&err).unwrap();
    assert!(
        said.starts_with("Found 78 mutants to test\n"),
        "appended: {said}"
    );
    assert!(said.contains("nunki: the campaign found 78"), "{said}");

    let measured = dir.path().join("mutants-def5678.log");
    assert_eq!(
        mutants::settle_unmeasured(
            &measured,
            "{\"campaign\":\"done\",\"tried\":3,\"found\":3}\n"
        )
        .unwrap(),
        None
    );
    assert!(!measured.with_extension("err").exists());
}

// ---------------------------------------------------------------------------
// A campaign cannot lose a survivor it found: the survivors the tool
// reported, on the terminal line, against the survivor lines nunki read
// (security review of the survivors-and-findings mission's predecessor).
// ---------------------------------------------------------------------------

/// Two survivor lines a campaign printed, as `nunki` reads them.
const TWO_SURVIVORS: &str = "{\"id\":\"src/a.rs:1:1: x\",\"file\":\"src/a.rs\",\"line\":1,\"description\":\"x\"}\n\
     {\"id\":\"src/a.rs:2:1: y\",\"file\":\"src/a.rs\",\"line\":2,\"description\":\"y\"}\n";

/// Logs whose terminal line counts more, or fewer, survivors than the lines
/// `nunki` reads — and the two each says.
fn counted_otherwise() -> Vec<(String, u32, usize)> {
    // What the shipped script printed before the fix for one survivor in
    // `src/with\nnewline.rs`, measured on cargo-mutants 27.1.0: the line of
    // `missed.txt` split in two, each half valid JSON.
    let split = "{\"id\":\"src/with\",\"file\":\"src/with\",\"line\":0,\"end_line\":0,\"description\":\"src/with\"}\n\
         {\"id\":\"newline.rs:2:5: replace split -> bool with true\",\"file\":\"newline.rs\",\"line\":2,\"end_line\":0,\"description\":\"replace split -> bool with true\"}\n";
    // And for one in `src/with\ttab.rs`: a raw tab inside a JSON string,
    // which is not JSON, and is skipped as the tool's chatter is.
    let tabbed = "{\"id\":\"src/with\ttab.rs:2:5: replace tabbed -> bool with true\",\"file\":\"src/with\ttab.rs\",\"line\":2,\"end_line\":2,\"description\":\"replace tabbed -> bool with true\"}\n";
    vec![
        (
            format!("{TWO_SURVIVORS}{{\"campaign\":\"done\",\"tried\":5,\"missed\":3}}\n"),
            3,
            2,
        ),
        (
            format!("{TWO_SURVIVORS}{{\"campaign\":\"done\",\"tried\":5,\"missed\":1}}\n"),
            1,
            2,
        ),
        (
            format!("{split}{{\"campaign\":\"done\",\"tried\":5,\"found\":5,\"missed\":1}}\n"),
            1,
            2,
        ),
        (
            format!("{tabbed}{{\"campaign\":\"done\",\"tried\":5,\"found\":5,\"missed\":1}}\n"),
            1,
            0,
        ),
    ]
}

/// A terminal line that counts more survivors than the lines `nunki` read
/// is a survivor lost; one that counts fewer is a line something else
/// wrote, or a name a newline split in two. Either way the campaign did not
/// measure, and says so with both numbers. A line that says no count is read
/// as before, and one whose count agrees measured.
#[test]
fn a_campaign_whose_survivor_lines_are_not_the_tools_count_did_not_measure() {
    for (log, reported, read) in counted_otherwise() {
        assert!(mutants::completed(&log), "{log}");
        assert_eq!(mutants::parse(&log).len(), read, "{log}");
        let why = mutants::unmeasured(&log).unwrap_or_else(|| panic!("measured: {log}"));
        assert!(
            why.contains(&format!("reported {reported} survivor(s)"))
                && why.contains(&format!("read {read} survivor line(s)"))
                && why.contains("measured nothing"),
            "{why}"
        );
    }
    for measured in [
        format!("{TWO_SURVIVORS}{{\"campaign\":\"done\",\"tried\":5,\"missed\":2}}\n"),
        format!("{TWO_SURVIVORS}{{\"campaign\":\"done\",\"tried\":5}}\n"),
        format!("{TWO_SURVIVORS}{{\"campaign\":\"done\"}}\n"),
        "{\"campaign\":\"done\",\"tried\":5,\"found\":5,\"missed\":0}\n".to_string(),
    ] {
        assert_eq!(mutants::unmeasured(&measured), None, "{measured}");
    }
}

/// A campaign that did not measure is never recorded, whoever hands it
/// over: nothing is written in its place, and the campaign on file — here
/// none, so `nunki push` refuses for want of one — stays as it was. One
/// whose count agrees is recorded with every survivor it names.
#[test]
fn a_campaign_whose_count_disagrees_is_never_recorded() {
    for (log, reported, _) in counted_otherwise() {
        let dir = tempfile::tempdir().unwrap();
        match mutants::record_finished(dir.path(), "fp", "abc9999", &log) {
            Err(mutants::MutantsError::Unmeasured(why)) => {
                assert!(why.contains(&format!("reported {reported}")), "{why}")
            }
            other => panic!("recorded a campaign that did not measure: {other:?}\n{log}"),
        }
        assert_eq!(mutants::read(dir.path()).unwrap(), None, "{log}");
    }
    let dir = tempfile::tempdir().unwrap();
    let agreed = format!("{TWO_SURVIVORS}{{\"campaign\":\"done\",\"tried\":5,\"missed\":2}}\n");
    assert_eq!(
        mutants::record_finished(dir.path(), "fp", "abc9999", &agreed).unwrap(),
        2
    );
}

/// Read back in its slot, a finished campaign whose count disagrees is one
/// that could not run, in its own words with both numbers, left beside its
/// log where gate 7 reads it; nothing is recorded, so neither gate 7 nor
/// `nunki push` is answered by it.
#[test]
fn a_campaign_whose_count_disagrees_is_read_back_as_one_that_could_not_run() {
    for (log, reported, read) in counted_otherwise() {
        let dir = tempfile::tempdir().unwrap();
        let (project, slot) = context(dir.path());
        let mission = dir.path().join("mission");
        let engine = in_flight(
            &project,
            &slot,
            &mission,
            &log,
            u32::MAX,
            nunki::engine::Liveness::Running,
            "nunki-run-ended",
        );

        let progress = mutants::read_back(&project, &slot, engine, &mission)
            .unwrap()
            .unwrap();

        match &progress {
            mutants::Progress::CouldNotRun(why) => assert!(
                why.contains(&format!("reported {reported} survivor(s)"))
                    && why.contains(&format!("read {read} survivor line(s)")),
                "{why}"
            ),
            other => panic!("{other:?}\n{log}"),
        }
        assert_eq!(mutants::read(&mission).unwrap(), None, "{log}");
        let said = std::fs::read_to_string(mission.join("mutants.err")).unwrap();
        assert!(said.contains(&format!("reported {reported}")), "{said}");
        assert!(
            mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .is_none()
        );
    }
}

/// Over several stacks the survivors each tool reported are added up, and
/// given only when every stack gave a count; a stack whose count is not its
/// own survivor lines leaves the campaign unfinished, saying both numbers —
/// compared only in the sum, its lost line would be cancelled by another
/// stack's extra one.
#[cfg(unix)]
#[test]
fn a_campaign_over_several_stacks_adds_up_the_survivors_each_tool_reported() {
    let one = r#"{"id":"1","file":"src/lib.rs","line":2,"description":"x"}"#;
    let rust = says(&[one, r#"{"campaign":"done","tried":3,"missed":1}"#]);
    let next = says(&[r#"{"campaign":"done","tried":4,"missed":0}"#]);
    let out = TwoStacks::new(&rust, &next).run();
    assert!(mutants::completed(&out), "{out}");
    assert!(out.contains(r#""missed":1"#), "{out}");
    assert_eq!(mutants::unmeasured(&out), None, "{out}");

    let older = says(&[r#"{"campaign":"done","tried":4}"#]);
    let out = TwoStacks::new(&rust, &older).run();
    assert!(mutants::completed(&out), "{out}");
    assert!(!out.contains("missed"), "{out}");

    // One stack lost a line, the other printed one too many: the sum agrees,
    // and the campaign is still not finished.
    let lost = says(&[r#"{"campaign":"done","tried":3,"missed":1}"#]);
    let extra = says(&[
        r#"{"id":"2","file":"app/page.ts","line":1,"description":"y"}"#,
        r#"{"campaign":"done","tried":4,"missed":0}"#,
    ]);
    let judged = TwoStacks::new(&lost, &extra);
    let touched = vec!["src/lib.rs".to_string(), "frontend/app/page.ts".to_string()];
    let script = mutants::several_campaigns(&judged.judged, "abc1234", &touched);
    let ran = bare(Command::new("sh"))
        .args(["-c", &script])
        .current_dir(&judged.tree)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&ran.stdout);
    assert!(!mutants::completed(&out), "{out}");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("rust stack's tool reported 1 survivor(s)")
            && said.contains("printed 0 survivor line(s)"),
        "{said}"
    );
    assert!(
        said.contains("next stack's tool reported 0 survivor(s)")
            && said.contains("printed 1 survivor line(s)"),
        "{said}"
    );
}

/// Over several stacks `found` is summed like `tried`, and given only when
/// every stack gave one.
#[cfg(unix)]
#[test]
fn a_campaign_over_several_stacks_adds_up_what_each_found() {
    let rust = says(&[r#"{"campaign":"done","tried":3,"found":5}"#]);
    let next = says(&[r#"{"campaign":"done","tried":4,"found":4}"#]);
    let out = TwoStacks::new(&rust, &next).run();
    assert_eq!(mutants::tried(&out), Some(7), "{out}");
    assert_eq!(mutants::found(&out), Some(9), "{out}");

    let older = says(&[r#"{"campaign":"done","tried":4}"#]);
    let out = TwoStacks::new(&rust, &older).run();
    assert_eq!(mutants::tried(&out), Some(7), "{out}");
    assert_eq!(mutants::found(&out), None, "{out}");

    // A stack that found mutants and tried none leaves the whole campaign
    // unfinished, even beside a stack that tried nothing either.
    let none = says(&[r#"{"campaign":"done","tried":0,"found":12}"#]);
    let empty = says(&[r#"{"campaign":"done","tried":0,"found":0}"#]);
    let out = TwoStacks::new(&none, &empty).run();
    assert!(!mutants::completed(&out), "{out}");
}

/// One stack that found mutants and tried none measured nothing, and the
/// sum must not hide it behind another stack's count.
#[cfg(unix)]
#[test]
fn a_stack_that_found_mutants_and_tried_none_leaves_the_campaign_unfinished() {
    let none = says(&[r#"{"campaign":"done","tried":0,"found":12}"#]);
    let some = says(&[r#"{"campaign":"done","tried":5,"found":5}"#]);
    let out = TwoStacks::new(&none, &some).run();
    assert!(!mutants::completed(&out), "{out}");
    let out = TwoStacks::new(&some, &none).run();
    assert!(!mutants::completed(&out), "{out}");
}

/// Read back, a campaign that said it finished having found mutants and
/// tried none is not recorded: it goes back to the branch as one that could
/// not run, with its reason left where gate 7 reads it.
#[test]
fn a_finished_campaign_that_tried_nothing_of_what_it_found_is_not_recorded() {
    use nunki::engine::{ExecOutput, fake::FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = slot.tree.clone();
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();

    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");
    std::fs::write(&log, "{\"campaign\":\"done\",\"tried\":0,\"found\":12}\n").unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: git(&tree, &["rev-parse", "HEAD"]),
            started_at: "2026-09-19T02:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: log.clone(),
            deadline_minutes: 45,
        },
    )
    .unwrap();
    let engine: std::sync::Arc<dyn nunki::engine::Engine> = std::sync::Arc::new(
        stops_whole(FakeEngine::default())
            .with_liveness("cafe1234", nunki::engine::Liveness::Running)
            .with_exec(ExecOutput {
                status: 0,
                stdout: "nunki-run-ended\n".into(),
                stderr: String::new(),
            }),
    );

    let progress = mutants::campaign(
        &project,
        &slot,
        engine,
        &mission,
        "rust",
        &mutants::Asked {
            base: "dev",
            budget_minutes: 45,
            replay: mutants::Replay::WhenChanged,
            rigor: nunki::mission::Rigor::Critical,
            threshold: 80,
            hardening: &[],
        },
    )
    .unwrap();

    let mutants::Progress::CouldNotRun(why) = progress else {
        panic!("a campaign that tried none of 12 was read as {progress:?}");
    };
    assert!(why.contains("measured nothing"), "{why}");
    assert_eq!(mutants::read(&mission).unwrap(), None, "nothing recorded");
    let said = std::fs::read_to_string(log.with_extension("err")).unwrap();
    assert!(said.contains("found 12"), "{said}");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
}

// ---------------------------------------------------------------------------
// A campaign says it finished once (HQ review of the rigor mission).
// ---------------------------------------------------------------------------

/// A log with two done lines is not a finished campaign, whichever of them
/// carries the bigger count: the first and the last are both a line
/// something else could have written, so neither is read.
#[test]
fn a_log_that_says_it_finished_twice_is_not_a_finished_campaign() {
    let survivor = "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"x\"}\n";
    for log in [
        format!(
            "{{\"campaign\":\"done\",\"tried\":1000}}\n{survivor}{{\"campaign\":\"done\",\"tried\":3}}\n"
        ),
        format!(
            "{survivor}{{\"campaign\":\"done\",\"tried\":3}}\n{{\"campaign\":\"done\",\"tried\":1000}}\n"
        ),
    ] {
        assert!(!mutants::completed(&log), "{log}");
        assert_eq!(mutants::tried(&log), None, "{log}");
        let why = mutants::repeated(&log).expect("said twice");
        assert!(why.contains("finished 2 times"), "{why}");
    }
    let once = format!("{survivor}{{\"campaign\":\"done\",\"tried\":3}}\n");
    assert!(mutants::completed(&once));
    assert_eq!(mutants::tried(&once), Some(3));
    assert_eq!(mutants::repeated(&once), None);
    assert_eq!(mutants::repeated(""), None);
}

/// Read back by the monitor, such a log is a campaign that could not run,
/// with its reason where gate 7 reads it — not a lost campaign, and nothing
/// is recorded.
#[test]
fn a_campaign_that_said_it_finished_twice_leaves_its_reason_and_no_result() {
    use nunki::engine::{ExecOutput, fake::FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = slot.tree.clone();
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();

    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");
    std::fs::write(
        &log,
        "{\"campaign\":\"done\",\"tried\":1000,\"found\":1000}\n\
         {\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n\
         {\"campaign\":\"done\",\"tried\":1,\"found\":1}\n",
    )
    .unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: git(&tree, &["rev-parse", "HEAD"]),
            started_at: "2026-09-19T02:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: log.clone(),
            deadline_minutes: 45,
        },
    )
    .unwrap();
    let engine: std::sync::Arc<dyn nunki::engine::Engine> = std::sync::Arc::new(
        stops_whole(FakeEngine::default())
            .with_liveness("cafe1234", nunki::engine::Liveness::Running)
            .with_exec(ExecOutput {
                status: 0,
                stdout: "nunki-run-ended\n".into(),
                stderr: String::new(),
            }),
    );

    let progress = mutants::campaign(
        &project,
        &slot,
        engine,
        &mission,
        "rust",
        &mutants::Asked {
            base: "dev",
            budget_minutes: 45,
            replay: mutants::Replay::WhenChanged,
            rigor: nunki::mission::Rigor::Critical,
            threshold: 80,
            hardening: &[],
        },
    )
    .unwrap();

    let mutants::Progress::CouldNotRun(why) = progress else {
        panic!("a log that said it finished twice was read as {progress:?}");
    };
    assert!(why.contains("finished 2 times"), "{why}");
    let said = std::fs::read_to_string(log.with_extension("err")).unwrap();
    assert!(
        said.contains("nunki: the campaign said it had finished 2 times"),
        "{said}"
    );
    assert_eq!(mutants::read(&mission).unwrap(), None);
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
}

/// Over several stacks, a stack that said it finished twice did not finish,
/// by the same rule — and a stack that said it once still counts.
#[cfg(unix)]
#[test]
fn a_stack_that_said_it_finished_twice_has_not_finished_the_campaign() {
    let rust = says(&[r#"{"campaign":"done","tried":3,"found":3}"#]);
    let twice = says(&[
        r#"{"campaign":"done","tried":1000,"found":1000}"#,
        r#"{"campaign":"done","tried":4,"found":4}"#,
    ]);
    let out = TwoStacks::new(&rust, &twice).run();
    assert!(!mutants::completed(&out), "{out}");
    assert_eq!(
        mutants::repeated(&out),
        None,
        "no done line is left at all: {out}"
    );

    let once = says(&[r#"{"campaign":"done","tried":4,"found":4}"#]);
    let out = TwoStacks::new(&rust, &once).run();
    assert!(mutants::completed(&out), "{out}");
    assert_eq!(mutants::tried(&out), Some(7), "{out}");
}

// ---------------------------------------------------------------------------
// The coder's proposal of an equivalence, and the HQ's ruling on it.
// ---------------------------------------------------------------------------

fn proposes(dir: &Path, answers: &[(&str, &str)]) {
    let map = answers
        .iter()
        .map(|(id, why)| {
            (
                (*id).to_string(),
                Triage::EquivalentProposed {
                    why: (*why).to_string(),
                },
            )
        })
        .collect();
    mutants::write_triage(dir, &map).unwrap();
}

/// The coder's file takes the proposal in the shape the prompt gives, and
/// `why` is required: a proposal with no reason field is not a file `nunki`
/// reads as one.
#[test]
fn a_proposal_reads_in_the_shape_the_prompt_gives_and_needs_its_reason() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(mutants::TRIAGE_FILE),
        r#"{"m1": {"kind": "equivalent_proposed", "why": "only a log line reads it"}}"#,
    )
    .unwrap();
    let triage = mutants::read_triage(dir.path()).unwrap();
    assert_eq!(
        triage.get("m1"),
        Some(&Triage::EquivalentProposed {
            why: "only a log line reads it".into()
        })
    );
    assert!(triage["m1"].is_the_coders_to_give());
    assert_eq!(triage["m1"].test(), None);
    assert_eq!(triage["m1"].kind(), "equivalent_proposed");

    std::fs::write(
        dir.path().join(mutants::TRIAGE_FILE),
        r#"{"m1": {"kind": "equivalent_proposed"}}"#,
    )
    .unwrap();
    // A proposal without its sentence is not read, and is named as one that
    // cannot be read (HQ review 3: an entry is refused, never the file).
    assert!(mutants::read_triage(dir.path()).unwrap().is_empty());
    let foreign = mutants::foreign(dir.path()).unwrap();
    assert_eq!(foreign.len(), 1);
    assert_eq!(foreign[0].kind, "equivalent_proposed");
    assert!(foreign[0].why.contains("why"), "{:?}", foreign[0]);
}

/// Old files keep reading: a campaign and a triage written before the
/// proposal existed read as they did, and a campaign with no refusal writes
/// no field for one.
#[test]
fn old_triage_and_campaign_files_still_read() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(mutants::FILE),
        r#"{"fingerprint":"f","head":"h","date":"d","survivors":[
            {"id":"m1","file":"src/lib.rs","line":3,"description":"replace one with 0",
             "outcome":{"kind":"equivalent","why":"same output"}},
            {"id":"m2","file":"src/lib.rs","line":4}]}"#,
    )
    .unwrap();
    std::fs::write(
        dir.path().join(mutants::TRIAGE_FILE),
        r#"{"m2": {"kind": "killed", "test": "one_is_one"}}"#,
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.survivors[0].refused, None);
    assert_eq!(campaign.survivors[1].refused, None);
    assert!(mutants::open(dir.path(), false).unwrap().is_empty());
    assert!(mutants::awaiting_ruling(dir.path()).unwrap().is_empty());

    mutants::write(dir.path(), &campaign).unwrap();
    let written = std::fs::read_to_string(dir.path().join(mutants::FILE)).unwrap();
    assert!(!written.contains("refused"), "{written}");
}

/// A survivor whose `killed` the campaign refutes — the campaign ran on the
/// content as it stands, and found it alive — is open: its lot may be handed
/// over awaiting a ruling on it, as for any survivor without an outcome. On
/// other content, the `killed` answers it until the recheck.
#[test]
fn a_survivor_whose_killed_the_campaign_refutes_is_open() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(dir.path(), vec![one("m1", 1, "a")]);
    let coders = [(
        "m1".to_string(),
        Triage::Killed {
            test: "one_is_one".into(),
        },
    )]
    .into_iter()
    .collect();
    mutants::write_triage(dir.path(), &coders).unwrap();
    assert!(mutants::open(dir.path(), false).unwrap().is_empty());
    assert_eq!(mutants::open(dir.path(), true).unwrap(), vec!["m1"]);
}

/// A survivor with a valid proposal is no longer open — it cannot be awaited
/// and proposed at once — and it awaits the HQ. A blank one leaves it open,
/// and awaits nothing.
#[test]
fn a_survivor_with_a_proposal_is_not_open_and_awaits_the_hq() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![
            one("m1", 1, "a"),
            one("m2", 2, "b"),
            one("m3", 3, "c"),
            ruled(one("m4", 4, "d"), "the HQ's"),
        ],
    );
    proposes(
        dir.path(),
        &[
            ("m1", "only a log line reads it"),
            ("m2", "  "),
            ("m4", "the HQ's already"),
        ],
    );
    assert_eq!(mutants::open(dir.path(), false).unwrap(), vec!["m2", "m3"]);
    let waiting = mutants::awaiting_ruling(dir.path()).unwrap();
    assert_eq!(
        waiting,
        vec![mutants::Proposal {
            id: "m1".into(),
            file: "src/cells.py".into(),
            line: 1,
            why: "only a log line reads it".into(),
            from: None,
        }]
    );
    assert_eq!(
        mutants::proposals_await(&waiting).as_deref(),
        Some(
            "1 equivalence proposal(s) await the HQ's ruling (1 from the coder), and `nunki \
             push` refuses until each is ratified or refused"
        )
    );
    assert_eq!(mutants::proposals_await(&[]), None);
}

/// `--ratify` writes exactly what `--equivalent` writes: the same campaign
/// file, byte for byte, when the reason is the same — and the proposal is
/// gone from the coder's file, because it is a ruling now.
#[test]
fn ratifying_writes_the_same_equivalence_equivalent_writes() {
    let by_hand = tempfile::tempdir().unwrap();
    let ratified = tempfile::tempdir().unwrap();
    for dir in [by_hand.path(), ratified.path()] {
        ruled_before(dir, vec![one("m1", 1, "a"), one("m2", 2, "b")]);
    }
    mutants::rule_equivalent(by_hand.path(), "m1", "only a log line reads it").unwrap();
    proposes(
        ratified.path(),
        &[("m1", "only a log line reads it"), ("m2", "kept")],
    );
    let why = mutants::ratify(ratified.path(), "m1", None).unwrap();
    assert_eq!(why, "only a log line reads it");
    assert_eq!(
        std::fs::read_to_string(by_hand.path().join(mutants::FILE)).unwrap(),
        std::fs::read_to_string(ratified.path().join(mutants::FILE)).unwrap()
    );
    let left = mutants::read_triage(ratified.path()).unwrap();
    assert!(!left.contains_key("m1"), "{left:?}");
    assert!(left.contains_key("m2"), "only the ratified one is taken");

    // `--because` replaces the coder's sentence.
    let why = mutants::ratify(ratified.path(), "m2", Some("the HQ's own words")).unwrap();
    assert_eq!(why, "the HQ's own words");
    let campaign = mutants::read(ratified.path()).unwrap().unwrap();
    assert_eq!(
        campaign.survivors[1].outcome,
        Some(Triage::Equivalent {
            why: "the HQ's own words".into(),
            carried_from: None,
        })
    );
    assert!(
        mutants::awaiting_ruling(ratified.path())
            .unwrap()
            .is_empty()
    );
}

/// Only a proposal is ratified, and one with a reason: anything else is said.
#[test]
fn ratifying_needs_a_proposal_with_a_reason() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(dir.path(), vec![one("m1", 1, "a"), one("m2", 2, "b")]);
    proposes(dir.path(), &[("m2", " ")]);

    let err = mutants::ratify(dir.path(), "m1", None).unwrap_err();
    assert!(err.to_string().contains("proposes no equivalence"), "{err}");
    let err = mutants::ratify(dir.path(), "m2", None).unwrap_err();
    assert!(err.to_string().contains("gives no reason"), "{err}");
    proposes(dir.path(), &[("m2", "only a log line reads it")]);
    let err = mutants::ratify(dir.path(), "m2", Some(" \u{200b}")).unwrap_err();
    assert!(err.to_string().contains("blank"), "{err}");
    // Nothing was written by the refusals.
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert!(campaign.survivors.iter().all(|s| s.outcome.is_none()));
}

/// A ratified proposal is proposed again to the next campaign, from the
/// HQ's ruling (HQ review 4: carry never rules); a coder's proposal is
/// never carried — nothing it says lands in the HQ's file.
#[test]
fn a_ratified_proposal_is_proposed_again_and_a_coders_proposal_never_carried() {
    let dir = tempfile::tempdir().unwrap();
    let before = vec![one("m1", 1, "a"), one("m2", 2, "b")];
    ruled_before(dir.path(), before.clone());
    proposes(
        dir.path(),
        &[("m1", "only a log line reads it"), ("m2", "same constant")],
    );
    mutants::ratify(dir.path(), "m2", None).unwrap();

    // A commit above both moves their lines; the next campaign finds them.
    let moved: Vec<Survivor> = before
        .iter()
        .map(|s| Survivor {
            found_on: None,
            line: s.line + 5,
            end_line: None,
            ..s.clone()
        })
        .collect();
    mutants::record_finished(dir.path(), "new0000", "abc9999", &log_of(&moved)).unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(
        campaign.survivors[0].outcome, None,
        "a proposal is never carried"
    );
    assert_eq!(
        campaign.survivors[1].outcome,
        Some(Triage::ProposedByNunki {
            why: "same constant".into(),
            from: mutants::ProposedFrom::Carried {
                commit: "def5678".into()
            },
        })
    );
    // The coder's proposal is still in the coder's file: both await.
    let waiting = mutants::awaiting_ruling(dir.path()).unwrap();
    assert_eq!(
        waiting
            .iter()
            .map(|p| (p.id.as_str(), p.from.is_some()))
            .collect::<Vec<_>>(),
        vec![("m1", false), ("m2", true)]
    );
}

/// `--refuse` takes the proposal out of the coder's file, records the
/// refusal on the survivor, reopens it — and the next run reads why in
/// `FOLLOWUP_HQ.md`. A proposal written again on it is no outcome.
#[test]
fn refusing_reopens_the_survivor_and_the_next_run_reads_why() {
    let hq = tempfile::tempdir().unwrap();
    let paths = nunki::mission::dir::Paths::of(hq.path(), "m1");
    std::fs::create_dir_all(&paths.dir).unwrap();
    ruled_before(&paths.dir, vec![one("m1", 1, "a"), one("m2", 2, "b")]);
    proposes(
        &paths.dir,
        &[("m1", "only a log line reads it"), ("m2", "kept")],
    );
    assert_eq!(
        mutants::open(&paths.dir, false).unwrap(),
        Vec::<String>::new()
    );

    mutants::refuse_and_say(&paths, "Arnaud", "m1", "the CLI prints that line").unwrap();

    assert_eq!(mutants::open(&paths.dir, false).unwrap(), vec!["m1"]);
    let triage = mutants::read_triage(&paths.dir).unwrap();
    assert!(!triage.contains_key("m1"), "{triage:?}");
    assert!(triage.contains_key("m2"), "only the refused one is taken");
    let campaign = mutants::read(&paths.dir).unwrap().unwrap();
    assert_eq!(
        campaign.survivors[0].refused,
        Some(mutants::Refusal {
            proposed: "only a log line reads it".into(),
            because: "the CLI prints that line".into(),
        })
    );
    assert_eq!(campaign.survivors[0].outcome, None);
    let followup = std::fs::read_to_string(&paths.followup).unwrap();
    assert!(
        followup.contains("Arnaud refused an equivalence"),
        "{followup}"
    );
    assert!(followup.contains("`m1`"), "{followup}");
    assert!(followup.contains("only a log line reads it"), "{followup}");
    assert!(followup.contains("the CLI prints that line"), "{followup}");

    // Proposed again: still open, and not awaiting the HQ.
    proposes(
        &paths.dir,
        &[("m1", "only a log line reads it, truly"), ("m2", "kept")],
    );
    assert_eq!(mutants::open(&paths.dir, false).unwrap(), vec!["m1"]);
    let waiting = mutants::awaiting_ruling(&paths.dir).unwrap();
    assert_eq!(
        waiting.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        vec!["m2"]
    );
    let survivor = &campaign.survivors[0];
    let coders = mutants::read_triage(&paths.dir).unwrap();
    assert_eq!(mutants::answer(survivor, &coders), None);
    assert!(
        mutants::not_an_outcome(survivor, &coders)
            .unwrap()
            .contains("the CLI prints that line")
    );

    // And a later ruling of the HQ's supersedes its refusal.
    mutants::ratify(&paths.dir, "m1", None).unwrap();
    let campaign = mutants::read(&paths.dir).unwrap().unwrap();
    assert_eq!(campaign.survivors[0].refused, None);
    assert!(mutants::open(&paths.dir, false).unwrap().is_empty());
}

/// A refusal says why, and is of a proposal: anything else is refused, and
/// nothing is written.
#[test]
fn refusing_needs_a_reason_and_a_proposal() {
    let hq = tempfile::tempdir().unwrap();
    let paths = nunki::mission::dir::Paths::of(hq.path(), "m1");
    std::fs::create_dir_all(&paths.dir).unwrap();
    ruled_before(&paths.dir, vec![one("m1", 1, "a"), one("m2", 2, "b")]);
    proposes(&paths.dir, &[("m1", "only a log line reads it")]);

    let err = mutants::refuse_and_say(&paths, "Arnaud", "m1", " \n").unwrap_err();
    assert!(err.to_string().contains("--because"), "{err}");
    let err = mutants::refuse_and_say(&paths, "Arnaud", "m2", "no").unwrap_err();
    assert!(err.to_string().contains("proposes no equivalence"), "{err}");
    let err = mutants::refuse_and_say(&paths, "Arnaud", "m9", "no").unwrap_err();
    assert!(err.to_string().contains("no survivor is called"), "{err}");
    assert!(
        !paths.followup.exists(),
        "nothing said for a refusal refused"
    );
    assert_eq!(mutants::awaiting_ruling(&paths.dir).unwrap().len(), 1);

    // A proposal on a survivor the campaign does not hold is said too.
    proposes(&paths.dir, &[("gone", "only a log line reads it")]);
    let err = mutants::refuse_and_say(&paths, "Arnaud", "gone", "no").unwrap_err();
    assert!(err.to_string().contains("no survivor is called"), "{err}");
}

/// A refusal is the HQ's, and is never read from a campaign's log: the log
/// is written inside the agent's container.
#[test]
fn a_refusal_written_in_the_campaigns_log_is_never_taken() {
    let line = r#"{"id":"m1","file":"a","line":1,"refused":{"proposed":"x","because":"y"}}"#;
    let parsed = mutants::parse(line);
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].refused, None);
}

// ---------------------------------------------------------------------------
// Security round 1: what push re-checks, and survivors sharing an id.
// ---------------------------------------------------------------------------

fn campaign_of(survivors: Vec<Survivor>, tried: Option<u32>) -> Campaign {
    Campaign {
        stopped: None,
        files: None,
        chain: Default::default(),
        fingerprint: "f".into(),
        head: "h".into(),
        date: "d".into(),
        survivors,
        tried,
    }
}

/// What gate 7 still owes names a survivor whose id and file hold a tab or
/// a newline with each shown as its escape: folded into a space, the tab
/// would name another file and the newline another line.
#[test]
fn a_survivor_named_with_a_tab_or_a_newline_is_owed_under_its_escaped_name() {
    let mut s = one("src/with\ttab.rs:2:5: replace", 2, "replace");
    s.file = "src/with\nnewline.rs".into();
    let owed = mutants::owed(
        &campaign_of(vec![s], None),
        &Default::default(),
        nunki::mission::Rigor::Critical,
        80,
    )
    .expect("one survivor has no outcome");
    assert!(
        owed.contains("src/with\\u{a}newline.rs:2 src/with\\u{9}tab.rs:2:5: replace"),
        "{owed}"
    );
    assert!(!owed.contains('\t') && !owed.contains('\n'), "{owed}");
}

/// Gate 7's rule, as push asks it again: nothing at prototype; at critical
/// every survivor answered, a pending proposal included; at standard the
/// share, judged as critical when the count is missing or cannot be true.
#[test]
fn what_gate_seven_still_owes_follows_its_rule_at_every_rigor() {
    use nunki::mission::Rigor;
    let three = || vec![one("m1", 1, "a"), one("m2", 2, "b"), one("m3", 3, "c")];
    let mut coders = std::collections::BTreeMap::new();
    coders.insert(
        "m1".to_string(),
        Triage::EquivalentProposed {
            why: "only a log line reads it".into(),
        },
    );
    coders.insert(
        "m2".to_string(),
        Triage::Killed {
            test: "two_holds".into(),
        },
    );

    // Critical: m3 is open, and only m3 is named.
    let owed = mutants::owed(
        &campaign_of(three(), Some(10)),
        &coders,
        Rigor::Critical,
        80,
    )
    .expect("m3 has no outcome");
    assert!(owed.contains("1 survivor(s) have no outcome"), "{owed}");
    assert!(owed.contains("src/cells.py:3 m3"), "{owed}");
    assert!(!owed.contains("m1") && !owed.contains("m2"), "{owed}");

    // Prototype owes nothing, whatever is open.
    assert_eq!(
        mutants::owed(
            &campaign_of(three(), Some(10)),
            &coders,
            Rigor::Prototype,
            80
        ),
        None
    );

    // Standard: 9 of 10 clears 80%, 9 of 10 does not clear 95%.
    assert_eq!(
        mutants::owed(
            &campaign_of(three(), Some(10)),
            &coders,
            Rigor::Standard,
            80
        ),
        None
    );
    assert_eq!(
        mutants::owed(
            &campaign_of(three(), Some(10)),
            &coders,
            Rigor::Standard,
            90
        ),
        None,
        "exactly at the threshold passes"
    );
    let owed = mutants::owed(
        &campaign_of(three(), Some(10)),
        &coders,
        Rigor::Standard,
        95,
    )
    .expect("90% is below 95%");
    assert!(owed.contains("9 of 10 tried mutant(s) killed"), "{owed}");
    assert!(owed.contains("threshold of 95%"), "{owed}");
    assert!(owed.contains("src/cells.py:3 m3"), "{owed}");

    // Standard with no count, or a count below the survivors: as critical.
    for tried in [None, Some(2)] {
        let owed = mutants::owed(&campaign_of(three(), tried), &coders, Rigor::Standard, 0)
            .unwrap_or_else(|| panic!("{tried:?} is judged as critical"));
        assert!(owed.contains("1 survivor(s) have no outcome"), "{owed}");
    }
    // Exactly as many tried as survivors is a count, and nothing killed of
    // three is 0%.
    let owed = mutants::owed(
        &campaign_of(three(), Some(3)),
        &std::collections::BTreeMap::new(),
        Rigor::Standard,
        1,
    )
    .expect("0 of 3 is below 1%");
    assert!(owed.contains("0 of 3"), "{owed}");
    // A campaign that tried nothing owes nothing at standard.
    assert_eq!(
        mutants::owed(&campaign_of(vec![], Some(0)), &coders, Rigor::Standard, 80),
        None
    );

    // Everything answered: nothing owed at critical.
    coders.insert(
        "m3".to_string(),
        Triage::Bug {
            test: "three_is_wrong".into(),
        },
    );
    assert_eq!(
        mutants::owed(&campaign_of(three(), None), &coders, Rigor::Critical, 80),
        None
    );
}

/// On the mission folder: no campaign owes nothing, and one with an open
/// survivor says so.
#[test]
fn what_is_owed_is_read_from_the_mission_folder() {
    use nunki::mission::Rigor;
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        mutants::owed_on_file(dir.path(), Rigor::Critical, 80, false).unwrap(),
        None
    );
    ruled_before(dir.path(), vec![one("m1", 1, "a")]);
    assert!(
        mutants::owed_on_file(dir.path(), Rigor::Critical, 80, false)
            .unwrap()
            .unwrap()
            .contains("m1")
    );
    proposes(dir.path(), &[("m1", "only a log line reads it")]);
    assert_eq!(
        mutants::owed_on_file(dir.path(), Rigor::Critical, 80, false).unwrap(),
        None
    );
}

/// The share is compared in whole numbers.
#[test]
fn the_share_is_reached_only_at_or_above_the_threshold() {
    assert!(mutants::share_reached(8, 10, 80));
    assert!(!mutants::share_reached(7, 9, 78), "77.7% is not 78%");
    assert!(mutants::share_reached(0, 0, 80));
}

/// One proposal answers every survivor carrying its id, so the HQ's ruling
/// and its refusal land on every one of them — and lifting a ruling lifts
/// it from all. With the first only, the twin stayed answered by a proposal
/// nobody ruled on, and push let it through.
#[test]
fn ratify_refuse_and_lift_act_on_every_survivor_sharing_the_id() {
    let twins = || vec![one("X", 1, "a"), one("X", 2, "b"), one("Y", 3, "c")];

    let dir = tempfile::tempdir().unwrap();
    ruled_before(dir.path(), twins());
    proposes(dir.path(), &[("X", "only a log line reads it")]);
    mutants::ratify(dir.path(), "X", None).unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    for s in &campaign.survivors[..2] {
        assert_eq!(
            s.outcome,
            Some(Triage::Equivalent {
                why: "only a log line reads it".into(),
                carried_from: None,
            }),
            "{s:?}"
        );
    }
    assert_eq!(campaign.survivors[2].outcome, None, "Y is not X");
    assert!(mutants::awaiting_ruling(dir.path()).unwrap().is_empty());
    assert_eq!(mutants::open(dir.path(), false).unwrap(), vec!["Y"]);

    mutants::lift_equivalent(dir.path(), "X").unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert!(campaign.survivors.iter().all(|s| s.outcome.is_none()));

    let dir = tempfile::tempdir().unwrap();
    ruled_before(dir.path(), twins());
    proposes(dir.path(), &[("X", "only a log line reads it")]);
    mutants::refuse(dir.path(), "X", "the CLI prints it").unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    for s in &campaign.survivors[..2] {
        assert!(s.refused.is_some(), "{s:?}");
    }
    assert_eq!(campaign.survivors[2].refused, None);
    assert_eq!(
        mutants::open(dir.path(), false).unwrap(),
        vec!["X", "X", "Y"]
    );

    // A ruling on an id nobody carries is still refused.
    let err = mutants::rule_equivalent(dir.path(), "Z", "no").unwrap_err();
    assert!(err.to_string().contains("no survivor is called"), "{err}");
    let err = mutants::lift_equivalent(dir.path(), "Z").unwrap_err();
    assert!(err.to_string().contains("no survivor is called"), "{err}");
}

// ---------------------------------------------------------------------------
// HQ review of the pull request.
// ---------------------------------------------------------------------------

fn refused(mut survivor: Survivor, because: &str) -> Survivor {
    survivor.refused = Some(mutants::Refusal {
        proposed: "only a log line reads it".into(),
        because: because.into(),
    });
    survivor
}

/// A refusal survives a new campaign on the same two tiers as a ruling: the
/// same proposal written again on the same mutation after a replay is still
/// no outcome. Where the twin cannot be told apart, nothing is carried.
#[test]
fn a_refusal_follows_its_mutant_to_the_next_campaign_like_a_ruling() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![
            refused(one("m1", 1, "a"), "the CLI prints it"),
            refused(one("old-name", 2, "b"), "a test can see it"),
            refused(one("d1", 3, "dup"), "twice in one file"),
            one("m4", 4, "c"),
        ],
    );
    // A commit above everything; `old-name` is renamed; `dup` now names two
    // survivors, and the new one, `d2`, has no twin of its own id.
    let now = vec![
        one("m1", 11, "a"),
        one("new-name", 12, "b"),
        one("d1", 13, "dup"),
        one("d2", 14, "dup"),
        one("m4", 15, "c"),
    ];
    mutants::record_finished(dir.path(), "new0000", "abc9999", &log_of(&now)).unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    let because = |i: usize| {
        campaign.survivors[i]
            .refused
            .as_ref()
            .map(|r| r.because.as_str())
    };
    assert_eq!(
        because(0),
        Some("the CLI prints it"),
        "same id, file and mutation"
    );
    assert_eq!(
        because(1),
        Some("a test can see it"),
        "one twin by file and mutation"
    );
    assert_eq!(
        because(2),
        Some("twice in one file"),
        "the same id is exact"
    );
    // A refusal is always carried (HQ review 2, C): carrying one too many
    // reopens a survivor; carrying one too few lets a refused proposal count
    // as an outcome again.
    assert_eq!(
        because(3),
        Some("twice in one file"),
        "a refusal on the same file and mutation reaches a new id, ambiguous or not"
    );
    assert_eq!(because(4), None, "never refused, nothing to carry");
    assert!(campaign.survivors.iter().all(|s| s.outcome.is_none()));

    // The same proposal written again: still no outcome, still open.
    proposes(
        dir.path(),
        &[("m1", "only a log line reads it"), ("new-name", "same")],
    );
    assert!(mutants::awaiting_ruling(dir.path()).unwrap().is_empty());
    assert_eq!(
        mutants::open(dir.path(), false).unwrap(),
        vec!["m1", "new-name", "d1", "d2", "m4"]
    );
}

/// A proposal and a refusal never both land: a survivor whose twin was
/// ruled is proposed the ruling, and the refusal list is not read for it.
#[test]
fn a_carried_ruling_is_not_also_carried_a_refusal() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![
            ruled(one("m1", 1, "a"), "same output"),
            refused(one("m2", 2, "a"), "the CLI prints it"),
        ],
    );
    let now = vec![one("m1", 5, "a")];
    mutants::record_finished(dir.path(), "new0000", "abc9999", &log_of(&now)).unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert!(
        matches!(
            campaign.survivors[0].outcome,
            Some(Triage::ProposedByNunki { .. })
        ),
        "{:?}",
        campaign.survivors[0]
    );
    assert_eq!(campaign.survivors[0].refused, None);
}

/// A refusal cannot undo the HQ's own ruling: refusing a survivor that holds
/// one is an error that points at `--lift`, and nothing is written.
#[test]
fn refusing_a_survivor_the_hq_already_ruled_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![ruled(one("X", 1, "a"), "same output"), one("X", 2, "b")],
    );
    proposes(dir.path(), &[("X", "only a log line reads it")]);
    let before = std::fs::read_to_string(dir.path().join(mutants::FILE)).unwrap();
    let err = mutants::refuse(dir.path(), "X", "the CLI prints it").unwrap_err();
    assert!(err.to_string().contains("--lift X"), "{err}");
    assert_eq!(
        std::fs::read_to_string(dir.path().join(mutants::FILE)).unwrap(),
        before
    );
    assert!(mutants::read_triage(dir.path()).unwrap().contains_key("X"));
}

// The project's registry of equivalences: a ruling given on one mission is
// applied to every later campaign while the line it sat on is unchanged.

use nunki::equivalences::{self, Registered};

const LIFTED: &str = "replace one -> u8 with 0";

/// A project whose repository holds `src/lib.rs` as `body`, committed; the
/// mission folders live under its `hq/`.
fn registry_project(dir: &Path, body: &str) -> nunki::project::Project {
    let (project, _) = context(dir);
    write(&project.root, "src/lib.rs", body);
    git(
        &project.root,
        &["commit", "-q", "-am", "the code under test"],
    );
    project
}

/// Commit `body` as `src/lib.rs` and say which commit holds it.
fn commit_lib(project: &nunki::project::Project, body: &str) -> String {
    write(&project.root, "src/lib.rs", body);
    git(&project.root, &["commit", "-q", "-am", "change"]);
    git(&project.root, &["rev-parse", "HEAD"])
}

fn mission_dir(project: &nunki::project::Project, id: &str) -> PathBuf {
    let dir = nunki::mission::dir::Paths::of(&project.hq_root, id).dir;
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The survivor a campaign names on `line` of `src/lib.rs`.
fn on_lib(line: u32) -> Survivor {
    Survivor {
        found_on: None,
        id: format!("src/lib.rs:{line}:5: {LIFTED}"),
        file: "src/lib.rs".into(),
        line,
        end_line: None,
        description: LIFTED.into(),
        outcome: None,
        refused: None,
    }
}

/// A campaign of mission `id` on the repository's `HEAD`, read back the way
/// a finished campaign is.
fn campaign_on(
    project: &nunki::project::Project,
    id: &str,
    survivors: &[Survivor],
) -> (Campaign, mutants::Recorded) {
    let dir = mission_dir(project, id);
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    let recorded = mutants::record_finished_with_registry(
        &dir,
        &project.hq_root,
        &project.root,
        &format!("fp-{head}"),
        &head,
        &log_of(survivors),
        &mutants::Chain::default(),
    )
    .unwrap();
    (mutants::read(&dir).unwrap().unwrap(), recorded)
}

const BODY: &str = "pub fn one() -> u8 {\n    1\n}\n";
const MOVED: &str = "pub fn zero() -> u8 {\n    0\n}\n\npub fn one() -> u8 {\n    1\n}\n";

/// Mission A's campaign, and the HQ's ruling on its one survivor.
fn ruled_on_a(project: &nunki::project::Project) -> String {
    let (campaign, _) = campaign_on(project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let registered =
        nunki::findings::rule_equivalent(project, "a", &id, "nothing reads the value").unwrap();
    assert_eq!(registered, Registered::Done(1));
    id
}

#[test]
fn a_mutant_ruled_on_one_mission_is_not_asked_again_on_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let head_a = git(&project.root, &["rev-parse", "HEAD"]);
    ruled_on_a(&project);

    // The entry: the mutation, the line's digest, the ruling and its origin.
    let registry = equivalences::read(&project.hq_root).unwrap();
    assert_eq!(registry.entries.len(), 1);
    let entry = &registry.entries[0];
    assert_eq!(entry.file, "src/lib.rs");
    assert_eq!(entry.description, LIFTED);
    assert_eq!(entry.line, equivalences::line_digest("1"));
    assert_eq!(entry.why, "nothing reads the value");
    assert_eq!(entry.mission, "a");
    assert_eq!(entry.commit, head_a);
    assert!(!entry.by.is_empty() && !entry.date.is_empty());

    // Mission B: another branch, the same line, the same mutation.
    git(&project.root, &["checkout", "-q", "-b", "mission/b"]);
    commit_lib(&project, &format!("{BODY}// unrelated\n"));
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 1);
    assert_eq!(recorded.registry_unread, None);
    // A proposal of the HQ's own ruling, never the ruling (HQ review 2).
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            why: "nothing reads the value".into(),
            from: mutants::ProposedFrom::Registry {
                mission: "a".into(),
                commit: head_a.clone(),
                date: entry.date.clone(),
            },
        })
    );
    let b = mission_dir(&project, "b");
    assert!(
        mutants::open(&b, false).unwrap().is_empty(),
        "B's coder is not asked again"
    );
    let waiting = mutants::awaiting_ruling(&b).unwrap();
    assert_eq!(waiting.len(), 1, "the HQ is, in one word");
    let status = mutants::proposals_await(&waiting).unwrap();
    assert!(status.contains("1 from the registry"), "{status}");
    assert!(waiting[0].source().contains("ruled on mission a"));
}

#[test]
fn a_line_that_only_moved_still_matches() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    // Code added above it: the line is now the sixth.
    commit_lib(&project, MOVED);
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(6)]);
    assert_eq!(recorded.from_registry, 1);
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Registry { .. },
            ..
        })
    ));
}

#[test]
fn after_its_line_changes_the_same_mutation_is_open_again() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    // The same mutation, on a line whose content changed.
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None);
    assert_eq!(
        mutants::open(&mission_dir(&project, "b"), false)
            .unwrap()
            .len(),
        1,
        "the ruling was about other code"
    );
    assert!(
        mutants::awaiting_ruling(&mission_dir(&project, "b"))
            .unwrap()
            .is_empty()
    );

    // Whitespace at both ends is not content: a re-indented line still
    // matches.
    commit_lib(&project, "pub fn one() -> u8 {\n\t\t1  \n}\n");
    let (_, recorded) = campaign_on(&project, "c", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 1);
}

#[test]
fn a_line_that_cannot_be_read_matches_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    // Out of range, and line zero.
    assert_eq!(
        equivalences::digest_at(&project.root, &head, "src/lib.rs", 99),
        None
    );
    assert_eq!(
        equivalences::digest_at(&project.root, &head, "src/lib.rs", 0),
        None
    );
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(99)]);
    assert_eq!(campaign.survivors[0].outcome, None);

    // The file gone.
    git(&project.root, &["rm", "-q", "src/lib.rs"]);
    git(&project.root, &["commit", "-q", "-m", "gone"]);
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    assert_eq!(
        equivalences::digest_at(&project.root, &head, "src/lib.rs", 2),
        None
    );
    let (campaign, _) = campaign_on(&project, "c", &[on_lib(2)]);
    assert_eq!(campaign.survivors[0].outcome, None);
    // And a commit the repository does not hold.
    assert_eq!(
        equivalences::digest_at(&project.root, "0123456789abcdef", "src/lib.rs", 2),
        None
    );
}

#[test]
fn two_same_mutations_in_the_file_apply_nothing_on_either_side() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);

    // The campaign's side: the same mutation twice in the file.
    commit_lib(
        &project,
        "pub fn one() -> u8 {\n    1\n}\npub fn uno() -> u8 {\n    1\n}\n",
    );
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2), on_lib(5)]);
    assert_eq!(recorded.from_registry, 0);
    assert!(campaign.survivors.iter().all(|s| s.outcome.is_none()));

    // The registry's side: two entries on the same file and description.
    let mut registry = equivalences::read(&project.hq_root).unwrap();
    let mut twin = registry.entries[0].clone();
    twin.line = equivalences::line_digest("2");
    twin.mission = "z".into();
    registry.entries.push(twin);
    equivalences::write(&project.hq_root, &registry).unwrap();
    commit_lib(&project, BODY);
    let (campaign, recorded) = campaign_on(&project, "c", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None);

    // And with one of them gone, the other applies again: it was the
    // ambiguity, not the entry, that held it back.
    registry.entries.pop();
    equivalences::write(&project.hq_root, &registry).unwrap();
    let (_, recorded) = campaign_on(&project, "d", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 1);
}

#[test]
fn lifting_on_a_later_mission_takes_the_ruling_out_and_the_next_is_asked_again() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();

    let registered = nunki::findings::lift_equivalent(&project, "b", &id).unwrap();
    assert_eq!(registered, Registered::Done(1));
    assert!(
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .is_empty()
    );
    let b = mission_dir(&project, "b");
    assert_eq!(
        mutants::open(&b, false).unwrap(),
        vec![id.clone()],
        "B needs an outcome"
    );

    let (campaign, recorded) = campaign_on(&project, "c", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None, "C is asked again");
}

#[test]
fn lifting_on_the_mission_that_ruled_takes_the_ruling_out_too() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    // Carried once inside mission A onto a line whose content has changed
    // since: the entry is found by where the ruling was given, not by the
    // line as it stands.
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    // Its code changed under the same id: proposed, not carried (HQ review
    // 3, item 4).
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { .. },
            ..
        })
    ));

    let registered = nunki::findings::lift_equivalent(&project, "a", &id).unwrap();
    assert_eq!(registered, Registered::Done(1));
    assert!(
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .is_empty()
    );
}

/// A ruling lifted is a ruling on the mutation of that code: an entry on
/// the same line, whoever entered it since, goes with it.
#[test]
fn lifting_takes_out_an_entry_on_the_same_line_given_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let id_b = campaign.survivors[0].id.clone();
    nunki::findings::rule_equivalent(&project, "b", &id_b, "ruled again on b").unwrap();
    assert_eq!(
        equivalences::read(&project.hq_root).unwrap().entries[0].mission,
        "b"
    );

    let registered = nunki::findings::lift_equivalent(&project, "a", &id).unwrap();
    assert_eq!(registered, Registered::Done(1));
    assert!(
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .is_empty()
    );
}

#[test]
fn a_ruling_from_the_registry_is_not_carried_and_is_asked_of_the_registry_again() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    campaign_on(&project, "b", &[on_lib(2)]);
    // The registry no longer holds it — removed by hand, say: the next
    // campaign of B does not keep it on the strength of the last one.
    equivalences::write(&project.hq_root, &equivalences::Registry::default()).unwrap();
    commit_lib(&project, MOVED);
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(6)]);
    assert_eq!(campaign.survivors[0].outcome, None);
}

#[test]
fn a_proposal_and_a_refusal_never_reach_the_registry() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let a = mission_dir(&project, "a");

    proposes(&a, &[(&id, "nothing reads the value")]);
    assert!(!equivalences::path(&project.hq_root).exists());
    nunki::findings::refuse_proposal(&project, "a", &id, "the value is returned").unwrap();
    assert!(!equivalences::path(&project.hq_root).exists());

    // And a survivor refused on this mission is not answered by the
    // registry either: the HQ said no to it here.
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let id_b = campaign.survivors[0].id.clone();
    nunki::findings::rule_equivalent(&project, "b", &id_b, "nothing reads the value").unwrap();
    let (campaign, recorded) = campaign_on(&project, "a", &[on_lib(2)]);
    assert!(campaign.survivors[0].refused.is_some());
    assert_eq!(campaign.survivors[0].outcome, None);
    assert_eq!(recorded.from_registry, 0);

    // A ratified proposal is a ruling, and is entered.
    equivalences::write(&project.hq_root, &equivalences::Registry::default()).unwrap();
    let (campaign, _) = campaign_on(&project, "c", &[on_lib(2)]);
    let c = mission_dir(&project, "c");
    let id_c = campaign.survivors[0].id.clone();
    assert_eq!(campaign.survivors[0].outcome, None);
    proposes(&c, &[(&id_c, "nothing reads the value")]);
    let (_, registered) = nunki::findings::ratify_proposal(&project, "c", &id_c, None).unwrap();
    assert_eq!(registered, Registered::Done(1));
    assert_eq!(
        equivalences::read(&project.hq_root).unwrap().entries[0].mission,
        "c"
    );
}

#[test]
fn an_unreadable_registry_applies_nothing_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let file = equivalences::path(&project.hq_root);
    std::fs::write(&file, "{ this is not a registry").unwrap();

    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(campaign.survivors[0].outcome, None);
    assert_eq!(recorded.from_registry, 0);
    let why = recorded.registry_unread.expect("it is reported");
    assert!(why.contains("equivalences.json"), "{why}");
    let followup =
        std::fs::read_to_string(nunki::mission::dir::Paths::of(&project.hq_root, "b").followup)
            .unwrap();
    assert!(
        followup.contains("the registry of equivalences could not be read"),
        "{followup}"
    );

    // A ruling given meanwhile stands on its mission, says the registry was
    // left alone, and does not write over the file it could not read.
    let id = campaign.survivors[0].id.clone();
    match nunki::findings::rule_equivalent(&project, "b", &id, "still").unwrap() {
        Registered::Not(why) => assert!(why.contains("equivalences.json"), "{why}"),
        other => panic!("an unreadable registry was written: {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "{ this is not a registry"
    );
    assert!(
        mutants::open(&mission_dir(&project, "b"), false)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn with_no_registry_a_campaign_is_recorded_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, recorded) = campaign_on(&project, "a", &[on_lib(2)]);
    assert_eq!(
        recorded,
        mutants::Recorded {
            survivors: 1,
            from_registry: 0,
            registry_unread: None,
        }
    );
    assert_eq!(campaign.survivors[0].outcome, None);
    assert!(!equivalences::path(&project.hq_root).exists());
    assert!(
        !nunki::mission::dir::Paths::of(&project.hq_root, "a")
            .followup
            .exists(),
        "nothing to report"
    );
}

/// The digest is the one the campaign fingerprint uses — git's blob id —
/// of the line with its ends trimmed, so a human can check an entry with
/// one command.
#[test]
fn the_line_digest_is_gits_blob_id_of_the_trimmed_line() {
    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    let by_git = |text: &str| {
        let mut child = Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["hash-object", "--stdin"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout)
            .unwrap()
            .trim()
            .to_string()
    };
    assert_eq!(
        equivalences::line_digest("    return a > b;  "),
        by_git("return a > b;")
    );
    assert_eq!(equivalences::line_digest(""), by_git(""));
    assert_ne!(
        equivalences::line_digest("return a > b;"),
        equivalences::line_digest("return a >= b;")
    );
}

#[test]
fn the_registry_listing_says_whether_each_line_still_stands() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let registry = equivalences::read(&project.hq_root).unwrap();
    let listing = equivalences::listing(&registry, &project.root);
    assert!(listing.contains("src/lib.rs"), "{listing}");
    assert!(listing.contains(LIFTED), "{listing}");
    assert!(listing.contains("nothing reads the value"), "{listing}");
    assert!(listing.contains("mission a"), "{listing}");
    assert!(listing.contains("its code stands at HEAD"), "{listing}");

    commit_lib(&project, MOVED);
    assert_eq!(
        equivalences::standing(&project.root, &registry.entries[0]),
        equivalences::Standing::Stands,
        "a line that moved still stands"
    );
    commit_lib(&project, "pub fn one() -> u8 {\n    2\n}\n");
    assert!(
        equivalences::listing(&registry, &project.root).contains("its code has changed"),
        "the line changed"
    );
    git(&project.root, &["rm", "-q", "src/lib.rs"]);
    git(&project.root, &["commit", "-q", "-m", "gone"]);
    assert_eq!(
        equivalences::standing(&project.root, &registry.entries[0]),
        equivalences::Standing::Gone
    );
    assert!(
        equivalences::listing(&equivalences::Registry::default(), &project.root)
            .contains("holds no ruling")
    );
}

/// What the registry gives is a proposal, `nunki`'s and never the coder's to
/// write: the HQ refuses it like any other, and the survivor is open again
/// with the refusal on it (HQ review 2).
#[test]
fn a_proposal_from_the_registry_is_refused_like_any_proposal() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let outcome = campaign.survivors[0].outcome.clone().unwrap();
    assert!(!outcome.is_the_coders_to_give());
    assert!(!outcome.is_a_ruling());
    assert_eq!(outcome.kind(), "proposed_by_nunki");
    assert_eq!(outcome.test(), None);

    let b = mission_dir(&project, "b");
    let refusal = mutants::refuse(&b, &id, "it is printed").unwrap();
    assert_eq!(refusal.proposed, "nothing reads the value");
    let campaign = mutants::read(&b).unwrap().unwrap();
    assert_eq!(campaign.survivors[0].outcome, None);
    assert_eq!(mutants::open(&b, false).unwrap(), vec![id.clone()]);
    // And the next campaign of B neither proposes it again nor drops the
    // refusal.
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(campaign.survivors[0].outcome, None);
    assert!(campaign.survivors[0].refused.is_some());
}

/// Ruling again on the same mutation replaces the entry rather than adding
/// a second one, which would make every later match ambiguous.
#[test]
fn a_mutation_ruled_again_replaces_its_entry() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    nunki::findings::rule_equivalent(&project, "b", &id, "still nothing reads it").unwrap();
    let registry = equivalences::read(&project.hq_root).unwrap();
    assert_eq!(registry.entries.len(), 1);
    assert_eq!(registry.entries[0].mission, "b");
    assert_eq!(registry.entries[0].line, equivalences::line_digest("1 + 0"));
}

/// Only a mission that has not started is ruled on without its slot's
/// lock. A state that cannot be read is not that: the lock it would name is
/// unknown, and a run or a read-back may be writing the same files, so every
/// ruling is refused and nothing is written.
#[test]
fn a_ruling_against_an_unreadable_state_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let a = mission_dir(&project, "a");
    proposes(&a, &[(&id, "nothing reads the value")]);
    let before = std::fs::read_to_string(a.join(mutants::FILE)).unwrap();

    let states = project.hq_root.join("state").join("missions");
    std::fs::create_dir_all(&states).unwrap();
    std::fs::write(states.join("a.json"), "{ not a state").unwrap();

    let refused = |what: &str, err: nunki::findings::FindingsError| {
        let said = err.to_string();
        assert!(said.contains("a.json"), "{what}: {said}");
    };
    refused(
        "--equivalent",
        nunki::findings::rule_equivalent(&project, "a", &id, "nothing reads it").unwrap_err(),
    );
    refused(
        "--ratify",
        nunki::findings::ratify_proposal(&project, "a", &id, None).unwrap_err(),
    );
    refused(
        "--refuse",
        nunki::findings::refuse_proposal(&project, "a", &id, "it is returned").unwrap_err(),
    );
    refused(
        "--lift",
        nunki::findings::lift_equivalent(&project, "a", &id).unwrap_err(),
    );
    assert_eq!(
        std::fs::read_to_string(a.join(mutants::FILE)).unwrap(),
        before,
        "no ruling was written"
    );
    assert!(!equivalences::path(&project.hq_root).exists());
    assert_eq!(
        mutants::read_triage(&a).unwrap().len(),
        1,
        "the proposal stands"
    );

    // The same mission with no state at all has not started, and is ruled
    // on as before.
    std::fs::remove_file(states.join("a.json")).unwrap();
    nunki::findings::rule_equivalent(&project, "a", &id, "nothing reads it").unwrap();
}

/// m1 was ruled equivalent and m2's proposal refused, the same mutation in
/// the same file. The new campaign holds only m2: it is m2 by its id, so it
/// keeps its refusal — and the ruling given on m1 is never carried onto it,
/// though among the ruled survivors alone the pair looked unique.
#[test]
fn a_ruling_on_one_of_two_same_mutations_never_lands_on_the_refused_one() {
    let dir = tempfile::tempdir().unwrap();
    let refusal = mutants::Refusal {
        proposed: "the format is never read".into(),
        because: "it is printed".into(),
    };
    let mut m2 = one("m2", 12, F_TO_UPPER);
    m2.refused = Some(refusal.clone());
    ruled_before(
        dir.path(),
        vec![ruled(one("m1", 7, F_TO_UPPER), "the cell is empty"), m2],
    );
    mutants::record_finished(
        dir.path(),
        "new0000",
        "abc9999",
        &log_of(&[one("m2", 14, F_TO_UPPER)]),
    )
    .unwrap();
    let now = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(now.survivors.len(), 1);
    assert_eq!(now.survivors[0].outcome, None, "m1's ruling is not m2's");
    assert_eq!(now.survivors[0].refused, Some(refusal));
}

/// The mirror: m2 was merely killed before — nothing on it in the HQ's
/// file. The new campaign holds only m2, and m1's ruling still does not
/// land on it: the pair named two survivors of the previous campaign.
#[test]
fn a_ruling_on_one_of_two_same_mutations_never_lands_on_the_killed_one() {
    let dir = tempfile::tempdir().unwrap();
    ruled_before(
        dir.path(),
        vec![
            ruled(one("m1", 7, F_TO_UPPER), "the cell is empty"),
            one("m2", 12, F_TO_UPPER),
        ],
    );
    // m2 under its own id, then under a new one: neither tier speaks for it.
    for id in ["m2", "m9"] {
        mutants::record_finished(
            dir.path(),
            "new0000",
            "abc9999",
            &log_of(&[one(id, 14, F_TO_UPPER)]),
        )
        .unwrap();
        let now = mutants::read(dir.path()).unwrap().unwrap();
        assert_eq!(now.survivors[0].outcome, None, "{id}");
        assert_eq!(now.survivors[0].refused, None, "{id}");
        // Back to the campaign the ruling was given on, for the next id.
        ruled_before(
            dir.path(),
            vec![
                ruled(one("m1", 7, F_TO_UPPER), "the cell is empty"),
                one("m2", 12, F_TO_UPPER),
            ],
        );
    }
}

/// The slot's repository is written by the coder's container. A replace
/// ref that hands back the ruled file for a changed one must change
/// nothing: the line reads as changed, the survivor stays open, and the
/// listing says the line has changed (security round 1, MEDIUM).
#[test]
fn a_replace_ref_cannot_make_a_changed_line_read_as_the_ruled_one() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let ruled_blob = git(&project.root, &["rev-parse", "HEAD:src/lib.rs"]);
    ruled_on_a(&project);
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let changed_blob = git(&project.root, &["rev-parse", "HEAD:src/lib.rs"]);
    git(&project.root, &["replace", &changed_blob, &ruled_blob]);
    // The forgery holds for git as it is configured: it is what a reader
    // that trusts the repository would see.
    assert_eq!(
        git(&project.root, &["show", "HEAD:src/lib.rs"]),
        BODY.trim()
    );

    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None);
    let entry = &equivalences::read(&project.hq_root).unwrap().entries[0];
    assert_eq!(
        equivalences::standing(&project.root, entry),
        equivalences::Standing::Changed
    );
    // A replaced commit reads as itself too.
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    let first = git(&project.root, &["rev-parse", "HEAD~1"]);
    git(&project.root, &["replace", "-f", &head, &first]);
    assert_eq!(
        equivalences::digest_at(&project.root, &head, "src/lib.rs", 2),
        Some(equivalences::line_digest("1 + 0"))
    );
}

/// The objects git hands back are hashed and compared with the id they
/// were asked by: a loose object rewritten on disk to hold the ruled
/// content is not read as it, and matches nothing.
#[test]
fn an_object_rewritten_on_disk_is_not_read_as_what_it_was_made_to_say() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let ruled_blob = git(&project.root, &["rev-parse", "HEAD:src/lib.rs"]);
    ruled_on_a(&project);
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let changed_blob = git(&project.root, &["rev-parse", "HEAD:src/lib.rs"]);
    let loose = |oid: &str| {
        project
            .root
            .join(".git/objects")
            .join(&oid[..2])
            .join(&oid[2..])
    };
    let forged = loose(&changed_blob);
    let mut perms = std::fs::metadata(&forged).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(&forged, perms).unwrap();
    std::fs::copy(loose(&ruled_blob), &forged).unwrap();
    // git itself hands back the forged content without a word.
    assert_eq!(
        git(&project.root, &["cat-file", "blob", &changed_blob]),
        BODY.trim()
    );

    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None);
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    assert_eq!(
        equivalences::source_at(&project.root, &head, "src/lib.rs"),
        None
    );
}

/// The line reader walks the trees itself: it finds a file among several
/// entries, at any depth, executable or not, in a SHA-1 or a SHA-256
/// repository — and reads nothing for a directory asked as a file, a file
/// asked as a directory, or a name that is not there.
#[test]
fn the_source_is_read_through_every_tree_on_its_path() {
    for format in ["sha1", "sha256"] {
        let dir = tempfile::tempdir().unwrap();
        let tree = dir.path().join("tree");
        std::fs::create_dir_all(&tree).unwrap();
        git(&tree, &["init", "-q", "--object-format", format]);
        write(&tree, "README.md", "read me\n");
        write(&tree, "src/a.rs", "pub fn a() {}\n");
        write(&tree, "src/lib.rs", "first\nsecond\n");
        write(&tree, "src/deep/z.rs", "deep\n");
        write(&tree, "tool.sh", "#!/bin/sh\necho tool\n");
        git(&tree, &["add", "-A"]);
        git(&tree, &["update-index", "--chmod=+x", "tool.sh"]);
        git(&tree, &["commit", "-q", "-m", "files"]);
        let head = git(&tree, &["rev-parse", "HEAD"]);
        let read = |file: &str| equivalences::source_at(&tree, &head, file);

        assert_eq!(read("README.md").as_deref(), Some("read me\n"), "{format}");
        assert_eq!(
            read("src/a.rs").as_deref(),
            Some("pub fn a() {}\n"),
            "{format}"
        );
        assert_eq!(
            read("src/lib.rs").as_deref(),
            Some("first\nsecond\n"),
            "{format}"
        );
        assert_eq!(read("src/deep/z.rs").as_deref(), Some("deep\n"), "{format}");
        assert_eq!(
            read("tool.sh").as_deref(),
            Some("#!/bin/sh\necho tool\n"),
            "{format}"
        );
        assert_eq!(read("src"), None, "a directory is not a file: {format}");
        assert_eq!(read("README.md/x"), None, "{format}");
        assert_eq!(read("src/b.rs"), None, "{format}");
        assert_eq!(read("src/lib.rs/"), None, "{format}");
        assert_eq!(
            equivalences::source_at(&tree, "HEAD", "src/lib.rs").as_deref(),
            Some("first\nsecond\n"),
            "HEAD resolves: {format}"
        );
        assert_eq!(
            equivalences::source_at(&tree, "--all", "src/lib.rs"),
            None,
            "{format}"
        );
        assert_eq!(
            equivalences::digest_at(&tree, &head, "src/lib.rs", 2),
            Some(equivalences::line_digest("second")),
            "{format}"
        );
    }
}

// The survivors of the 17:51Z campaign on 4023dc8, each answered by a test.

/// A registry that is there and cannot be read — here a directory where
/// the file should be — is an error, never an empty registry: only a file
/// that does not exist means the project never ruled.
#[test]
fn a_registry_that_cannot_be_opened_is_not_an_empty_one() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(equivalences::path(dir.path())).unwrap();
    let err = equivalences::read(dir.path()).unwrap_err();
    assert!(err.to_string().contains("equivalences.json"), "{err}");
    std::fs::remove_dir(equivalences::path(dir.path())).unwrap();
    assert_eq!(
        equivalences::read(dir.path()).unwrap(),
        equivalences::Registry::default()
    );
}

/// A ruling is about its own mutation: another mutation on the same line —
/// the same digest — gets nothing from it, and does not stop it applying to
/// its own.
#[test]
fn a_ruling_applies_only_to_its_own_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let mut other = on_lib(2);
    other.id = "src/lib.rs:2:5: replace one -> u8 with 1".into();
    other.description = "replace one -> u8 with 1".into();
    let mut elsewhere = on_lib(2);
    elsewhere.file = "src/other.rs".into();
    elsewhere.id = format!("src/other.rs:2:5: {LIFTED}");
    let (campaign, recorded) = campaign_on(&project, "b", &[other, on_lib(2), elsewhere]);
    assert_eq!(recorded.from_registry, 1);
    assert_eq!(campaign.survivors[0].outcome, None, "another mutation");
    assert!(matches!(
        campaign.survivors[1].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Registry { .. },
            ..
        })
    ));
    assert_eq!(campaign.survivors[2].outcome, None, "another file");
}

/// What a verb says when the registry was left as it was — and says
/// nothing when it was changed.
#[test]
fn a_registry_left_as_it_was_says_why_and_a_changed_one_says_nothing() {
    assert_eq!(Registered::Done(0).warning(), None);
    assert_eq!(Registered::Done(2).warning(), None);
    assert_eq!(
        Registered::Not("the lock is held".into()).warning(),
        Some("the lock is held".to_string())
    );
}

/// Two mutations of one file ruled on one mission are two entries, and
/// lifting one leaves the other — whatever they share: the file, the
/// mission and commit, the line.
#[test]
fn two_mutations_of_one_file_are_entered_and_lifted_apart() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let mut other = on_lib(2);
    other.id = "src/lib.rs:2:5: replace one -> u8 with 1".into();
    other.description = "replace one -> u8 with 1".into();
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2), other]);
    let (first, second) = (
        campaign.survivors[0].id.clone(),
        campaign.survivors[1].id.clone(),
    );
    for id in [&first, &second] {
        assert_eq!(
            nunki::findings::rule_equivalent(&project, "a", id, "nothing reads it").unwrap(),
            Registered::Done(1)
        );
    }
    assert_eq!(
        equivalences::read(&project.hq_root).unwrap().entries.len(),
        2
    );

    assert_eq!(
        nunki::findings::lift_equivalent(&project, "a", &first).unwrap(),
        Registered::Done(1)
    );
    let left = equivalences::read(&project.hq_root).unwrap().entries;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].description, "replace one -> u8 with 1");
}

/// An entry on the same mutation from the same mission, but given on
/// another commit about another line, is not the ruling being lifted.
#[test]
fn a_lift_leaves_an_entry_given_on_another_commit_about_another_line() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let mut registry = equivalences::read(&project.hq_root).unwrap();
    let mut other = registry.entries[0].clone();
    other.commit = "0123456789abcdef0123456789abcdef01234567".into();
    other.line = equivalences::line_digest("2");
    registry.entries.push(other.clone());
    equivalences::write(&project.hq_root, &registry).unwrap();

    assert_eq!(
        nunki::findings::lift_equivalent(&project, "a", &id).unwrap(),
        Registered::Done(1)
    );
    assert_eq!(
        equivalences::read(&project.hq_root).unwrap().entries,
        vec![other]
    );
}

/// The listing names the commit a ruling was given on by its first twelve
/// characters, and the entry names who ruled as the HQ's verbs know them.
#[test]
fn an_entry_names_who_ruled_and_the_listing_names_its_commit() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    ruled_on_a(&project);
    let registry = equivalences::read(&project.hq_root).unwrap();
    assert_eq!(
        registry.entries[0].by,
        nunki::human::me(&project.nunki_home(), Some(&project.root)).addressed()
    );
    let listing = equivalences::listing(&registry, &project.root);
    assert!(
        listing.contains(&format!("on mission a at {},", &head[..12])),
        "{listing}"
    );
}

/// Only the HQ's two rulings are rulings; the outcomes that rest on a test,
/// and the coder's proposal, are not.
#[test]
fn only_the_hqs_rulings_are_rulings() {
    for (outcome, ruling) in [
        (
            Triage::Equivalent {
                why: "w".into(),
                carried_from: None,
            },
            true,
        ),
        // What `nunki` proposes from a ruling it matched is not one (HQ
        // review 2), nor what an older file called a registry ruling.
        (
            Triage::ProposedByNunki {
                why: "w".into(),
                from: mutants::ProposedFrom::Carried { commit: "c".into() },
            },
            false,
        ),
        (
            Triage::EquivalentRegistered {
                why: "w".into(),
                mission: "a".into(),
                commit: "c".into(),
            },
            false,
        ),
        (Triage::Killed { test: "t".into() }, false),
        (Triage::Bug { test: "t".into() }, false),
        (Triage::EquivalentProposed { why: "w".into() }, false),
    ] {
        assert_eq!(outcome.is_a_ruling(), ruling, "{outcome:?}");
    }
}

// HQ review of the pull request: the registry never puts a ruling on a
// mutant the HQ did not rule on.

const TWICE: &str = "pub fn one() -> u8 {\n    1\n}\npub fn uno() -> u8 {\n    1\n}\n";

/// A survivor of `src/lib.rs` on lines `line` to `end`, mutated by `what`.
fn spanning(line: u32, end: u32, what: &str) -> Survivor {
    Survivor {
        found_on: None,
        id: format!("src/lib.rs:{line}:5: {what}"),
        file: "src/lib.rs".into(),
        line,
        end_line: Some(end),
        description: what.into(),
        outcome: None,
        refused: None,
    }
}

/// The same text on two lines, the same mutation on both, ruled on the one
/// the campaign kept: the registry cannot tell which was ruled, so nothing
/// is entered — and the other is answered neither by the same mission's
/// next campaign nor by another mission (class rule, b).
#[test]
fn the_same_text_on_two_lines_ruled_on_one_never_answers_the_other() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWICE);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let ruled = campaign.survivors[0].id.clone();
    match nunki::findings::rule_equivalent(&project, "a", &ruled, "nothing reads it").unwrap() {
        Registered::Not(why) => {
            assert!(why.contains("occurs 2 times"), "{why}");
            assert!(why.contains("this mission only"), "{why}");
        }
        other => panic!("entered code that occurs twice: {other:?}"),
    }
    assert!(!equivalences::path(&project.hq_root).exists());

    // The same mission, next campaign: only the other line survives, under
    // its own id. The looser tier of carry does not hand it the ruling.
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(5)]);
    assert_eq!(campaign.survivors[0].outcome, None, "the same mission");
    // Another mission.
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(5)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None, "another mission");
}

/// A registry entry on code that occurs once when it was ruled applies to
/// nothing in a campaign where that code occurs twice.
#[test]
fn an_entry_applies_to_nothing_where_its_code_occurs_twice() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    commit_lib(&project, TWICE);
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None);
    let entry = &equivalences::read(&project.hq_root).unwrap().entries[0];
    assert_eq!(
        equivalences::standing(&project.root, entry),
        equivalences::Standing::Repeated(2)
    );
}

/// A ruling on a function body replaced whole is about every line of it:
/// one of its later lines changed, and the survivor is open again — the
/// first line alone would still have matched (class rule, a).
#[test]
fn a_body_replacement_whose_later_lines_change_is_open_again() {
    const LONG: &str = "pub fn body(x: u8) -> u8 {\n    let y = x + 1;\n    y * 2\n}\n";
    const WHOLE: &str = "replace body -> u8 with 0";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), LONG);
    let (campaign, _) = campaign_on(&project, "a", &[spanning(2, 3, WHOLE)]);
    let id = campaign.survivors[0].id.clone();
    assert_eq!(
        nunki::findings::rule_equivalent(&project, "a", &id, "the value is discarded").unwrap(),
        Registered::Done(1)
    );
    let entry = &equivalences::read(&project.hq_root).unwrap().entries[0];
    assert_eq!(entry.lines, 2);
    assert_eq!(
        entry.line,
        equivalences::span_digest(&["let y = x + 1;", "y * 2"])
    );

    // Unchanged, moved: applied.
    commit_lib(&project, &format!("// a comment\n{LONG}"));
    let (campaign, _) = campaign_on(&project, "b", &[spanning(3, 4, WHOLE)]);
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Registry { .. },
            ..
        })
    ));
    // Its second line changed: open again.
    commit_lib(
        &project,
        "pub fn body(x: u8) -> u8 {\n    let y = x + 1;\n    y * 3\n}\n",
    );
    let (campaign, recorded) = campaign_on(&project, "c", &[spanning(2, 3, WHOLE)]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None);
    // And a span nobody knows is tied to nothing.
    let mut unknown = spanning(2, 3, WHOLE);
    unknown.end_line = Some(0);
    assert_eq!(unknown.span(), None);
    commit_lib(&project, LONG);
    let (campaign, _) = campaign_on(&project, "d", &[unknown]);
    assert_eq!(campaign.survivors[0].outcome, None);
}

/// A campaign that holds two survivors on one file and description cannot
/// say which one a ruling is about, even when their code differs: nothing
/// is entered (class rule, c).
#[test]
fn a_ruling_given_beside_a_twin_survivor_is_not_entered() {
    const TWO: &str = "pub fn one() -> u8 {\n    1\n}\npub fn two() -> u8 {\n    2\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWO);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2), on_lib(5)]);
    let id = campaign.survivors[0].id.clone();
    match nunki::findings::rule_equivalent(&project, "a", &id, "nothing reads it").unwrap() {
        Registered::Not(why) => assert!(why.contains("2 survivors"), "{why}"),
        other => panic!("entered beside a twin: {other:?}"),
    }
    assert!(!equivalences::path(&project.hq_root).exists());
    // The ruling stands on the mission.
    assert!(matches!(
        mutants::read(&mission_dir(&project, "a"))
            .unwrap()
            .unwrap()
            .survivors[0]
            .outcome,
        Some(Triage::Equivalent { .. })
    ));
}

/// m1 ruled, m2's proposal refused, the same mutation in the same file; the
/// new campaign holds only m2, renamed. Neither tier, nor the registry, may
/// hand it m1's ruling (HQ review, item 6).
#[test]
fn m1_ruled_m2_refused_and_m2_renamed_gets_no_equivalence() {
    const TWO: &str = "pub fn one() -> u8 {\n    1\n}\npub fn two() -> u8 {\n    2\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWO);
    let mut m1 = on_lib(2);
    m1.id = "m1".into();
    let mut m2 = on_lib(5);
    m2.id = "m2".into();
    campaign_on(&project, "a", &[m1, m2]);
    let a = mission_dir(&project, "a");
    nunki::findings::rule_equivalent(&project, "a", "m1", "nothing reads it").unwrap();
    proposes(&a, &[("m2", "nothing reads it either")]);
    nunki::findings::refuse_proposal(&project, "a", "m2", "it is returned").unwrap();

    let mut renamed = on_lib(5);
    renamed.id = "m2-renamed".into();
    let (campaign, recorded) = campaign_on(&project, "a", &[renamed.clone()]);
    assert_eq!(recorded.from_registry, 0);
    assert_eq!(campaign.survivors[0].outcome, None, "no equivalence");
    let (campaign, _) = campaign_on(&project, "b", &[renamed]);
    assert_eq!(
        campaign.survivors[0].outcome, None,
        "nor on another mission"
    );
}

/// A tree object git itself would never write — an entry named twice, or
/// entries out of git's order — is read as nothing, at every tree on the
/// path. A forged commit can list `lib.rs` twice: `git show` reads the
/// first, a checkout writes the last (HQ review, item 2).
#[test]
fn a_tree_naming_an_entry_twice_or_out_of_order_is_read_as_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    let hash = |kind: &str, body: &[u8]| {
        use std::io::Write;
        let mut child = Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["hash-object", "-t", kind, "--literally", "-w", "--stdin"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(body).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let raw = |oid: &str| -> Vec<u8> {
        (0..oid.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&oid[i..i + 2], 16).unwrap())
            .collect()
    };
    let tree_of = |entries: &[(&str, &str, &str)]| {
        let mut body = Vec::new();
        for (mode, name, oid) in entries {
            body.extend_from_slice(format!("{mode} {name}\0").as_bytes());
            body.extend_from_slice(&raw(oid));
        }
        hash("tree", &body)
    };
    let commit_of = |root: &str| git(&tree, &["commit-tree", root, "-m", "forged"]);
    let ruled = hash("blob", b"ruled\n");
    let other = hash("blob", b"other\n");
    let read = |root: &str, file: &str| equivalences::source_at(&tree, &commit_of(root), file);

    // Written as git writes them, they read.
    let src = tree_of(&[("100644", "a.rs", &other), ("100644", "lib.rs", &ruled)]);
    let root = tree_of(&[("40000", "src", &src)]);
    assert_eq!(read(&root, "src/lib.rs").as_deref(), Some("ruled\n"));

    // lib.rs twice, in the tree the file is in.
    let twice = tree_of(&[("100644", "lib.rs", &ruled), ("100644", "lib.rs", &other)]);
    assert_eq!(
        read(&tree_of(&[("40000", "src", &twice)]), "src/lib.rs"),
        None
    );
    // Out of order there.
    let unsorted = tree_of(&[("100644", "lib.rs", &ruled), ("100644", "a.rs", &other)]);
    assert_eq!(
        read(&tree_of(&[("40000", "src", &unsorted)]), "src/lib.rs"),
        None
    );
    // src twice, in the root above it.
    let doubled = tree_of(&[("40000", "src", &src), ("40000", "src", &src)]);
    assert_eq!(read(&doubled, "src/lib.rs"), None);
    // A file and a directory of one name: still one name twice.
    // In git's order (`src` before `src/`), so only the names give it away
    // — asked for as the file, or through the directory.
    let both = tree_of(&[("100644", "src", &other), ("40000", "src", &src)]);
    assert_eq!(read(&both, "src"), None);
    assert_eq!(read(&both, "src/lib.rs"), None);

    // A directory sorts as if its name ended in `/`: `x.rs` before `x/`, as
    // git writes it, reads.
    write(&tree, "x.rs", "file\n");
    write(&tree, "x/y.rs", "nested\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "x"]);
    let head = git(&tree, &["rev-parse", "HEAD"]);
    assert_eq!(
        equivalences::source_at(&tree, &head, "x/y.rs").as_deref(),
        Some("nested\n")
    );
    assert_eq!(
        equivalences::source_at(&tree, &head, "x.rs").as_deref(),
        Some("file\n")
    );
}

/// A span read out of a source is its lines start to end, all of them in
/// the file; anything else — reversed, out of range, from line 0 — is not
/// a span.
#[test]
fn a_span_is_read_only_when_every_line_of_it_is_there() {
    let source = "a\nb\nc\n";
    assert_eq!(
        equivalences::identified(source, 2, 3),
        Ok(equivalences::span_digest(&["b", "c"]))
    );
    assert_eq!(
        equivalences::identified(source, 3, 3),
        Ok(equivalences::line_digest("c"))
    );
    for (start, end) in [(3, 2), (0, 1), (3, 4), (4, 4)] {
        assert!(
            equivalences::identified(source, start, end).is_err(),
            "{start}..{end}"
        );
    }
}

/// A lock file held by a live process: this test's own.
fn hold_the_registry_lock(hq_root: &Path) {
    let locks = hq_root.join("locks");
    std::fs::create_dir_all(&locks).unwrap();
    std::fs::write(
        locks.join(".equivalences.lock"),
        format!(
            "{{\"slot\":\".equivalences\",\"verb\":\"a test\",\"pid\":{},\"since\":\"2026-10-06T00:00:00Z\"}}",
            std::process::id()
        ),
    )
    .unwrap();
}

/// `--lift` changes the registry first, and when it cannot — locked, or
/// unreadable — it fails and leaves the mission's file as it was: a ruling
/// lifted from the mission and left in the registry would answer the next
/// mission still (HQ review, item 4).
#[test]
fn a_lift_the_registry_cannot_take_fails_and_leaves_the_mission_alone() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let a = mission_dir(&project, "a");
    let before = std::fs::read_to_string(a.join(mutants::FILE)).unwrap();

    hold_the_registry_lock(&project.hq_root);
    let err = nunki::findings::lift_equivalent(&project, "a", &id).unwrap_err();
    assert!(err.to_string().contains("Nothing was lifted"), "{err}");
    assert_eq!(
        std::fs::read_to_string(a.join(mutants::FILE)).unwrap(),
        before
    );
    std::fs::remove_file(project.hq_root.join("locks/.equivalences.lock")).unwrap();

    let file = equivalences::path(&project.hq_root);
    let registry = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, "{ not a registry").unwrap();
    let err = nunki::findings::lift_equivalent(&project, "a", &id).unwrap_err();
    assert!(err.to_string().contains("equivalences.json"), "{err}");
    assert_eq!(
        std::fs::read_to_string(a.join(mutants::FILE)).unwrap(),
        before
    );

    // Repaired, it lifts both.
    std::fs::write(&file, registry).unwrap();
    assert_eq!(
        nunki::findings::lift_equivalent(&project, "a", &id).unwrap(),
        Registered::Done(1)
    );
    assert!(mutants::open(&a, false).unwrap().contains(&id));
}

/// A registry entry outlives the ruling on its mission — lifted there by a
/// verb whose registry half failed — and `--lift` still takes it out. With
/// nothing on either side, it refuses.
#[test]
fn a_lift_cleans_a_registry_entry_the_mission_no_longer_holds() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let a = mission_dir(&project, "a");
    mutants::lift_equivalent(&a, &id).unwrap();
    assert_eq!(
        equivalences::read(&project.hq_root).unwrap().entries.len(),
        1
    );

    assert_eq!(
        nunki::findings::lift_equivalent(&project, "a", &id).unwrap(),
        Registered::Done(1)
    );
    assert!(
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .is_empty()
    );
    let err = nunki::findings::lift_equivalent(&project, "a", &id).unwrap_err();
    assert!(err.to_string().contains("no `equivalent` ruling"), "{err}");
}

/// A zero-length registry is what a write cut short leaves: unreadable,
/// never an empty registry that would drop every ruling it held (HQ review,
/// item 5). And a write leaves no staged file behind.
#[test]
fn a_zero_length_registry_is_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(equivalences::path(dir.path()), "").unwrap();
    let err = equivalences::read(dir.path()).unwrap_err();
    assert!(err.to_string().contains("equivalences.json"), "{err}");
    std::fs::write(equivalences::path(dir.path()), "  \n").unwrap();
    assert!(equivalences::read(dir.path()).is_err());

    equivalences::write(dir.path(), &equivalences::Registry::default()).unwrap();
    assert_eq!(
        equivalences::read(dir.path()).unwrap(),
        equivalences::Registry::default()
    );
    let left: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, vec![std::ffi::OsString::from(equivalences::FILE)]);
}

/// A campaign is recorded against the registry under the registry's lock:
/// held by a writer that does not let go, nothing is applied, and why is
/// said (HQ review, item 6).
#[test]
fn a_campaign_reads_the_registry_under_its_lock() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    hold_the_registry_lock(&project.hq_root);
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2)]);
    assert_eq!(campaign.survivors[0].outcome, None);
    let why = recorded.registry_unread.expect("said");
    assert!(why.contains("a test"), "{why}");
}

// HQ review 2: the registry, and carry's looser tier, propose — they never
// rule. Each of the reviewer's three attacks ends with no equivalence
// written, and a proposal or a refusal in place.

/// The survivor `id` of `src/lib.rs` on `line`, mutated by `what`.
fn named(id: &str, line: u32, what: &str) -> Survivor {
    Survivor {
        found_on: None,
        id: id.into(),
        file: "src/lib.rs".into(),
        line,
        end_line: None,
        description: what.into(),
        outcome: None,
        refused: None,
    }
}

/// Whether any survivor of `campaign` holds an equivalence the HQ did not
/// give it on this campaign's own survivor: none may.
fn no_equivalence(campaign: &Campaign) -> bool {
    campaign
        .survivors
        .iter()
        .all(|s| !matches!(s.outcome, Some(Triage::Equivalent { .. })))
}

const KEEP: &str = "replace > with < in keep";

/// Attack 1: the same operator twice on one line, ruled on the one the
/// campaign kept. The other, surviving alone later — on another mission
/// through the registry, or on this one under its own id — is proposed the
/// ruling, never given it.
#[test]
fn the_same_operator_twice_on_a_line_ruled_on_one_only_proposes_on_the_other() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(
        dir.path(),
        "pub fn keep(a: u8, b: u8, c: u8, d: u8) -> bool {\n    a > b && c > d\n}\n",
    );
    let first = named("src/lib.rs:2:7: replace > with < in keep", 2, KEEP);
    let second = named("src/lib.rs:2:16: replace > with < in keep", 2, KEEP);
    campaign_on(&project, "a", std::slice::from_ref(&first));
    assert_eq!(
        nunki::findings::rule_equivalent(&project, "a", &first.id, "a is never above b").unwrap(),
        Registered::Done(1),
        "the line reads once, and the campaign held one survivor"
    );

    // Another mission: the registry proposes.
    let (campaign, recorded) = campaign_on(&project, "b", std::slice::from_ref(&second));
    assert_eq!(recorded.from_registry, 1);
    assert!(no_equivalence(&campaign));
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Registry { .. },
            ..
        })
    ));
    // The same mission, next campaign: carry's looser tier proposes.
    let (campaign, _) = campaign_on(&project, "a", &[second]);
    assert!(no_equivalence(&campaign));
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { .. },
            ..
        })
    ));
    for mission in ["a", "b"] {
        assert_eq!(
            mutants::awaiting_ruling(&mission_dir(&project, mission))
                .unwrap()
                .len(),
            1,
            "{mission} waits on the HQ"
        );
    }
}

/// Attack 2: the ruled line deleted, leaving its twin — the same code, the
/// same mutation — now the only one of its kind under a new id. It is
/// proposed the ruling, for the HQ to confirm, never given it.
#[test]
fn a_ruled_line_deleted_leaves_its_twin_a_proposal_never_a_ruling() {
    const TWIN: &str =
        "pub fn keep(a: u8, b: u8) -> bool {\n    let x = a > b;\n    let x = a > b;\n    x\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWIN);
    // The campaign kept the first; the second was killed then.
    campaign_on(&project, "a", &[named("first", 2, KEEP)]);
    match nunki::findings::rule_equivalent(&project, "a", "first", "x is unused").unwrap() {
        Registered::Not(why) => assert!(why.contains("occurs 2 times"), "{why}"),
        other => panic!("{other:?}"),
    }
    // The ruled line goes; its twin, now line 2, survives under a new id.
    commit_lib(
        &project,
        "pub fn keep(a: u8, b: u8) -> bool {\n    let x = a > b;\n    x\n}\n",
    );
    let (campaign, _) = campaign_on(&project, "a", &[named("second", 2, KEEP)]);
    assert!(no_equivalence(&campaign));
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            why: "x is unused".into(),
            from: mutants::ProposedFrom::Carried {
                commit: git(&project.root, &["rev-parse", "HEAD~1"]),
            },
        })
    );
    // The HQ refuses it: the survivor is open, with the refusal on it.
    nunki::findings::refuse_proposal(&project, "a", "second", "the twin is read").unwrap();
    let a = mission_dir(&project, "a");
    assert_eq!(mutants::open(&a, false).unwrap(), vec!["second"]);
}

/// Attack 3: a refusal on text that occurs twice, and the id changes. The
/// refusal follows — whatever the uniqueness gate says — and the proposal
/// written again is still no outcome.
#[test]
fn a_refusal_on_repeated_text_follows_an_id_change() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWICE);
    campaign_on(&project, "a", &[named("before", 2, LIFTED)]);
    let a = mission_dir(&project, "a");
    proposes(&a, &[("before", "nothing reads it")]);
    nunki::findings::refuse_proposal(&project, "a", "before", "it is returned").unwrap();

    let (campaign, _) = campaign_on(&project, "a", &[named("after", 2, LIFTED)]);
    assert!(no_equivalence(&campaign));
    assert_eq!(
        campaign.survivors[0]
            .refused
            .as_ref()
            .map(|r| r.because.as_str()),
        Some("it is returned")
    );
    proposes(&a, &[("after", "nothing reads it")]);
    assert_eq!(mutants::open(&a, false).unwrap(), vec!["after"]);
    assert!(mutants::awaiting_ruling(&a).unwrap().is_empty());
}

/// The registry proposes nothing to two survivors sharing a file and
/// description, even when the code of each is unique and only one of them
/// matches an entry: which mutant the entry was about is a guess (HQ review
/// 2, E — the twin guard of `apply`).
#[test]
fn the_registry_proposes_nothing_to_twin_survivors() {
    const TWO: &str = "pub fn one() -> u8 {\n    1\n}\npub fn two() -> u8 {\n    2\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWO);
    campaign_on(&project, "a", &[on_lib(2)]);
    let id = mutants::read(&mission_dir(&project, "a"))
        .unwrap()
        .unwrap()
        .survivors[0]
        .id
        .clone();
    assert_eq!(
        nunki::findings::rule_equivalent(&project, "a", &id, "nothing reads it").unwrap(),
        Registered::Done(1)
    );
    let (campaign, recorded) = campaign_on(&project, "b", &[on_lib(2), on_lib(5)]);
    assert_eq!(recorded.from_registry, 0);
    assert!(campaign.survivors.iter().all(|s| s.outcome.is_none()));
}

/// `--lift` on a proposal carried from a ruling of this mission, on code
/// that has changed since, takes that ruling's registry entry out — found by
/// where it was given, the code no longer matching.
#[test]
fn lifting_a_carried_proposal_takes_its_ruling_out_of_the_registry() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let mut renamed = on_lib(2);
    renamed.id = "renamed".into();
    let (campaign, _) = campaign_on(&project, "a", &[renamed]);
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { .. },
            ..
        })
    ));
    assert_eq!(
        nunki::findings::lift_equivalent(&project, "a", "renamed").unwrap(),
        Registered::Done(1)
    );
    assert!(
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .is_empty()
    );
    assert_eq!(
        mutants::open(&mission_dir(&project, "a"), false).unwrap(),
        vec!["renamed"]
    );
}

/// A file an older `nunki` wrote, with a ruling it applied from the
/// registry, reads as a proposal from the registry, awaiting the HQ.
#[test]
fn an_older_registry_ruling_reads_as_a_proposal() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(mutants::FILE),
        r#"{"fingerprint":"f","head":"h","date":"d","survivors":[{"id":"s1","file":"a","line":1,
           "outcome":{"kind":"equivalent_registered","why":"w","mission":"m","commit":"c"}}]}"#,
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            why: "w".into(),
            from: mutants::ProposedFrom::Registry {
                mission: "m".into(),
                commit: "c".into(),
                date: String::new(),
            },
        })
    );
    let waiting = mutants::awaiting_ruling(dir.path()).unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(
        waiting[0].source(),
        "nunki's, from the registry: ruled on mission m at c"
    );
}

/// A registry lock another verb lets go of within the wait is taken: the
/// ruling enters the registry rather than being refused because a
/// neighbour was quick (the 11e7d37 campaign's survivors on the retry).
#[test]
fn a_registry_lock_let_go_within_the_wait_is_taken() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    hold_the_registry_lock(&project.hq_root);
    let held = project.hq_root.join("locks/.equivalences.lock");
    let letting_go = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        std::fs::remove_file(held).unwrap();
    });
    assert_eq!(
        nunki::findings::rule_equivalent(&project, "a", &id, "nothing reads it").unwrap(),
        Registered::Done(1)
    );
    letting_go.join().unwrap();
}

/// An entry an older `nunki` wrote, before spans, says nothing of its
/// length: it is one line.
#[test]
fn an_entry_written_before_spans_is_one_line_long() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        equivalences::path(dir.path()),
        r#"{"entries":[{"file":"a","description":"d","line":"x","why":"w","by":"b",
            "mission":"m","commit":"c","date":"t"}]}"#,
    )
    .unwrap();
    assert_eq!(equivalences::read(dir.path()).unwrap().entries[0].lines, 1);
}

/// `--ratify --all` rules exactly what it printed: a proposal refused in
/// between fails the verb before anything is written.
#[test]
fn ratify_all_rules_nothing_when_what_it_listed_has_changed() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), TWICE);
    campaign_on(
        &project,
        "a",
        &[named("one", 2, "replace a"), named("two", 5, "replace b")],
    );
    let a = mission_dir(&project, "a");
    proposes(&a, &[("one", "nothing reads it"), ("two", "nor this")]);
    let listed = nunki::findings::pending(&project, "a").unwrap();
    assert_eq!(listed.len(), 2);
    nunki::findings::refuse_proposal(&project, "a", "two", "it is returned").unwrap();

    let err = nunki::findings::ratify_all(&project, "a", &listed).unwrap_err();
    assert!(
        err.to_string().contains("changed since it was listed"),
        "{err}"
    );
    let campaign = mutants::read(&a).unwrap().unwrap();
    assert!(no_equivalence(&campaign), "nothing was ratified");
    assert_eq!(mutants::awaiting_ruling(&a).unwrap().len(), 1);

    // Listed again, it rules what is pending.
    let listed = nunki::findings::pending(&project, "a").unwrap();
    let done = nunki::findings::ratify_all(&project, "a", &listed).unwrap();
    assert_eq!(done.len(), 1);
    assert!(matches!(
        mutants::read(&a).unwrap().unwrap().survivors[0].outcome,
        Some(Triage::Equivalent { .. })
    ));
}

// HQ review 3: from the coder's file only the outcomes it may give are
// read; --ratify --all rules what it printed; the exact tier checks the
// code; a ratified registry entry keeps its origin.

/// What the coder's file would hold to pass for `nunki`'s own proposal.
const FORGED_PROPOSAL: &str = r#"{"kind": "proposed_by_nunki", "why": "trust me",
    "from": {"source": "registry", "mission": "earlier", "commit": "c", "date": ""}}"#;

/// A triage entry forged as `nunki`'s proposal from the registry is listed
/// as nothing: no proposal awaits, the survivor is open, `--ratify` and
/// `--ratify --all` refuse it, and nothing reaches the registry.
#[test]
fn a_proposal_by_nunki_forged_in_the_coders_file_is_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let a = mission_dir(&project, "a");
    std::fs::write(
        a.join(mutants::TRIAGE_FILE),
        format!("{{{:?}: {FORGED_PROPOSAL}}}", id),
    )
    .unwrap();

    assert!(mutants::awaiting_ruling(&a).unwrap().is_empty());
    assert!(nunki::findings::pending(&project, "a").unwrap().is_empty());
    assert_eq!(mutants::open(&a, false).unwrap(), vec![id.clone()]);
    let foreign = mutants::foreign(&a).unwrap();
    assert_eq!(foreign.len(), 1);
    assert_eq!(foreign[0].kind, "proposed_by_nunki");

    let err = nunki::findings::ratify_proposal(&project, "a", &id, None).unwrap_err();
    assert!(err.to_string().contains("proposes no equivalence"), "{err}");
    let listed = nunki::findings::pending(&project, "a").unwrap();
    assert!(
        nunki::findings::ratify_all(&project, "a", &listed)
            .unwrap()
            .is_empty()
    );
    assert!(no_equivalence(&mutants::read(&a).unwrap().unwrap()));
    assert!(!equivalences::path(&project.hq_root).exists());
}

/// A forged entry never shadows what the HQ's file holds: over the HQ's own
/// ruling, the coder's `equivalent` or `proposed_by_nunki` changes nothing
/// the survivor answers with.
#[test]
fn a_forged_entry_never_shadows_the_hqs_ruling() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let a = mission_dir(&project, "a");
    let campaign = mutants::read(&a).unwrap().unwrap();
    for forged in [
        r#"{"kind": "equivalent", "why": "the coder's own"}"#.to_string(),
        FORGED_PROPOSAL.to_string(),
    ] {
        std::fs::write(
            a.join(mutants::TRIAGE_FILE),
            format!("{{{id:?}: {forged}}}"),
        )
        .unwrap();
        let coders = mutants::read_triage(&a).unwrap();
        match mutants::answer(&campaign.survivors[0], &coders) {
            Some(Triage::Equivalent { why, .. }) => assert_eq!(why, "nothing reads the value"),
            other => panic!("{forged} shadowed the ruling: {other:?}"),
        }
    }
}

/// `--ratify --all` rules each proposal with the sentence it printed: one
/// whose sentence changed since it was listed fails the verb, and nothing
/// is written.
#[test]
fn ratify_all_refuses_a_sentence_changed_since_it_was_listed() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let a = mission_dir(&project, "a");
    proposes(&a, &[(&id, "as printed")]);
    let listed = nunki::findings::pending(&project, "a").unwrap();
    proposes(&a, &[(&id, "rewritten after the listing")]);
    let err = nunki::findings::ratify_all(&project, "a", &listed).unwrap_err();
    assert!(
        err.to_string().contains("changed since it was listed"),
        "{err}"
    );
    assert!(no_equivalence(&mutants::read(&a).unwrap().unwrap()));
}

/// When ratifying stops midway, it says truthfully what was written: the
/// survivors ruled before the one that failed, and nothing after it.
#[test]
fn ratify_all_stopping_midway_says_what_was_written() {
    let proposal = |id: &str| mutants::Proposal {
        id: id.into(),
        file: "src/lib.rs".into(),
        line: 1,
        why: "w".into(),
        from: None,
    };
    let listed = [proposal("one"), proposal("two"), proposal("three")];
    let mut tried = Vec::new();
    let err = nunki::findings::ratify_in_turn(
        &listed,
        |p| {
            tried.push(p.id.clone());
            if p.id == "two" {
                Err(nunki::findings::FindingsError::NoHuman)
            } else {
                Ok(Registered::Done(1))
            }
        },
        |_| false,
    )
    .unwrap_err();
    assert_eq!(tried, vec!["one", "two"], "nothing after it is touched");
    let said = err.to_string();
    assert!(said.contains("stopped at `two`"), "{said}");
    assert!(said.contains("written on `one` before it"), "{said}");
    assert!(!said.contains("on `two` itself"), "{said}");
    assert!(said.contains("nothing after it was touched"), "{said}");

    // The HQ's file already holds the ruling on the one it stopped at: what
    // failed came after it was written, and it says so (HQ review 4).
    let err = nunki::findings::ratify_in_turn(
        &listed,
        |p| {
            if p.id == "two" {
                Err(nunki::findings::FindingsError::NoHuman)
            } else {
                Ok(Registered::Done(1))
            }
        },
        |p| p.id == "two",
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("and on `two` itself, before it failed"),
        "{err}"
    );

    let err = nunki::findings::ratify_in_turn(
        &listed,
        |_| Err(nunki::findings::FindingsError::NoHuman),
        |_| false,
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("written on no survivor before it"),
        "{err}"
    );

    // A second proposal under an id already ruled, with the same sentence,
    // is not ruled twice.
    let twice = [proposal("one"), proposal("one")];
    let done =
        nunki::findings::ratify_in_turn(&twice, |_| Ok(Registered::Done(1)), |_| false).unwrap();
    assert_eq!(done.len(), 1);

    // With different sentences, the pair is refused and nothing is ruled
    // (HQ review 4): one ruling answers every survivor of an id.
    let mut other = proposal("one");
    other.why = "another sentence".into();
    let pair = [proposal("one"), other];
    let mut touched = false;
    let err = nunki::findings::ratify_in_turn(
        &pair,
        |_| {
            touched = true;
            Ok(Registered::Done(1))
        },
        |_| false,
    )
    .unwrap_err();
    assert!(!touched, "nothing was ruled");
    assert!(err.to_string().contains("two proposals on `one`"), "{err}");
}

/// Carry never rules (HQ review 4): other code shifted onto the ruled
/// position — same id — gets a proposal, never the ruling.
#[test]
fn a_twin_shifted_onto_the_ruled_id_is_proposed_the_ruling() {
    const BEFORE: &str =
        "pub fn keep(a: u8, b: u8, c: u8, d: u8) {\n    let x = a > b;\n    let y = c > d;\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BEFORE);
    let at = named("src/lib.rs:2:15: replace > with < in keep", 2, KEEP);
    campaign_on(&project, "a", std::slice::from_ref(&at));
    nunki::findings::rule_equivalent(&project, "a", &at.id, "x is unused").unwrap();

    // The ruled line goes; the next one lands on its line and column.
    commit_lib(
        &project,
        "pub fn keep(a: u8, b: u8, c: u8, d: u8) {\n    let y = c > d;\n}\n",
    );
    let (campaign, _) = campaign_on(&project, "a", &[at]);
    assert!(no_equivalence(&campaign));
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { .. },
            ..
        })
    ));
}

/// The reviewer's case (HQ review 4): `let x = a > b; log(x); let x = a > b;
/// x`, ruled on line 2; the first assignment and the log are deleted, so the
/// identical twin lands on the ruled id. Same id, same text: still a
/// proposal, never the ruling.
#[test]
fn an_identical_twin_shifted_onto_the_ruled_id_is_proposed_the_ruling() {
    const BEFORE: &str = "pub fn keep(a: u8, b: u8) -> bool {\n    let x = a > b;\n    log(x);\n    let x = a > b;\n    x\n}\n";
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BEFORE);
    let at = named("src/lib.rs:2:15: replace > with < in keep", 2, KEEP);
    let twin = named("src/lib.rs:4:15: replace > with < in keep", 4, KEEP);
    campaign_on(&project, "a", &[at.clone(), twin]);
    nunki::findings::rule_equivalent(&project, "a", &at.id, "x is unused").unwrap();
    commit_lib(
        &project,
        "pub fn keep(a: u8, b: u8) -> bool {\n    let x = a > b;\n    x\n}\n",
    );
    let (campaign, _) = campaign_on(&project, "a", &[at]);
    assert!(no_equivalence(&campaign));
    assert_eq!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            why: "x is unused".into(),
            from: mutants::ProposedFrom::Carried {
                commit: git(&project.root, &["rev-parse", "HEAD~1"]),
            },
        })
    );
}

/// Even unchanged, the same id is given a carried proposal of the ruling —
/// with its sentence and the commit it was given on — never the ruling:
/// the only equivalences in a campaign are the HQ's own on it (HQ review 4).
/// Plain `record_finished`, with no source to read, proposes too.
#[test]
fn an_unchanged_survivor_with_the_same_id_is_proposed_the_ruling() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let ruled_at = git(&project.root, &["rev-parse", "HEAD"]);
    let mut same = on_lib(2);
    same.id = id.clone();
    let (campaign, _) = campaign_on(&project, "a", std::slice::from_ref(&same));
    let carried = Some(Triage::ProposedByNunki {
        why: "nothing reads the value".into(),
        from: mutants::ProposedFrom::Carried { commit: ruled_at },
    });
    assert_eq!(campaign.survivors[0].outcome, carried);
    let a = mission_dir(&project, "a");
    assert_eq!(mutants::awaiting_ruling(&a).unwrap().len(), 1);

    // Ratified, it is the HQ's ruling on this campaign — and the next
    // campaign proposes it again.
    nunki::findings::ratify_proposal(&project, "a", &id, None).unwrap();
    assert!(!no_equivalence(&mutants::read(&a).unwrap().unwrap()));
    mutants::record_finished(&a, "fp", "h2", &log_of(&[same])).unwrap();
    let campaign = mutants::read(&a).unwrap().unwrap();
    assert!(no_equivalence(&campaign));
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { .. },
            ..
        })
    ));
}

/// Ratifying a proposal from the registry keeps the entry's origin —
/// mission, commit, date, sentence — and records the ratification beside
/// it (HQ review 3, item 5).
#[test]
fn ratifying_a_registry_proposal_keeps_the_entrys_origin() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let before = equivalences::read(&project.hq_root).unwrap().entries[0].clone();
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let (_, registered) = nunki::findings::ratify_proposal(&project, "b", &id, None).unwrap();
    assert_eq!(registered, Registered::Done(1));

    let after = equivalences::read(&project.hq_root).unwrap().entries;
    assert_eq!(after.len(), 1);
    let entry = &after[0];
    assert_eq!(
        (
            &entry.mission,
            &entry.commit,
            &entry.date,
            &entry.why,
            &entry.by
        ),
        (
            &before.mission,
            &before.commit,
            &before.date,
            &before.why,
            &before.by
        )
    );
    assert_eq!(entry.ratified.len(), 1);
    assert_eq!(entry.ratified[0].mission, "b");
    assert_eq!(entry.ratified[0].commit, campaign.head);

    // A coder's proposal ratified is entered as this mission's ruling.
    equivalences::write(&project.hq_root, &equivalences::Registry::default()).unwrap();
    let (campaign, _) = campaign_on(&project, "c", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    proposes(&mission_dir(&project, "c"), &[(&id, "nothing reads it")]);
    nunki::findings::ratify_proposal(&project, "c", &id, None).unwrap();
    let entries = equivalences::read(&project.hq_root).unwrap().entries;
    assert_eq!(entries[0].mission, "c");
    assert!(entries[0].ratified.is_empty());
}

/// The 05:47 campaign's survivors on `carried`: a proposal `carry` made is
/// carried again — under the same id, and under another — and one from the
/// registry never is.
#[test]
fn a_carried_proposal_is_carried_again_and_a_registry_one_never() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    commit_lib(&project, MOVED);
    let renamed = |name: &str| {
        let mut s = on_lib(6);
        s.id = name.into();
        s
    };
    let (campaign, _) = campaign_on(&project, "a", &[renamed("second")]);
    let proposed = campaign.survivors[0].outcome.clone();
    assert!(matches!(
        proposed,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Carried { .. },
            ..
        })
    ));
    // The same id again: the same proposal.
    let (campaign, _) = campaign_on(&project, "a", &[renamed("second")]);
    assert_eq!(campaign.survivors[0].outcome, proposed);
    // Renamed again: the same proposal.
    let (campaign, _) = campaign_on(&project, "a", &[renamed("third")]);
    assert_eq!(campaign.survivors[0].outcome, proposed);
    let _ = id;

    // A registry proposal, under the same id, with the registry emptied:
    // nothing.
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(6)]);
    assert!(matches!(
        campaign.survivors[0].outcome,
        Some(Triage::ProposedByNunki {
            from: mutants::ProposedFrom::Registry { .. },
            ..
        })
    ));
    equivalences::write(&project.hq_root, &equivalences::Registry::default()).unwrap();
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(6)]);
    assert_eq!(campaign.survivors[0].outcome, None);
}

/// `--ratify --all` that fails after the HQ's file was written — the
/// coder's file could not be rewritten — says the ruling on that survivor
/// is written, rather than leaving the HQ to believe nothing was (HQ review
/// 4).
#[cfg(unix)]
#[test]
fn ratify_all_says_a_ruling_written_before_its_failure() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let (campaign, _) = campaign_on(&project, "a", &[on_lib(2)]);
    let id = campaign.survivors[0].id.clone();
    let a = mission_dir(&project, "a");
    proposes(&a, &[(&id, "nothing reads it")]);
    let triage = a.join(mutants::TRIAGE_FILE);
    std::fs::set_permissions(&triage, std::fs::Permissions::from_mode(0o444)).unwrap();

    let listed = nunki::findings::pending(&project, "a").unwrap();
    let err = nunki::findings::ratify_all(&project, "a", &listed).unwrap_err();
    std::fs::set_permissions(&triage, std::fs::Permissions::from_mode(0o644)).unwrap();
    let said = err.to_string();
    assert!(said.contains(&format!("stopped at `{id}`")), "{said}");
    assert!(
        said.contains(&format!("on `{id}` itself, before it failed")),
        "{said}"
    );
    assert!(!no_equivalence(&mutants::read(&a).unwrap().unwrap()));
}

/// What a test name may be: letters, digits and underscores, three at least.
#[test]
fn a_test_name_is_an_identifier_of_three_characters_at_least() {
    for name in ["abc", "a_b", "one_is_two", "test_42", "___"] {
        assert!(mutants::is_test_name(name), "{name:?}");
    }
    for name in ["", " ", "ab", "u8", "fn", "a-b", "a b", "été", "two::is"] {
        assert!(!mutants::is_test_name(name), "{name:?}");
    }
}

// The 07:38 campaign's survivors on c48b3e6.

/// A coder's file that is there and cannot be read — here a directory — is
/// an error, never an empty triage, for every reader of it.
#[test]
fn a_coders_file_that_cannot_be_opened_is_not_an_empty_one() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(mutants::TRIAGE_FILE)).unwrap();
    let err = mutants::read_triage(dir.path()).unwrap_err();
    assert!(err.to_string().contains(mutants::TRIAGE_FILE), "{err}");
    assert!(mutants::foreign(dir.path()).is_err());
}

/// A ratification is recorded on its own entry only: not on one of the
/// same mutation given on another commit or another mission, nor on another
/// mutation or another file given where it was.
#[test]
fn a_ratification_is_recorded_on_its_own_entry_only() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    ruled_on_a(&project);
    let mut registry = equivalences::read(&project.hq_root).unwrap();
    let own = registry.entries[0].clone();
    let variant = |change: &dyn Fn(&mut equivalences::Entry)| {
        let mut e = own.clone();
        change(&mut e);
        e
    };
    registry.entries.extend([
        variant(&|e| e.commit = "0000000000000000000000000000000000000000".into()),
        variant(&|e| e.mission = "z".into()),
        variant(&|e| e.description = "another mutation".into()),
        variant(&|e| e.file = "src/other.rs".into()),
    ]);
    equivalences::write(&project.hq_root, &registry).unwrap();

    let ruling = equivalences::Ruling {
        hq_root: &project.hq_root,
        tree: &project.root,
        mission: "b",
        by: "the HQ",
    };
    let (campaign, _) = campaign_on(&project, "b", &[on_lib(2)]);
    let registered = equivalences::ratified(
        &ruling,
        &campaign,
        &campaign.survivors[0].id,
        (&own.mission, &own.commit),
    );
    assert_eq!(registered, Registered::Done(1));
    let after = equivalences::read(&project.hq_root).unwrap().entries;
    assert_eq!(after[0].ratified.len(), 1, "its own entry");
    assert!(
        after[1..].iter().all(|e| e.ratified.is_empty()),
        "{:?}",
        after
    );
}

/// `--lift` on a ruling an older `nunki` carried — kept with the commit it
/// was first given on — takes its registry entry out by that origin, though
/// the code has changed since.
#[test]
fn lifting_an_older_carried_ruling_takes_its_entry_out_by_origin() {
    let dir = tempfile::tempdir().unwrap();
    let project = registry_project(dir.path(), BODY);
    let id = ruled_on_a(&project);
    let ruled_at = git(&project.root, &["rev-parse", "HEAD"]);
    commit_lib(&project, "pub fn one() -> u8 {\n    1 + 0\n}\n");
    let head = git(&project.root, &["rev-parse", "HEAD"]);
    let a = mission_dir(&project, "a");
    let mut carried = on_lib(2);
    carried.id = id.clone();
    carried.outcome = Some(Triage::Equivalent {
        why: "nothing reads the value".into(),
        carried_from: Some(ruled_at),
    });
    mutants::write(
        &a,
        &Campaign {
            stopped: None,
            files: None,
            chain: Default::default(),
            fingerprint: "f".into(),
            head,
            date: "d".into(),
            survivors: vec![carried],
            tried: None,
        },
    )
    .unwrap();
    assert_eq!(
        nunki::findings::lift_equivalent(&project, "a", &id).unwrap(),
        Registered::Done(1)
    );
    assert!(
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .is_empty()
    );
}

// ---------------------------------------------------------------------------
// The chain of campaigns: at `standard`, a later campaign covers what changed
// since the previous one (SPEC 4.4, gate 7).
// ---------------------------------------------------------------------------

use mutants::{Chain, Measured, Replay, Scope};
use nunki::mission::Rigor;

/// The fork point the campaigns of these tests ran from.
const FORK: &str = "ffffffffffffffffffffffffffffffffffffffff";

/// A campaign on file at `head`, full, with what it ran with, and its count
/// all in `src/lib.rs` when it has one.
fn on_file_at(head: &str, survivors: Vec<Survivor>, tried: Option<u32>) -> Campaign {
    Campaign {
        stopped: None,
        files: tried.map(|tried| counts(head, &[("src/lib.rs", tried)])),
        fingerprint: format!("fp-{head}"),
        head: head.into(),
        date: "2026-10-01T10:00:00Z".into(),
        survivors,
        tried,
        chain: Chain {
            sample: None,
            fork: Some(FORK.into()),
            handed: None,
            named: None,
            ran: None,
            scope: Scope::Full {
                why: "the first campaign of this mission".into(),
            },
            tooling: Some("tools-1".into()),
            earlier: vec![],
        },
    }
}

/// What [`mutants::scope`] answers at `standard` on a previous campaign
/// that passed, is an ancestor and ran with the same tooling — unless
/// `change` makes one condition false.
fn scope_with(
    change: impl FnOnce(
        &mut Rigor,
        &mut Replay,
        &mut Option<Campaign>,
        &mut Result<&str, &str>,
        &mut bool,
        &mut bool,
        &mut Option<String>,
    ),
) -> Scope {
    let (mut rigor, mut replay) = (Rigor::Standard, Replay::WhenChanged);
    let mut previous = Some(on_file_at("aaaaaaaaaaaaaaaa", vec![], Some(10)));
    let mut tooling: Result<&str, &str> = Ok("tools-1");
    let (mut owes, mut ancestor) = (false, true);
    let mut compare: Option<String> = None;
    change(
        &mut rigor,
        &mut replay,
        &mut previous,
        &mut tooling,
        &mut owes,
        &mut ancestor,
        &mut compare,
    );
    mutants::scope(
        rigor,
        replay,
        previous.as_ref(),
        tooling,
        FORK,
        |_| owes.then(|| "3 of 10 tried mutant(s) killed".to_string()),
        |_| ancestor,
        |_| compare.clone(),
    )
}

/// At standard, after a passing campaign, the next one is partial and
/// continues from that campaign's `HEAD`.
#[test]
fn at_standard_a_campaign_after_a_passing_one_is_partial_from_its_head() {
    assert_eq!(
        scope_with(|_, _, _, _, _, _, _| {}),
        Scope::Partial {
            since: "aaaaaaaaaaaaaaaa".into()
        }
    );
}

/// At critical, the chain is the same: after a passing campaign, the next
/// one is partial from its `HEAD`, under exactly the conditions `standard`
/// uses — and each of them, made false, gives a full campaign with the
/// reason it gives at `standard`.
#[test]
fn at_critical_a_campaign_after_a_passing_one_is_partial_under_the_same_conditions() {
    assert_eq!(
        scope_with(|rigor, _, _, _, _, _, _| *rigor = Rigor::Critical),
        Scope::Partial {
            since: "aaaaaaaaaaaaaaaa".into()
        }
    );
    type Refusal = fn(
        &mut Rigor,
        &mut Replay,
        &mut Option<Campaign>,
        &mut Result<&str, &str>,
        &mut bool,
        &mut bool,
        &mut Option<String>,
    );
    let refusals: Vec<(&str, Refusal)> = vec![
        ("--again", |_, replay, _, _, _, _, _| *replay = Replay::Now),
        ("the first campaign", |_, _, previous, _, _, _, _| {
            *previous = None
        }),
        (
            "gate 7 did not pass on the previous campaign",
            |_, _, _, _, owes, _, _| *owes = true,
        ),
        (
            "is not an ancestor of HEAD",
            |_, _, _, _, _, ancestor, _| *ancestor = false,
        ),
        ("fork point moved", |_, _, previous, _, _, _, _| {
            previous.as_mut().unwrap().chain.fork = Some("e".repeat(40))
        }),
        ("did not count each file", |_, _, previous, _, _, _, _| {
            previous.as_mut().unwrap().files = None
        }),
        ("cannot be carried", |_, _, _, _, _, _, compare| {
            *compare = Some("fatal: bad object".into())
        }),
        ("could not be read", |_, _, _, tooling, _, _, _| {
            *tooling = Err("the `rust` stack's tool version could not be read")
        }),
        (
            "changed since the previous campaign",
            |_, _, _, tooling, _, _, _| *tooling = Ok("tools-2"),
        ),
    ];
    for (said, refusal) in refusals {
        let at = |rigor: Rigor| {
            scope_with(|r, replay, previous, tooling, owes, ancestor, compare| {
                *r = rigor;
                refusal(r, replay, previous, tooling, owes, ancestor, compare)
            })
        };
        let critical = at(Rigor::Critical);
        assert!(
            matches!(&critical, Scope::Full { why } if why.contains(said)),
            "{said:?}: {critical:?}"
        );
        assert_eq!(critical, at(Rigor::Standard), "{said:?}");
    }
}

/// At critical, the previous campaign passes only when every survivor it
/// lists has an outcome — gate 7's rule at `critical`, with no threshold —
/// so a campaign that left one open, however high its share, gives a full
/// one; answered, the next is partial.
#[test]
fn at_critical_a_previous_campaign_with_one_open_survivor_gives_a_full_campaign() {
    let previous = on_file_at("aaaaaaaaaaaaaaaa", vec![one("m1", 1, "a")], Some(100));
    let scope_after = |coders: &std::collections::BTreeMap<String, Triage>| {
        mutants::scope(
            Rigor::Critical,
            Replay::WhenChanged,
            Some(&previous),
            Ok("tools-1"),
            FORK,
            |c: &Campaign| mutants::owed(c, coders, Rigor::Critical, 80),
            |_| true,
            |_| None,
        )
    };
    let scope = scope_after(&Default::default());
    assert!(
        matches!(&scope, Scope::Full { why } if why.contains("1 survivor(s) have no outcome")),
        "{scope:?}"
    );
    let answered = [(
        "m1".to_string(),
        Triage::Killed {
            test: "the_test".into(),
        },
    )]
    .into_iter()
    .collect();
    assert!(
        matches!(scope_after(&answered), Scope::Partial { .. }),
        "an answered campaign is continued"
    );
}

/// Every condition the chain rests on, made false one at a time: each gives
/// a full campaign, and its record says why.
#[test]
fn each_refusal_gives_a_full_campaign_with_its_reason_recorded() {
    let full = |scope: Scope| match scope {
        Scope::Full { why } => why,
        partial => panic!("a refusal gave a partial campaign: {partial:?}"),
    };
    let cases: Vec<(&str, Scope)> = vec![
        (
            "a `prototype` mission's campaigns are all full",
            scope_with(|rigor, _, _, _, _, _, _| *rigor = Rigor::Prototype),
        ),
        (
            "--again",
            scope_with(|_, replay, _, _, _, _, _| *replay = Replay::Now),
        ),
        (
            "the first campaign",
            scope_with(|_, _, previous, _, _, _, _| *previous = None),
        ),
        (
            "gate 7 did not pass on the previous campaign",
            scope_with(|_, _, _, _, owes, _, _| *owes = true),
        ),
        (
            "is not an ancestor of HEAD",
            scope_with(|_, _, _, _, _, ancestor, _| *ancestor = false),
        ),
        (
            "the branch's fork point moved since the previous campaign",
            scope_with(|_, _, previous, _, _, _, _| {
                previous.as_mut().unwrap().chain.fork = Some("e".repeat(40));
            }),
        ),
        (
            "recorded no fork point",
            scope_with(|_, _, previous, _, _, _, _| previous.as_mut().unwrap().chain.fork = None),
        ),
        (
            "did not count each file",
            scope_with(|_, _, previous, _, _, _, _| previous.as_mut().unwrap().files = None),
        ),
        (
            "do not add up to its total",
            scope_with(|_, _, previous, _, _, _, _| {
                previous.as_mut().unwrap().tried = Some(11);
            }),
        ),
        (
            "cannot be carried: fatal: bad object",
            scope_with(|_, _, _, _, _, _, compare| *compare = Some("fatal: bad object".into())),
        ),
        (
            "could not be read",
            scope_with(|_, _, _, tooling, _, _, _| *tooling = Err("the `rust` stack said nothing")),
        ),
        (
            "recorded nothing of what it ran with",
            scope_with(|_, _, previous, _, _, _, _| {
                previous.as_mut().unwrap().chain.tooling = None
            }),
        ),
        (
            "changed since the previous campaign",
            scope_with(|_, _, _, tooling, _, _, _| *tooling = Ok("tools-2")),
        ),
    ];
    for (said, scope) in cases {
        let why = full(scope);
        assert!(why.contains(said), "{said:?} not in {why:?}");
    }
    // The reason of a failed previous campaign carries what it owes.
    let why = full(scope_with(|_, _, _, _, owes, _, _| *owes = true));
    assert!(why.contains("3 of 10 tried mutant(s) killed"), "{why}");
    assert!(why.contains("aaaaaaaaaaaa"), "{why}");
}

/// The previous campaign's failure is gate 7's own rule, asked through
/// [`mutants::owed`]: below the threshold, the next campaign is full.
#[test]
fn a_previous_campaign_below_the_threshold_gives_a_full_campaign() {
    let three_open = vec![one("m1", 1, "a"), one("m2", 2, "b"), one("m3", 3, "c")];
    let previous = on_file_at("aaaaaaaaaaaaaaaa", three_open, Some(10));
    let owed = |c: &Campaign| mutants::owed(c, &Default::default(), Rigor::Standard, 80);
    let scope = mutants::scope(
        Rigor::Standard,
        Replay::WhenChanged,
        Some(&previous),
        Ok("tools-1"),
        FORK,
        owed,
        |_| true,
        |_| None,
    );
    assert!(
        matches!(&scope, Scope::Full { why } if why.contains("7 of 10")),
        "{scope:?}"
    );
    // And with two of them answered it passed, so the next is partial.
    let answered: std::collections::BTreeMap<String, Triage> = ["m1", "m2"]
        .iter()
        .map(|id| {
            (
                id.to_string(),
                Triage::Killed {
                    test: "the_test".into(),
                },
            )
        })
        .collect();
    let scope = mutants::scope(
        Rigor::Standard,
        Replay::WhenChanged,
        Some(&previous),
        Ok("tools-1"),
        FORK,
        |c: &Campaign| mutants::owed(c, &answered, Rigor::Standard, 80),
        |_| true,
        |_| None,
    );
    assert!(matches!(scope, Scope::Partial { .. }), "{scope:?}");
}

/// A partial campaign is the full campaign restricted to files: only the
/// touched paths whose content changed since the previous campaign's
/// `HEAD`, and the **fork point** as its base, as a full one — so each file
/// it is given is mutated wherever the branch changed it, exactly as a full
/// campaign would mutate it. A full one: every touched path.
#[test]
fn a_partial_campaign_is_given_the_changed_files_and_the_fork_point() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = &slot.tree;
    let fork = git(tree, &["rev-parse", "dev"]);
    write(tree, "src/lib.rs", "pub fn one() -> u8 { 2 }\n");
    write(tree, "src/other.rs", "pub fn other() {}\n");
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-q", "-m", "L1"]);
    let first = git(tree, &["rev-parse", "HEAD"]);
    write(tree, "src/lib.rs", "pub fn one() -> u8 { 3 }\n");
    git(tree, &["commit", "-q", "-am", "volet"]);

    let touched = nunki::gate::touched_since_base(tree, "dev").unwrap();
    assert_eq!(touched, ["src/lib.rs", "src/other.rs"]);
    let judged = nunki::run::judged(&project, "rust");

    let partial = Scope::Partial {
        since: first.clone(),
    };
    let cmd = mutants::launch_command(tree, &judged, "fp", &touched, &fork, &partial, 1).unwrap();
    assert_eq!(
        cmd.env.get(mutants::BASE_ENV).map(String::as_str),
        Some(fork.as_str())
    );
    assert_eq!(cmd.args, ["fp", "src/lib.rs"]);

    let full = Scope::Full { why: "x".into() };
    let cmd = mutants::launch_command(tree, &judged, "fp", &touched, &fork, &full, 1).unwrap();
    assert_eq!(
        cmd.env.get(mutants::BASE_ENV).map(String::as_str),
        Some(fork.as_str())
    );
    assert_eq!(cmd.args, ["fp", "src/lib.rs", "src/other.rs"]);
}

/// The tool's version is read by the command the script names, and what a
/// campaign ran with is unknown when any stack's version is.
#[test]
fn what_a_campaign_runs_with_is_its_script_and_its_tools_version() {
    let script = "#!/bin/sh\n# comment\n# nunki-tool-version: cargo mutants --version\nexit 0\n";
    assert_eq!(
        mutants::tool_version_command(script),
        Some("cargo mutants --version")
    );
    assert_eq!(mutants::tool_version_command("#!/bin/sh\nexit 0\n"), None);
    assert_eq!(
        mutants::tool_version_command("# nunki-tool-version:   \n"),
        None
    );

    let entry = |script: &str, version: Option<&str>| {
        vec![(
            "rust".to_string(),
            script.to_string(),
            version.map(str::to_string),
        )]
    };
    let base = mutants::tooling_manifest(&entry(script, Some("cargo-mutants 27.1.0\n")));
    assert!(base.is_some());
    assert_eq!(mutants::tooling_manifest(&entry(script, None)), None);
    assert_eq!(mutants::tooling_manifest(&entry(script, Some(" \n"))), None);
    assert_ne!(
        mutants::tooling_manifest(&entry(script, Some("cargo-mutants 27.2.0"))),
        base,
        "a new tool version is a change"
    );
    assert_ne!(
        mutants::tooling_manifest(&entry(
            &format!("{script}# edited\n"),
            Some("cargo-mutants 27.1.0")
        )),
        base,
        "an edited script is a change"
    );
    // Every stack's version must be known.
    let mut two = entry(script, Some("cargo-mutants 27.1.0"));
    two.push(("next".into(), "#!/bin/sh\n".into(), None));
    assert_eq!(mutants::tooling_manifest(&two), None);
}

/// Every shipped `mutation.sh` names how to read its tool's version, so a
/// project on today's fragments can chain its campaigns.
#[test]
fn every_shipped_mutation_script_names_its_tools_version_command() {
    for stack in nunki::init::KNOWN_STACKS {
        let script = nunki::init::fragment(stack)
            .into_iter()
            .find(|(name, _, _)| *name == mutants::SCRIPT)
            .map(|(_, body, _)| body)
            .expect("each stack ships a mutation.sh");
        assert!(
            mutants::tool_version_command(&script).is_some(),
            "{stack}'s mutation.sh names no tool version command"
        );
    }
}

const BEFORE: &str =
    "pub fn a() -> u8 {\n    1\n}\npub fn b() -> u8 {\n    2\n}\npub fn c() -> u8 {\n    3\n}\n";
/// A line added on top, `b`'s body changed, a line inserted inside `c`.
const AFTER: &str = "// header\npub fn a() -> u8 {\n    1\n}\npub fn b() -> u8 {\n    20\n}\npub fn c() -> u8 {\n    // note\n    3\n}\n";

fn at(id: &str, file: &str, line: u32, end_line: Option<u32>) -> Survivor {
    Survivor {
        id: id.into(),
        file: file.into(),
        line,
        end_line,
        description: format!("mutation {id}"),
        outcome: None,
        refused: None,
        found_on: None,
    }
}

/// Two commits of a repository: `BEFORE`, then `AFTER`, with an untouched
/// file beside.
fn before_and_after(dir: &Path) -> (PathBuf, String, String) {
    let tree = repo(dir);
    write(&tree, "src/lib.rs", BEFORE);
    write(&tree, "src/other.rs", "pub fn other() -> u8 {\n    9\n}\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "before"]);
    let before = git(&tree, &["rev-parse", "HEAD"]);
    write(&tree, "src/lib.rs", AFTER);
    git(&tree, &["commit", "-q", "-am", "after"]);
    let after = git(&tree, &["rev-parse", "HEAD"]);
    (tree, before, after)
}

/// A partial campaign that does not continue the campaign on file answers
/// only for what changed since, and is not recorded alone.
#[test]
fn a_partial_campaign_whose_chain_broke_is_not_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, before, after) = before_and_after(dir.path());
    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let on_file = on_file_at(&after, vec![], Some(3));
    mutants::write(&mission, &on_file).unwrap();
    let chain = Chain {
        scope: Scope::Partial { since: before },
        ..Chain::default()
    };
    let err = mutants::record_finished_with_registry(
        &mission,
        &dir.path().join("hq"),
        &tree,
        "fp",
        &after,
        "{\"campaign\":\"done\",\"tried\":0,\"found\":0}\n",
        &chain,
    )
    .unwrap_err();
    assert!(matches!(err, mutants::MutantsError::Broken(_)), "{err}");
    assert_eq!(mutants::read(&mission).unwrap(), Some(on_file));
}

/// A campaign file written before the chain existed, and an in-flight
/// record likewise, read as a full campaign with nothing before it.
#[test]
fn an_old_campaign_file_reads_as_a_full_campaign_alone() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join(mutants::FILE),
        "{\"fingerprint\":\"f\",\"head\":\"h\",\"date\":\"d\",\"tried\":3,\"survivors\":[\
         {\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":1}]}\n",
    )
    .unwrap();
    let campaign = mutants::read(dir.path()).unwrap().unwrap();
    assert_eq!(campaign.chain, Chain::default());
    assert_eq!(campaign.chain.scope, Scope::Full { why: String::new() });
    assert_eq!(campaign.survivors[0].found_on, None);
    assert_eq!(campaign.files, None);
    // Judged as it always was, on its own count: one open of three tried.
    let owed = mutants::owed(&campaign, &Default::default(), Rigor::Standard, 80)
        .expect("one open of three is below 80%");
    assert!(owed.contains("2 of 3 tried"), "{owed}");
    // And it counted no file, so the next campaign is full.
    let next = mutants::scope(
        Rigor::Standard,
        Replay::WhenChanged,
        Some(&Campaign {
            survivors: vec![],
            chain: Chain {
                tooling: Some("tools-1".into()),
                ..Chain::default()
            },
            ..campaign.clone()
        }),
        Ok("tools-1"),
        FORK,
        |_| None,
        |_| true,
        |_| None,
    );
    assert!(
        matches!(&next, Scope::Full { why } if why.contains("recorded no fork point")),
        "{next:?}"
    );

    let running: mutants::Running = serde_json::from_str(
        "{\"fingerprint\":\"f\",\"head\":\"h\",\"started_at\":\"s\",\"container\":\"c\",\
         \"pid\":1,\"log\":\"/l\",\"deadline_minutes\":5}",
    )
    .unwrap();
    assert_eq!(running.chain.scope, Scope::Full { why: String::new() });
}

/// What a campaign's log claims of the chain is never read: which campaign
/// found a survivor is `nunki`'s to record.
#[test]
fn a_log_cannot_say_an_earlier_campaign_found_a_survivor() {
    let survivors =
        mutants::parse("{\"id\":\"a\",\"file\":\"f\",\"line\":1,\"found_on\":\"aaaaaaaaaaaa\"}\n");
    assert_eq!(survivors[0].found_on, None);
}

/// A finished partial campaign read back in its slot: what the monitor and
/// `nunki mission mutants` print, chain and all — and one whose chain broke
/// under it is forgotten and said, never asked about again and never
/// recorded alone.
#[test]
fn a_partial_campaign_is_read_back_with_its_chain_or_forgotten_when_it_broke() {
    use nunki::engine::{ExecOutput, fake::FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let tree = slot.tree.clone();
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 2 }\n");
    git(&tree, &["commit", "-q", "-am", "L1"]);
    let first = git(&tree, &["rev-parse", "HEAD"]);
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 3 }\n");
    git(&tree, &["commit", "-q", "-am", "volet"]);
    let head = git(&tree, &["rev-parse", "HEAD"]);
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = mission.join("mutants.log");

    let read_back = |on_file: &Campaign| {
        mutants::write(&mission, on_file).unwrap();
        std::fs::write(
            &log,
            "{\"measured\":\"src/lib.rs\",\"tried\":2,\"found\":2}\n\
             {\"campaign\":\"done\",\"tried\":2,\"found\":2,\"by_file\":true}\n",
        )
        .unwrap();
        mutants::write_running(
            &project.hq_root,
            &slot.name,
            &mutants::Running {
                off_mission: None,
                chain: Chain {
                    sample: None,
                    fork: Some(FORK.into()),
                    handed: Some(vec!["src/lib.rs".into()]),
                    named: None,
                    ran: None,
                    scope: Scope::Partial {
                        since: first.clone(),
                    },
                    tooling: Some("tools-1".into()),
                    earlier: vec![],
                },
                fingerprint: "abc1234".into(),
                head: head.clone(),
                started_at: "2026-09-19T02:00:00Z".into(),
                container: "cafe1234".into(),
                pid: Some(41),
                log: log.clone(),
                deadline_minutes: 45,
            },
        )
        .unwrap();
        let engine: std::sync::Arc<dyn nunki::engine::Engine> = std::sync::Arc::new(
            stops_whole(FakeEngine::default())
                .with_liveness("cafe1234", nunki::engine::Liveness::Running)
                .with_exec(ExecOutput {
                    status: 0,
                    stdout: "nunki-run-ended\n".into(),
                    stderr: String::new(),
                }),
        );
        let progress = mutants::read_back(&project, &slot, engine, &mission)
            .unwrap()
            .expect("a campaign is filed");
        assert!(
            mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .is_none(),
            "an ended campaign is forgotten"
        );
        progress
    };

    // Continuing the campaign on file: recorded, and said campaign by
    // campaign, then as the one campaign gate 7 judges.
    match read_back(&on_file_at(&first, vec![], Some(12))) {
        mutants::Progress::Finished { survivors, chain } => {
            assert_eq!(survivors, 0);
            assert_eq!(chain.len(), 3, "{chain:?}");
            assert!(chain[0].starts_with("full at "), "{chain:?}");
            assert!(chain[0].ends_with("tried 12"), "{chain:?}");
            assert!(chain[1].starts_with("partial since "), "{chain:?}");
            assert!(chain[1].ends_with("tried 2"), "{chain:?}");
            assert!(
                chain[2].starts_with("judged as one campaign at "),
                "{chain:?}"
            );
            assert!(
                chain[2].contains("over 1 file(s) — tried 2, killed 2"),
                "{chain:?}"
            );
        }
        other => panic!("a finished partial campaign was read as {other:?}"),
    }

    // The campaign on file is another: lost, said, and nothing written.
    let other = on_file_at(&head, vec![], Some(5));
    match read_back(&other) {
        mutants::Progress::Lost(why) => {
            assert!(why.contains("is not recorded alone"), "{why}");
            assert!(why.contains("--again"), "{why}");
        }
        other => panic!("a broken chain was read as {other:?}"),
    }
    assert_eq!(mutants::read(&mission).unwrap(), Some(other));
}

/// Per-file counts, each measured on `on`.
fn counts(on: &str, files: &[(&str, u32)]) -> std::collections::BTreeMap<String, Measured> {
    files
        .iter()
        .map(|(file, tried)| {
            (
                file.to_string(),
                Measured {
                    tried: *tried,
                    found: None,
                    on: on.into(),
                },
            )
        })
        .collect()
}

// ---------------------------------------------------------------------------
// The chain, file by file (HQ review of c4f2533): a partial campaign is the
// full campaign restricted to the files whose content changed; an unchanged
// file keeps its counts and survivors as they were; gate 7 judges once, on
// the reconstruction. No diff hunk and no span is ever read.
// ---------------------------------------------------------------------------

/// A repository at a first commit holding `before`, then a second where
/// `after` writes (or, for `None`, removes) files; and both commits.
fn two_commits(
    dir: &Path,
    before: &[(&str, &str)],
    after: &[(&str, Option<&str>)],
) -> (PathBuf, String, String) {
    let tree = repo(dir);
    for (path, body) in before {
        write(&tree, path, body);
    }
    git(&tree, &["add", "-A"]);
    git(
        &tree,
        &["commit", "-q", "-m", "the first campaign's commit"],
    );
    let first = git(&tree, &["rev-parse", "HEAD"]);
    for (path, body) in after {
        match body {
            Some(body) => write(&tree, path, body),
            None => {
                git(&tree, &["rm", "-q", path]);
            }
        }
    }
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "a volet"]);
    let second = git(&tree, &["rev-parse", "HEAD"]);
    (tree, first, second)
}

/// A full campaign on file at `head` with `survivors` and these per-file
/// counts, its total their sum.
fn on_file_with(head: &str, survivors: Vec<Survivor>, files: &[(&str, u32)]) -> Campaign {
    let files = counts(head, files);
    Campaign {
        tried: mutants::tried_in(&files),
        files: Some(files),
        ..on_file_at(head, survivors, None)
    }
}

/// What a campaign's log says: its survivors, each file's count, and the
/// terminal line that says it counted each file.
fn counted_log(survivors: &[Survivor], files: &[(&str, u32)]) -> String {
    let mut log: String = survivors
        .iter()
        .map(|s| format!("{}\n", serde_json::to_string(s).unwrap()))
        .collect();
    for (file, tried) in files {
        log.push_str(&format!(
            "{{\"measured\":\"{file}\",\"tried\":{tried},\"found\":{tried}}}\n"
        ));
    }
    let total: u32 = files.iter().map(|(_, t)| t).sum();
    log.push_str(&format!(
        "{{\"campaign\":\"done\",\"tried\":{total},\"found\":{total},\"by_file\":true}}\n"
    ));
    log
}

/// Record `log` as a partial campaign since `since`, at `head`, over the
/// campaign on file; what is on file afterwards.
fn recorded_partial(
    dir: &Path,
    tree: &Path,
    since: &str,
    head: &str,
    previous: &Campaign,
    log: &str,
) -> Campaign {
    let mission = dir.join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    mutants::write(&mission, previous).unwrap();
    // Handed what a launch hands it: the files changed since.
    let handed = mutants::changed_between(tree, since, head)
        .unwrap()
        .into_iter()
        .collect();
    let chain = Chain {
        scope: Scope::Partial {
            since: since.into(),
        },
        tooling: Some("tools-1".into()),
        fork: Some(FORK.into()),
        handed: Some(handed),
        ..Chain::default()
    };
    mutants::record_finished_with_registry(
        &mission,
        &dir.join("hq"),
        tree,
        "fp-volet",
        head,
        log,
        &chain,
    )
    .unwrap();
    mutants::read(&mission).unwrap().unwrap()
}

const A: &str = "pub fn a(n: u8) -> bool {\n    n > 4\n}\n";
const B: &str = "pub fn b(n: u8) -> u8 {\n    n * 2\n}\n";

/// A file unchanged since the previous campaign keeps its survivors as they
/// were — same file, same lines — and what the HQ said on them comes back
/// only as carry gives it: a ruling as a proposal marked carried, a
/// refusal as a refusal, a carried proposal still pending as itself. Nothing
/// is ruled by the chain.
#[test]
fn an_unchanged_file_keeps_its_survivors_and_what_the_hq_said_as_carry_gives_it() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let mut ruled = at("b-ruled", "src/b.rs", 2, Some(2));
    ruled.outcome = Some(Triage::Equivalent {
        why: "nothing reads it".into(),
        carried_from: None,
    });
    let mut refused = at("b-refused", "src/b.rs", 2, Some(2));
    refused.refused = Some(mutants::Refusal {
        proposed: "same".into(),
        because: "a test can see it".into(),
    });
    let mut pending = at("b-pending", "src/b.rs", 1, Some(3));
    pending.outcome = Some(Triage::ProposedByNunki {
        why: "ruled before".into(),
        from: mutants::ProposedFrom::Carried {
            commit: "0123456789ab".into(),
        },
    });
    let previous = on_file_with(
        &first,
        vec![ruled, refused, pending.clone()],
        &[("src/a.rs", 5), ("src/b.rs", 4)],
    );
    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(&[], &[("src/a.rs", 5)]),
    );
    let by_id = |id: &str| {
        campaign
            .survivors
            .iter()
            .find(|s| s.id == id)
            .unwrap_or_else(|| panic!("{id} was dropped: {campaign:?}"))
    };
    let kept = by_id("b-ruled");
    assert_eq!((kept.line, kept.end_line), (2, Some(2)));
    assert_eq!(kept.found_on.as_deref(), Some(first.as_str()));
    assert_eq!(
        kept.outcome,
        Some(Triage::ProposedByNunki {
            why: "nothing reads it".into(),
            from: mutants::ProposedFrom::Carried {
                commit: first.clone()
            },
        }),
        "a ruling comes back as a carried proposal, never as a ruling"
    );
    let kept = by_id("b-refused");
    assert_eq!(kept.refused.as_ref().unwrap().because, "a test can see it");
    assert_eq!(kept.outcome, None);
    assert_eq!(by_id("b-pending").outcome, pending.outcome);
    // And its count stands, measured by the campaign that measured it.
    let files = campaign.files.as_ref().unwrap();
    assert_eq!(files["src/b.rs"].tried, 4);
    assert_eq!(files["src/b.rs"].on, first);
}

/// A file whose content changed is the new campaign's, whole: its survivors
/// and its count come from it alone, and the old ones are gone. The record
/// says what the partial campaign itself tried, and the chain before it.
#[test]
fn a_changed_files_survivors_and_count_come_only_from_the_new_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let previous = on_file_with(
        &first,
        vec![
            at("a-old", "src/a.rs", 2, Some(2)),
            at("b-old", "src/b.rs", 2, Some(2)),
        ],
        &[("src/a.rs", 20), ("src/b.rs", 10)],
    );
    let new = at("a-new", "src/a.rs", 2, Some(2));
    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(std::slice::from_ref(&new), &[("src/a.rs", 6)]),
    );
    let ids: Vec<&str> = campaign.survivors.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["a-new", "b-old"]);
    let files = campaign.files.as_ref().unwrap();
    assert_eq!(files["src/a.rs"].tried, 6);
    assert_eq!(files["src/a.rs"].on, second);
    assert_eq!(files["src/b.rs"].tried, 10);
    assert_eq!(campaign.tried, Some(16), "the reconstruction: 6 + 10");
    assert_eq!(
        campaign.chain.ran,
        Some(6),
        "what this campaign itself tried"
    );
    assert_eq!(campaign.chain.earlier.len(), 1);
    assert_eq!(campaign.chain.earlier[0].head, first);
    assert_eq!(campaign.chain.earlier[0].tried, Some(30));
}

/// A file removed takes its survivors and its count with it; a file renamed
/// is its old path removed and its new one added, measured by the new
/// campaign.
#[test]
fn a_removed_or_renamed_file_takes_its_survivors_and_count_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[
            ("src/a.rs", A),
            ("src/b.rs", B),
            ("src/c.rs", "pub fn c() {}\n"),
        ],
        &[
            ("src/a.rs", None),
            ("src/c.rs", None),
            ("src/d.rs", Some("pub fn c() {}\n")),
        ],
    );
    let previous = on_file_with(
        &first,
        vec![
            at("a", "src/a.rs", 2, Some(2)),
            at("b", "src/b.rs", 2, Some(2)),
            at("c", "src/c.rs", 1, Some(1)),
        ],
        &[("src/a.rs", 5), ("src/b.rs", 4), ("src/c.rs", 3)],
    );
    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(&[], &[("src/d.rs", 3)]),
    );
    let ids: Vec<&str> = campaign.survivors.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["b"]);
    let files = campaign.files.as_ref().unwrap();
    assert_eq!(files.keys().collect::<Vec<_>>(), ["src/b.rs", "src/d.rs"]);
    assert_eq!(campaign.tried, Some(7));
}

/// HQ review of c4f2533, defect 1: a removed line that reads like a file
/// header — `-- a/src/b.rs` in another file, which a `-U0` diff prints as
/// `--- a/src/b.rs` — charged that file's hunks to `src/b.rs` and dropped its
/// survivor, never mutated again. No diff text is read now: `src/b.rs` did
/// not change, and its survivor stays.
#[test]
fn a_removed_line_shaped_like_a_file_header_drops_no_other_files_survivor() {
    let dir = tempfile::tempdir().unwrap();
    // Removed first, so the real change after it is a hunk git prints below
    // it: c4f2533 charged that hunk to `src/b.rs`, and the survivor whose
    // span covers its lines was dropped (reproduced on c4f2533).
    let hostile = "-- a/src/b.rs\npub fn a(n: u8) -> bool {\n    n > 4\n}\n";
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", hostile), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let diff = git(&tree, &["diff", "-U0", "--no-renames", &first, &second]);
    assert!(
        diff.contains("\n--- a/src/b.rs\n"),
        "the hostile line: {diff}"
    );
    let previous = on_file_with(
        &first,
        vec![at("b", "src/b.rs", 1, Some(3))],
        &[("src/a.rs", 5), ("src/b.rs", 4)],
    );
    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(&[], &[("src/a.rs", 5)]),
    );
    assert!(
        campaign.survivors.iter().any(|s| s.id == "b"),
        "{campaign:?}"
    );
}

/// HQ review of c4f2533, defect 2: a survivor whose span is unknown
/// (`end_line` 0) was dropped whatever changed, even in a file that did not
/// change at all. In an unchanged file it stays.
#[test]
fn a_survivor_whose_span_is_unknown_is_kept_in_an_unchanged_file() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let previous = on_file_with(
        &first,
        vec![at("b-unknown-span", "src/b.rs", 2, Some(0))],
        &[("src/a.rs", 5), ("src/b.rs", 4)],
    );
    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(&[], &[("src/a.rs", 5)]),
    );
    let kept = campaign
        .survivors
        .iter()
        .find(|s| s.id == "b-unknown-span")
        .expect("kept");
    assert_eq!(kept.end_line, Some(0));
}

/// HQ review of c4f2533, defect 3: the chain double counted. The first
/// campaign tried 100 and left 20 open, 80%; a volet re-mutates the 50
/// mutants of a file where all were killed, and that file now has 60, of
/// which 10 survive. Judged each on its own, both campaigns pass 80% —
/// that was c4f2533. One full campaign at `HEAD` would try 110 and leave 30
/// open: 72%, red. Gate 7 judges that, once.
#[test]
fn re_mutating_well_killed_code_cannot_pad_the_share() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let open_in = |file: &str, n: u32| -> Vec<Survivor> {
        (0..n)
            .map(|i| at(&format!("{file}-{i}"), file, i + 1, Some(i + 1)))
            .collect()
    };
    let previous = on_file_with(
        &first,
        open_in("src/b.rs", 20),
        &[("src/a.rs", 50), ("src/b.rs", 50)],
    );
    let coders = Default::default();
    assert_eq!(mutants::owed(&previous, &coders, Rigor::Standard, 80), None);
    // Each on its own, as c4f2533 judged them: both pass.
    assert!(mutants::share_reached(80, 100, 80));
    assert!(mutants::share_reached(50, 60, 80));

    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(&open_in("src/a.rs", 10), &[("src/a.rs", 60)]),
    );
    assert_eq!(campaign.tried, Some(110));
    assert_eq!(campaign.survivors.len(), 30);
    let owed =
        mutants::owed(&campaign, &coders, Rigor::Standard, 80).expect("80 of 110 is below 80%");
    assert!(owed.contains("80 of 110 tried"), "{owed}");
}

/// HQ review of c4f2533, defect 4: a kept survivor whose id the new campaign
/// also printed was dropped as a duplicate. A kept survivor is never
/// discarded: the new campaign's survivors are its changed files', and one
/// it names in a file that did not change is a campaign whose counts cannot
/// be trusted — every survivor stays listed, with no count, judged as
/// `critical` judges.
#[test]
fn a_kept_survivor_is_never_discarded_for_a_new_one_with_its_id() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let kept = at(
        "src/b.rs:2:7: replace * with + in b",
        "src/b.rs",
        2,
        Some(2),
    );
    let previous = on_file_with(
        &first,
        vec![kept.clone()],
        &[("src/a.rs", 5), ("src/b.rs", 4)],
    );
    let campaign = recorded_partial(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &counted_log(std::slice::from_ref(&kept), &[("src/a.rs", 5)]),
    );
    assert_eq!(
        campaign
            .survivors
            .iter()
            .filter(|s| s.id == kept.id)
            .count(),
        2,
        "{campaign:?}"
    );
    assert_eq!(campaign.tried, None);
    assert_eq!(campaign.files, None);
}

/// A partial campaign whose own counts cannot be trusted — no per-file
/// count, counts that do not add up, a count for a file that did not change
/// — is recorded with every survivor and no count: judged as `critical`
/// judges, and the next campaign full.
#[test]
fn a_partial_campaign_whose_counts_cannot_be_trusted_is_recorded_without_a_count() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let previous = on_file_with(
        &first,
        vec![at("b", "src/b.rs", 2, Some(2))],
        &[("src/a.rs", 5), ("src/b.rs", 4)],
    );
    let new = at("a", "src/a.rs", 2, Some(2));
    let unflagged = format!(
        "{}\n{{\"measured\":\"src/a.rs\",\"tried\":5}}\n{{\"campaign\":\"done\",\"tried\":5}}\n",
        serde_json::to_string(&new).unwrap()
    );
    let short = counted_log(std::slice::from_ref(&new), &[("src/a.rs", 5)]).replace(
        "\"tried\":5,\"found\":5,\"by_file\"",
        "\"tried\":6,\"found\":5,\"by_file\"",
    );
    let elsewhere = counted_log(
        std::slice::from_ref(&new),
        &[("src/a.rs", 3), ("src/b.rs", 2)],
    );
    for (case, log) in [
        ("no per-file count", unflagged),
        ("counts that do not add up", short),
        ("a count for an unchanged file", elsewhere),
    ] {
        let at_dir = dir.path().join(case.replace(' ', "-"));
        let campaign = recorded_partial(&at_dir, &tree, &first, &second, &previous, &log);
        assert_eq!(campaign.tried, None, "{case}");
        assert_eq!(campaign.files, None, "{case}");
        let ids: Vec<&str> = campaign.survivors.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["a", "b"], "{case}");
    }
}

/// Per-file counts are read only from a log that says it gave them, and
/// only when they can be trusted: each file once, `found` for all or none,
/// adding up to the terminal line's totals.
#[test]
fn per_file_counts_are_read_only_when_they_add_up() {
    let read = |log: &str| mutants::by_file(log, "h");
    let good = "{\"measured\":\"src/a.rs\",\"tried\":3,\"found\":4}\n\
                {\"measured\":\"src/b.rs\",\"tried\":2,\"found\":2}\n\
                {\"campaign\":\"done\",\"tried\":5,\"found\":6,\"by_file\":true}\n";
    let files = read(good).expect("they add up");
    assert_eq!(
        files["src/a.rs"],
        Measured {
            tried: 3,
            found: Some(4),
            on: "h".into()
        }
    );
    assert_eq!(files.len(), 2);
    // Nothing mutable: an empty set of counts, which is a count.
    assert_eq!(
        read("{\"campaign\":\"done\",\"tried\":0,\"found\":0,\"by_file\":true}\n"),
        Some(Default::default())
    );
    // Nothing mutable, and no `found` said at all.
    assert_eq!(
        read("{\"campaign\":\"done\",\"tried\":0,\"by_file\":true}\n"),
        Some(Default::default())
    );
    // Without `found` anywhere.
    assert!(read(
        "{\"measured\":\"src/a.rs\",\"tried\":3}\n{\"campaign\":\"done\",\"tried\":3,\"by_file\":true}\n"
    )
    .is_some());
    for bad in [
        // The script did not say it counted each file.
        good.replace(",\"by_file\":true", ""),
        // Not finished.
        good.lines().take(2).collect::<Vec<_>>().join("\n"),
        // A file twice.
        good.replace("src/b.rs", "src/a.rs"),
        // A file twice, the sums still right once one line overwrites the
        // other: only naming it twice tells.
        "{\"measured\":\"src/a.rs\",\"tried\":0,\"found\":0}\n\
         {\"measured\":\"src/a.rs\",\"tried\":5,\"found\":5}\n\
         {\"campaign\":\"done\",\"tried\":5,\"found\":5,\"by_file\":true}\n"
            .to_string(),
        // Tried does not add up.
        good.replace("\"tried\":5,", "\"tried\":6,"),
        // Found does not add up.
        good.replace("\"found\":6,", "\"found\":7,"),
        // Found for one file and not the other.
        good.replace(",\"found\":2}", "}"),
        // Found per file, none in total.
        good.replace("\"found\":6,", ""),
        // Found in total, none per file.
        good.replace(",\"found\":4}", "}")
            .replace(",\"found\":2}", "}"),
    ] {
        assert_eq!(read(&bad), None, "{bad}");
    }
}

/// HQ review of 00f8e51: a per-file count is trusted only under a path the
/// campaign was handed. The reviewer's case: a template that keyed `tried`
/// by the text before the first colon counted `src/co:lon.rs` as `src/co`,
/// and `src/co` stayed in the chain for ever. Its counts add up — so
/// `by_file` alone takes them — and they are not trusted: the campaign is
/// recorded without them, and the next one is full.
#[test]
fn a_count_under_a_path_the_campaign_was_not_handed_makes_the_next_campaign_full() {
    let log = "{\"measured\":\"src/co\",\"tried\":3,\"found\":0}\n\
               {\"measured\":\"src/co:lon.rs\",\"tried\":0,\"found\":3}\n\
               {\"campaign\":\"done\",\"tried\":3,\"found\":3,\"by_file\":true}\n";
    assert!(mutants::by_file(log, "h").is_some(), "the counts add up");
    let handed = vec!["src/co:lon.rs".to_string()];
    assert_eq!(mutants::trusted_files(log, "h", Some(&handed)), None);
    assert_eq!(
        mutants::trusted_files(log, "h", None),
        None,
        "handed unknown"
    );
    let fine = "{\"measured\":\"src/co:lon.rs\",\"tried\":3,\"found\":3}\n\
                {\"campaign\":\"done\",\"tried\":3,\"found\":3,\"by_file\":true}\n";
    assert!(mutants::trusted_files(fine, "h", Some(&handed)).is_some());

    // Recorded so, and the next campaign full.
    let dir = tempfile::tempdir().unwrap();
    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let chain = Chain {
        tooling: Some("tools-1".into()),
        fork: Some(FORK.into()),
        handed: Some(handed),
        ..Chain::default()
    };
    let tree = repo(dir.path());
    let head = git(&tree, &["rev-parse", "HEAD"]);
    mutants::record_finished_with_registry(
        &mission,
        &dir.path().join("hq"),
        &tree,
        "fp",
        &head,
        log,
        &chain,
    )
    .unwrap();
    let campaign = mutants::read(&mission).unwrap().unwrap();
    assert_eq!(campaign.files, None);
    assert_eq!(campaign.tried, Some(3), "the total stands, judged as ever");
    let next = mutants::scope(
        Rigor::Standard,
        Replay::WhenChanged,
        Some(&campaign),
        Ok("tools-1"),
        FORK,
        |_| None,
        |_| true,
        |_| None,
    );
    assert!(
        matches!(&next, Scope::Full { why } if why.contains("did not count each file")),
        "{next:?}"
    );
}

/// HQ review of 00f8e51: a count kept from the previous campaign must name
/// a file the branch touches at `HEAD`, present there. A key that names no
/// such file — `src/co`, which never existed, or a file the branch no
/// longer touches — makes the campaign full, and says which.
#[test]
fn a_kept_count_that_names_no_touched_file_makes_the_campaign_full() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, _second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let touched = vec!["src/a.rs".to_string(), "src/b.rs".to_string()];
    let carried = |files: &[(&str, u32)], touched: &[String]| {
        mutants::uncarried(&tree, &on_file_with(&first, vec![], files), touched)
    };
    // Every kept key a touched file at HEAD: carried.
    assert_eq!(carried(&[("src/a.rs", 5), ("src/b.rs", 4)], &touched), None);
    // A changed file's key is not kept, so it is not asked about.
    assert_eq!(carried(&[("src/a.rs", 5)], &touched[1..]), None);
    // A key no file answers to.
    let why = carried(&[("src/b.rs", 4), ("src/co", 3)], &touched).expect("not carried");
    assert!(why.contains("src/co, which it counted"), "{why}");
    // A key the touched list names — it lists every path the branch's
    // commits name, removed ones included — but no file at HEAD.
    let with_co: Vec<String> = touched
        .iter()
        .cloned()
        .chain(["src/co".to_string()])
        .collect();
    let why = carried(&[("src/b.rs", 4), ("src/co", 3)], &with_co).expect("not carried");
    assert!(why.contains("src/co, which it counted"), "{why}");
    // A file present and unchanged, which the branch no longer touches.
    let why = carried(&[("src/b.rs", 4)], &touched[..1]).expect("not carried");
    assert!(why.contains("src/b.rs, which it counted"), "{why}");
    // A previous commit nobody can diff against.
    let gone = Campaign {
        head: "0123456789abcdef0123456789abcdef01234567".into(),
        ..on_file_with(&first, vec![], &[("src/b.rs", 4)])
    };
    let why = mutants::uncarried(&tree, &gone, &touched).expect("not carried");
    assert!(why.contains("could not be listed"), "{why}");

    // And through `scope`, a full campaign with the reason.
    let previous = on_file_with(&first, vec![], &[("src/b.rs", 4), ("src/co", 3)]);
    let next = mutants::scope(
        Rigor::Standard,
        Replay::WhenChanged,
        Some(&previous),
        Ok("tools-1"),
        FORK,
        |_| None,
        |_| true,
        |p| mutants::uncarried(&tree, p, &touched),
    );
    assert!(
        matches!(&next, Scope::Full { why } if why.contains("cannot be carried: src/co")),
        "{next:?}"
    );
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

// ---------------------------------------------------------------------------
// The final campaign of a `critical` mission (SPEC 4.4, 4.5).
// ---------------------------------------------------------------------------

/// The chain holds to the end: a partial campaign on file on the same
/// content answers, at the final stage as anywhere, and a campaign on other
/// content does not.
#[test]
fn a_partial_campaign_on_the_same_content_is_not_run_again() {
    let dir = tempfile::tempdir().unwrap();
    on_file(dir.path(), "abc", 0);
    let mut partial = mutants::read(dir.path()).unwrap().unwrap();
    partial.chain.scope = Scope::Partial {
        since: "e".repeat(40),
    };
    mutants::write(dir.path(), &partial).unwrap();
    assert_eq!(
        mutants::already_answered(dir.path(), "abc", Replay::WhenChanged, 45).unwrap(),
        Some(mutants::Progress::Fresh { survivors: 0 }),
        "a partial campaign on the same content was run again"
    );
    assert_eq!(
        mutants::already_answered(dir.path(), "def", Replay::WhenChanged, 45).unwrap(),
        None
    );
}

// ---------------------------------------------------------------------------
// A campaign stopped short: at its deadline, or called off by the HQ.
// ---------------------------------------------------------------------------

/// What a stopped campaign's log holds: two survivors reported, progress
/// around them, and no terminal line.
const HALF_A_CAMPAIGN: &str = "Found 120 mutants to test\n\
     {\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"replace one\"}\n\
     12/120 mutants tested\n\
     {\"id\":\"b\",\"file\":\"src/lib.rs\",\"line\":7,\"description\":\"delete !\"}\n";

/// A campaign filed as in flight on the slot, started long ago with a
/// `deadline` in minutes, its log holding `log`; and the engine that says it
/// is `liveness`, and running when asked.
fn in_flight(
    project: &nunki::project::Project,
    slot: &nunki::slot::Slot,
    mission: &Path,
    log: &str,
    deadline: u32,
    liveness: nunki::engine::Liveness,
    answer: &str,
) -> std::sync::Arc<dyn nunki::engine::Engine> {
    in_flight_left(
        project,
        slot,
        mission,
        log,
        deadline,
        liveness,
        answer,
        "nunki-left",
    )
}

/// `engine`, whose container answers the stop of a campaign and the check
/// after it: nothing signalled, nothing left. What a campaign whose script
/// has ended needs before it is read back and forgotten.
fn stops_whole(engine: nunki::engine::fake::FakeEngine) -> nunki::engine::fake::FakeEngine {
    engine
        .with_exec_when("nunki-reaped", container_says("nunki-reaped"))
        .with_exec_when("nunki-left", container_says("nunki-left"))
}

/// What the container answers to a script, with a status of 0.
fn container_says(stdout: &str) -> nunki::engine::ExecOutput {
    nunki::engine::ExecOutput {
        status: 0,
        stdout: format!("{stdout}\n"),
        stderr: String::new(),
    }
}

/// [`in_flight`], with the check after a stop answering `left` — what still
/// carries the campaign's tag. The stop itself says it signalled 41 and 57,
/// the script and what it started. The agent's container is the campaign's,
/// so a refresh of the copy does not lift anything.
#[allow(clippy::too_many_arguments)]
fn in_flight_left(
    project: &nunki::project::Project,
    slot: &nunki::slot::Slot,
    mission: &Path,
    log: &str,
    deadline: u32,
    liveness: nunki::engine::Liveness,
    answer: &str,
    left: &str,
) -> std::sync::Arc<nunki::engine::fake::FakeEngine> {
    in_flight_with(
        project,
        slot,
        mission,
        log,
        deadline,
        liveness,
        answer,
        nunki::engine::fake::FakeEngine::default()
            .with_exec_when("nunki-reaped", container_says("nunki-reaped 41 57"))
            .with_exec_when("nunki-left", container_says(left)),
    )
}

/// The record of a campaign in flight, filed, and `engine` made to answer
/// for its container.
#[allow(clippy::too_many_arguments)]
fn in_flight_with(
    project: &nunki::project::Project,
    slot: &nunki::slot::Slot,
    mission: &Path,
    log: &str,
    deadline: u32,
    liveness: nunki::engine::Liveness,
    answer: &str,
    engine: nunki::engine::fake::FakeEngine,
) -> std::sync::Arc<nunki::engine::fake::FakeEngine> {
    use nunki::engine::ExecOutput;

    let profile = nunki::run::profile_path(project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(
        &profile,
        "services:\n  firewall: {}\n  agent: {}\n  proof: {}\n",
    )
    .unwrap();
    std::fs::create_dir_all(mission).unwrap();
    let file = mission.join("mutants.log");
    std::fs::write(&file, log).unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: "def5678".into(),
            started_at: "2026-09-18T22:52:37Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: file,
            deadline_minutes: deadline,
        },
    )
    .unwrap();
    std::sync::Arc::new(
        engine
            .with_container(nunki::compose::PROOF_SERVICE, "cafe1234")
            .with_liveness("cafe1234", liveness)
            .with_exec(ExecOutput {
                status: 0,
                stdout: format!("{answer}\n"),
                stderr: String::new(),
            }),
    )
}

/// The HQ's ruling on survivor `a`, on a finished campaign of other content
/// already on file: what a stopped campaign carries, as any replay does.
fn hq_ruled_on_a(mission: &Path) {
    mutants::write(
        mission,
        &Campaign {
            stopped: None,
            fingerprint: "0ld0000".into(),
            head: "0ld0000".into(),
            date: "2026-09-01T00:00:00Z".into(),
            survivors: vec![ruled(
                Survivor {
                    file: "src/lib.rs".into(),
                    ..one("a", 3, "replace one")
                },
                "dead code",
            )],
            tried: Some(10),
            files: None,
            chain: Default::default(),
        },
    )
    .unwrap();
}

/// A campaign past its deadline is stopped, and what the tool had already
/// reported is recorded — as from an incomplete campaign, with the HQ's
/// rulings carried as on any replay — rather than left inside a log where
/// nobody reads it. The campaign is forgotten as in flight.
#[test]
fn a_campaign_stopped_at_its_deadline_keeps_the_survivors_it_had_reported() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        45,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
    );
    hq_ruled_on_a(&mission);

    let progress = mutants::read_back(&project, &slot, engine, &mission)
        .unwrap()
        .unwrap();

    assert_eq!(
        progress,
        mutants::Progress::Overrun {
            minutes: 45,
            survivors: 2,
            reset: mutants::Reset::Done,
        }
    );
    let campaign = mutants::read(&mission).unwrap().unwrap();
    assert_eq!(
        campaign.stopped,
        Some(mutants::Stopped::Deadline { minutes: 45 })
    );
    assert_eq!(campaign.fingerprint, "abc1234");
    assert_eq!(campaign.head, "def5678");
    let ids: Vec<&str> = campaign.survivors.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(
        campaign.tried, None,
        "a share of part of a campaign was kept"
    );
    assert!(
        matches!(
            campaign.survivors[0].outcome,
            Some(Triage::ProposedByNunki { .. })
        ),
        "the HQ's ruling on `a` was not carried: {:?}",
        campaign.survivors[0]
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
}

/// Inside its deadline, the same campaign is running and nothing is
/// recorded: the control for the test above.
#[test]
fn a_campaign_inside_its_deadline_is_left_running_and_recorded_nowhere() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
    );

    let progress = mutants::read_back(&project, &slot, engine, &mission)
        .unwrap()
        .unwrap();

    assert!(
        matches!(progress, mutants::Progress::Running { .. }),
        "{progress:?}"
    );
    assert_eq!(mutants::read(&mission).unwrap(), None);
}

/// An incomplete campaign never passes gate 7's rule, whatever its counts
/// say — and so never lets `nunki push` through, nor the next campaign be
/// partial on it.
#[test]
fn an_incomplete_campaign_always_owes_something() {
    let finished = Campaign {
        stopped: None,
        fingerprint: "abc".into(),
        head: "abc".into(),
        date: "2026-09-01T00:00:00Z".into(),
        survivors: vec![],
        tried: Some(1000),
        files: None,
        chain: Default::default(),
    };
    for rigor in [
        nunki::mission::Rigor::Standard,
        nunki::mission::Rigor::Critical,
    ] {
        assert_eq!(
            mutants::owed(&finished, &Default::default(), rigor, 80),
            None
        );
        let stopped = Campaign {
            stopped: Some(mutants::Stopped::Deadline { minutes: 45 }),
            ..finished.clone()
        };
        let owed = mutants::owed(&stopped, &Default::default(), rigor, 80)
            .expect("an incomplete campaign passed gate 7's rule");
        assert!(owed.contains("45-minute deadline"), "{owed}");
    }
}

/// A campaign stopped short on this content is not launched again over
/// itself: the launcher answers with what it is, as gate 7 does — unless the
/// human asks `--again`, or the deadline it was stopped at has been raised.
#[test]
fn an_incomplete_campaign_is_answered_until_its_bound_is_raised() {
    use mutants::Replay;

    let dir = tempfile::tempdir().unwrap();
    on_file(dir.path(), "abc", 2);
    let mut campaign = mutants::read(dir.path()).unwrap().unwrap();
    campaign.stopped = Some(mutants::Stopped::Deadline { minutes: 45 });
    mutants::write(dir.path(), &campaign).unwrap();

    assert_eq!(
        mutants::already_answered(dir.path(), "abc", Replay::WhenChanged, 45).unwrap(),
        Some(mutants::Progress::Incomplete {
            survivors: 2,
            stopped: mutants::Stopped::Deadline { minutes: 45 }
        })
    );
    assert_eq!(
        mutants::already_answered(dir.path(), "abc", Replay::WhenChanged, 46).unwrap(),
        None,
        "a raised deadline owes the campaign again"
    );
    assert_eq!(
        mutants::already_answered(dir.path(), "abc", Replay::Now, 45).unwrap(),
        None
    );

    campaign.stopped = Some(mutants::Stopped::Cancelled {
        because: "wasted".into(),
    });
    mutants::write(dir.path(), &campaign).unwrap();
    assert!(
        matches!(
            mutants::already_answered(dir.path(), "abc", Replay::WhenChanged, 90).unwrap(),
            Some(mutants::Progress::Incomplete { .. })
        ),
        "a deadline raised since does not restart a campaign the HQ called off"
    );
}

/// The HQ calls off a campaign in flight: it is stopped, what it had found
/// is recorded as incomplete with the HQ's reason, and the reason is written
/// to `FOLLOWUP_HQ.md`.
#[test]
fn the_hq_calls_off_a_campaign_and_its_reason_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
    );

    let cancelled = mutants::cancel_and_say(
        &project,
        &slot,
        engine,
        &paths,
        "Alex Martin",
        "the coder rewrites src/lib.rs in the next volet",
    )
    .unwrap();

    assert_eq!(
        cancelled,
        mutants::Cancelled::Stopped {
            survivors: 2,
            reset: mutants::Reset::Done
        }
    );
    let campaign = mutants::read(&paths.dir).unwrap().unwrap();
    assert_eq!(
        campaign.stopped,
        Some(mutants::Stopped::Cancelled {
            because: "the coder rewrites src/lib.rs in the next volet".into()
        })
    );
    assert_eq!(campaign.survivors.len(), 2);
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
    let followup = std::fs::read_to_string(&paths.followup).unwrap();
    assert!(
        followup.contains("Alex Martin called off the mutation campaign"),
        "{followup}"
    );
    assert!(
        followup.contains("the coder rewrites src/lib.rs in the next volet"),
        "{followup}"
    );
    let said = mutants::cancelled_said(&cancelled);
    assert!(said.contains("2 survivor(s)"), "{said}");
    assert!(said.contains("iterate --because"), "{said}");
}

/// Nothing to call off, a reason that says nothing, a paused container: each
/// refused or said, and nothing recorded or written.
#[test]
fn calling_off_a_campaign_refuses_what_it_cannot_honestly_do() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    std::fs::create_dir_all(&paths.dir).unwrap();

    // Nothing in flight.
    let none = mutants::cancel_and_say(
        &project,
        &slot,
        std::sync::Arc::new(FakeEngine::default()),
        &paths,
        "Alex Martin",
        "wasted",
    )
    .unwrap();
    assert_eq!(none, mutants::Cancelled::Nothing);
    assert!(mutants::cancelled_said(&none).contains("nothing to call off"));

    // A blank reason.
    let engine = in_flight(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
    );
    let err =
        mutants::cancel_and_say(&project, &slot, engine, &paths, "Alex Martin", "  ").unwrap_err();
    assert!(matches!(err, mutants::MutantsError::NoReason), "{err}");

    // Paused: the signal would not reach it.
    let engine = in_flight(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Paused,
        "nunki-run-running",
    );
    let err = mutants::cancel_and_say(&project, &slot, engine, &paths, "Alex Martin", "wasted")
        .unwrap_err();
    assert!(matches!(err, mutants::MutantsError::Paused), "{err}");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "a paused campaign was forgotten while it still holds the copy"
    );

    assert_eq!(mutants::read(&paths.dir).unwrap(), None);
    assert!(!paths.followup.exists());
}

/// A campaign that has already ended when the HQ calls it off is read back
/// as any call would: its result is kept, and nothing is called off.
#[test]
fn calling_off_a_campaign_that_already_ended_keeps_its_result() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight(
        &project,
        &slot,
        &paths.dir,
        "{\"campaign\":\"done\",\"tried\":3}\n",
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-ended",
    );

    let cancelled =
        mutants::cancel_and_say(&project, &slot, engine, &paths, "Alex Martin", "wasted").unwrap();

    match &cancelled {
        mutants::Cancelled::Ended(mutants::Progress::Finished { survivors, .. }) => {
            assert_eq!(*survivors, 0)
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(mutants::read(&paths.dir).unwrap().unwrap().stopped, None);
    assert!(!paths.followup.exists());
}

/// The execs a fake engine was asked, each as its argv.
fn execs(engine: &nunki::engine::fake::FakeEngine) -> Vec<Vec<String>> {
    engine
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            nunki::engine::fake::Call::Exec(_, _, argv) => Some(argv),
            _ => None,
        })
        .collect()
}

/// Where in `execs` the script that ends with `script` was run.
fn ran(execs: &[Vec<String>], script: &str) -> Option<usize> {
    execs
        .iter()
        .position(|argv| argv.last().map(String::as_str) == Some(script))
}

/// Where the clean copy was refreshed, if it was.
fn refreshed(execs: &[Vec<String>]) -> Option<usize> {
    execs.iter().position(|argv| {
        argv.iter()
            .any(|a| a.contains("transfer.fsckObjects=true fetch"))
    })
}

/// Stopped by the campaign's tag — its log's stem, `mutants` here — then
/// asked again what carries it, and never signalled by the pid on file.
fn stopped_by_its_tag(engine: &nunki::engine::fake::FakeEngine) {
    use nunki::engine::spawn::{left_script, reap_script};

    let execs = execs(engine);
    let stop = ran(&execs, &reap_script("mutants"))
        .unwrap_or_else(|| panic!("not stopped by its tag: {execs:#?}"));
    let check = ran(&execs, &left_script("mutants"))
        .unwrap_or_else(|| panic!("never asked what was left: {execs:#?}"));
    assert!(check > stop, "asked what was left before the stop");
    assert!(
        !execs
            .iter()
            .any(|argv| argv.iter().any(|a| a.contains("kill -TERM 41"))),
        "signalled by the pid on file: {execs:#?}"
    );
}

/// `--cancel` stops the whole campaign — every process carrying its tag —
/// and not the one pid on file, which is the script's alone: told to end,
/// it leaves `cargo-mutants` and its builds reparented and rewriting the
/// copy.
#[test]
fn a_campaign_called_off_is_stopped_by_its_tag_and_not_by_its_pid() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_left(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left",
    );

    mutants::cancel_and_say(
        &project,
        &slot,
        engine.clone(),
        &paths,
        "Alex Martin",
        "wasted",
    )
    .unwrap();

    stopped_by_its_tag(&engine);
}

/// The deadline stops it the same way, through the same function.
#[test]
fn a_campaign_past_its_deadline_is_stopped_by_its_tag_and_not_by_its_pid() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        45,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left",
    );

    mutants::read_back(&project, &slot, engine.clone(), &mission).unwrap();

    stopped_by_its_tag(&engine);
}

/// And so does a profile switch, before it removes the container.
#[test]
fn a_campaign_ended_for_a_profile_switch_is_stopped_by_its_tag_and_not_by_its_pid() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left",
    );

    nunki::run::end_campaign_before_switching(&project, &slot, engine.clone(), &mission).unwrap();

    stopped_by_its_tag(&engine);
}

/// A process still carrying the campaign's tag after the stop: `--cancel`
/// fails, names it, and says that the same verb tries again — and the
/// record stays filed, so no door into the copy opens, while nothing is
/// recorded as stopped.
#[test]
fn a_campaign_called_off_that_leaves_a_process_keeps_its_record_and_every_door_shut() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_left(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left 57 63",
    );

    let err = mutants::cancel_and_say(
        &project,
        &slot,
        engine.clone(),
        &paths,
        "Alex Martin",
        "wasted",
    )
    .unwrap_err();

    let said = err.to_string();
    assert!(matches!(err, mutants::MutantsError::NotStopped(_)), "{err}");
    assert!(
        said.contains("57 63"),
        "the pids left are not named: {said}"
    );
    assert!(said.contains("again"), "{said}");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "the campaign was forgotten while something of it still runs"
    );
    let door = nunki::exec::refresh(&project, &slot, engine.clone()).unwrap_err();
    assert!(
        matches!(door, nunki::exec::ExecError::CampaignInFlight { .. }),
        "{door}"
    );
    assert_eq!(
        mutants::read(&paths.dir).unwrap(),
        None,
        "recorded as stopped"
    );
    assert!(!paths.followup.exists(), "written to FOLLOWUP_HQ.md");
    assert_eq!(refreshed(&execs(&engine)), None, "the copy was reset");
}

/// Past its deadline, the same leftover leaves the campaign in flight: said
/// so, with the pids, the record kept, nothing recorded — and the next
/// reading tries the stop again.
#[test]
fn a_campaign_past_its_deadline_that_leaves_a_process_is_still_in_flight() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        45,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left 57",
    );

    let progress = mutants::read_back(&project, &slot, engine.clone(), &mission)
        .unwrap()
        .unwrap();

    match &progress {
        mutants::Progress::Running {
            unstopped: Some(why),
            ..
        } => {
            assert!(why.contains("pid(s) 57"), "{why}");
            assert!(why.contains("again"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    let line = nunki::monitor::campaign_line(&progress);
    assert!(line.contains("57"), "{line}");
    assert_eq!(
        nunki::monitor::after_campaign(&progress),
        nunki::monitor::Next::Continue,
        "the monitor stopped on a campaign the next reading stops"
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some()
    );
    assert_eq!(mutants::read(&mission).unwrap(), None);
    assert_eq!(refreshed(&execs(&engine)), None, "the copy was reset");

    // And read again, it tries again.
    mutants::read_back(&project, &slot, engine.clone(), &mission).unwrap();
    let stops = execs(&engine)
        .iter()
        .filter(|argv| {
            argv.last().map(String::as_str)
                == Some(nunki::engine::spawn::reap_script("mutants").as_str())
        })
        .count();
    assert_eq!(stops, 2, "the next reading did not try the stop again");
}

/// When the stop, or the check after it, could not be put — the engine
/// answered, but the script did not run — nothing is forgotten, nothing is
/// recorded, and the message says why, on both paths that report.
#[test]
fn a_stop_that_cannot_be_confirmed_keeps_the_record_and_says_why() {
    use nunki::engine::ExecOutput;
    use nunki::engine::fake::FakeEngine;

    let refused = || ExecOutput {
        status: 126,
        stdout: String::new(),
        stderr: "OCI runtime exec failed: no such process".into(),
    };
    let cases = [
        (
            "the check after the stop",
            FakeEngine::default()
                .with_exec_when("nunki-reaped", container_says("nunki-reaped 41"))
                .with_exec_when("nunki-left", refused()),
        ),
        (
            "the stop",
            FakeEngine::default()
                .with_exec_when("nunki-reaped", refused())
                .with_exec_when("nunki-left", container_says("nunki-left")),
        ),
    ];
    for (which, fake) in cases {
        let dir = tempfile::tempdir().unwrap();
        let (project, slot) = context(dir.path());
        let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
        let engine = in_flight_with(
            &project,
            &slot,
            &paths.dir,
            HALF_A_CAMPAIGN,
            45,
            nunki::engine::Liveness::Running,
            "nunki-run-running",
            fake,
        );

        let err = mutants::cancel_and_say(
            &project,
            &slot,
            engine.clone(),
            &paths,
            "Alex Martin",
            "wasted",
        )
        .unwrap_err()
        .to_string();
        assert!(err.contains("could not be told"), "{which}: {err}");
        assert!(err.contains(which), "{which}: {err}");
        assert!(err.contains("OCI runtime exec failed"), "{which}: {err}");
        assert!(err.contains("(126)"), "{which}: {err}");
        assert!(
            mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .is_some(),
            "{which}: forgotten on a check that did not run"
        );
        assert_eq!(mutants::read(&paths.dir).unwrap(), None, "{which}");
        assert!(!paths.followup.exists(), "{which}");

        // The deadline, on the same campaign.
        match mutants::read_back(&project, &slot, engine.clone(), &paths.dir)
            .unwrap()
            .unwrap()
        {
            mutants::Progress::Running {
                unstopped: Some(why),
                ..
            } => {
                assert!(why.contains("could not be told"), "{which}: {why}");
                assert!(why.contains("OCI runtime exec failed"), "{which}: {why}");
            }
            other => panic!("{which}: {other:?}"),
        }
        assert!(
            mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .is_some(),
            "{which}: forgotten at the deadline on a check that did not run"
        );
        assert_eq!(mutants::read(&paths.dir).unwrap(), None, "{which}");
    }
}

/// A container frozen between the question `--cancel` asks and the stop:
/// refused as a paused one always is, and nothing forgotten. At the deadline
/// the same campaign is still in flight, as a paused one always is there.
#[test]
fn a_campaign_frozen_under_its_stop_is_refused_and_kept() {
    use nunki::engine::Liveness;
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_with(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        45,
        Liveness::Running,
        "nunki-run-running",
        FakeEngine::default()
            .with_livenesses("cafe1234", vec![Liveness::Running, Liveness::Paused]),
    );

    let err = mutants::cancel_and_say(&project, &slot, engine.clone(), &paths, "Alex Martin", "x")
        .unwrap_err();
    assert!(matches!(err, mutants::MutantsError::Paused), "{err}");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some()
    );
    assert_eq!(mutants::read(&paths.dir).unwrap(), None);

    let engine = in_flight_with(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        45,
        Liveness::Running,
        "nunki-run-running",
        FakeEngine::default()
            .with_livenesses("cafe1234", vec![Liveness::Running, Liveness::Paused]),
    );
    let progress = mutants::read_back(&project, &slot, engine, &paths.dir)
        .unwrap()
        .unwrap();
    assert!(
        matches!(
            progress,
            mutants::Progress::Running {
                unstopped: None,
                ..
            }
        ),
        "{progress:?}"
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some()
    );
    assert_eq!(mutants::read(&paths.dir).unwrap(), None);
}

/// A container that went away between the question and the stop holds
/// nothing that can still run: the campaign is called off and forgotten, as
/// one whose container is gone always is.
#[test]
fn a_campaign_whose_container_went_away_under_its_stop_is_called_off() {
    use nunki::engine::Liveness;
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_with(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        Liveness::Running,
        "nunki-run-running",
        FakeEngine::default()
            .with_livenesses("cafe1234", vec![Liveness::Running, Liveness::Exited(137)]),
    );

    let cancelled =
        mutants::cancel_and_say(&project, &slot, engine.clone(), &paths, "Alex Martin", "x")
            .unwrap();

    assert!(
        matches!(cancelled, mutants::Cancelled::Stopped { survivors: 2, .. }),
        "{cancelled:?}"
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        ran(
            &execs(&engine),
            &nunki::engine::spawn::reap_script("mutants")
        ),
        None,
        "something was asked of a container that had exited"
    );
}

/// Once a call-off is confirmed, the clean copy is put back to its commit by
/// the refresh every door uses — after the stop, and after the record is
/// forgotten, which that refresh would otherwise refuse — and the verb says
/// so. A reset that fails is said plainly, as one that did not happen.
#[test]
fn a_campaign_called_off_resets_the_copy_and_says_so() {
    use nunki::engine::ExecOutput;
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_left(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left",
    );

    let cancelled =
        mutants::cancel_and_say(&project, &slot, engine.clone(), &paths, "Alex Martin", "x")
            .unwrap();

    assert_eq!(
        cancelled,
        mutants::Cancelled::Stopped {
            survivors: 2,
            reset: mutants::Reset::Done
        }
    );
    let execs = execs(&engine);
    let reset = refreshed(&execs).expect("the copy was not reset");
    let check = ran(&execs, &nunki::engine::spawn::left_script("mutants")).unwrap();
    assert!(
        reset > check,
        "the copy was reset before the stop was confirmed"
    );
    let said = mutants::cancelled_said(&cancelled);
    assert!(said.contains("reset to its commit"), "{said}");
    assert!(!said.contains("NOT"), "{said}");

    // The same, with a refresh that fails.
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_with(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        FakeEngine::default()
            .with_exec_when("nunki-reaped", container_says("nunki-reaped 41"))
            .with_exec_when("nunki-left", container_says("nunki-left"))
            .with_exec_when(
                "transfer.fsckObjects=true fetch",
                ExecOutput {
                    status: 128,
                    stdout: String::new(),
                    stderr: "fatal: not a git repository".into(),
                },
            ),
    );
    let cancelled =
        mutants::cancel_and_say(&project, &slot, engine, &paths, "Alex Martin", "x").unwrap();
    match &cancelled {
        mutants::Cancelled::Stopped {
            reset: mutants::Reset::Failed(why),
            ..
        } => assert!(why.contains("fatal: not a git repository"), "{why}"),
        other => panic!("{other:?}"),
    }
    let said = mutants::cancelled_said(&cancelled);
    assert!(said.contains("could NOT be reset"), "{said}");
    assert!(said.contains("fatal: not a git repository"), "{said}");
}

/// At the deadline the same: the copy reset once the stop is confirmed, and
/// said — by the monitor too — or said not to have been.
#[test]
fn a_campaign_stopped_at_its_deadline_resets_the_copy_and_says_so() {
    use nunki::engine::ExecOutput;
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        45,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left",
    );

    let progress = mutants::read_back(&project, &slot, engine.clone(), &mission)
        .unwrap()
        .unwrap();

    assert!(
        matches!(
            progress,
            mutants::Progress::Overrun {
                reset: mutants::Reset::Done,
                ..
            }
        ),
        "{progress:?}"
    );
    let execs = execs(&engine);
    let reset = refreshed(&execs).expect("the copy was not reset");
    let check = ran(&execs, &nunki::engine::spawn::left_script("mutants")).unwrap();
    assert!(
        reset > check,
        "the copy was reset before the stop was confirmed"
    );
    let line = nunki::monitor::campaign_line(&progress);
    assert!(line.contains("reset to its commit"), "{line}");
    match nunki::monitor::after_campaign(&progress) {
        nunki::monitor::Next::Exit(why) => assert!(why.contains("reset to its commit"), "{why}"),
        other => panic!("{other:?}"),
    }

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_with(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        45,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        FakeEngine::default()
            .with_exec_when("nunki-reaped", container_says("nunki-reaped 41"))
            .with_exec_when("nunki-left", container_says("nunki-left"))
            .with_exec_when(
                "transfer.fsckObjects=true fetch",
                ExecOutput {
                    status: 128,
                    stdout: String::new(),
                    stderr: "fatal: not a git repository".into(),
                },
            ),
    );
    let progress = mutants::read_back(&project, &slot, engine, &mission)
        .unwrap()
        .unwrap();
    match &progress {
        mutants::Progress::Overrun {
            reset: mutants::Reset::Failed(why),
            ..
        } => assert!(why.contains("fatal: not a git repository"), "{why}"),
        other => panic!("{other:?}"),
    }
    let line = nunki::monitor::campaign_line(&progress);
    assert!(line.contains("could NOT be reset"), "{line}");
}

/// In a profile switch, the campaign is forgotten once the agent's
/// container is removed, and not before: a leftover of the stop dies with
/// the container, so it does not fail the switch, but until the container
/// is gone it may still be writing in the copy. A removal that fails leaves
/// the record filed.
#[test]
fn a_profile_switch_forgets_the_campaign_only_once_its_container_is_removed() {
    use nunki::engine::fake::{Call, FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let profile = nunki::run::profile_path(&project, &slot.name);
    let compose_project = nunki::compose::project_name(&project.session(), &slot.name).unwrap();
    // A leftover the stop could not end.
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left 57",
    );

    let ended =
        nunki::run::end_campaign_before_switching(&project, &slot, engine.clone(), &mission)
            .unwrap();

    assert_eq!(ended, Some("2026-09-18T22:52:37Z".to_string()));
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "forgotten before its container was removed"
    );

    // The removal fails: still filed.
    let failing = FakeEngine::default().failing_stop("cannot remove container");
    nunki::run::switch_out(&failing, &project, &slot, &profile, &compose_project).unwrap_err();
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "forgotten although its container was not removed"
    );

    // Removed: forgotten.
    nunki::run::switch_out(engine.as_ref(), &project, &slot, &profile, &compose_project).unwrap();
    assert!(
        engine
            .calls()
            .iter()
            .any(|call| matches!(call, Call::Stop(_, services)
                if services.iter().any(|s| s == nunki::compose::AGENT_SERVICE))),
        "the agent's container was not removed"
    );
    // The campaign lives in the proof container, and it is the removal of
    // that one which ends it.
    assert!(
        engine
            .calls()
            .iter()
            .any(|call| matches!(call, Call::Stop(_, services)
                if services.iter().any(|s| s == nunki::compose::PROOF_SERVICE))),
        "the proof container was not removed: {:?}",
        engine.calls()
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none(),
        "still filed once its container was removed"
    );
    assert_eq!(mutants::read(&mission).unwrap(), None);
}

/// A campaign in flight lives in the proof container, and everything that
/// reaches it there — reading it back, asking whether it is still running,
/// stopping it whole — asks that container and never the agent's
/// ([`nunki::exec::proof_spawner`]). Asked in the agent's, a campaign
/// still running would be read as gone, and its record dropped while it
/// rewrites the copy.
#[test]
fn a_campaign_in_flight_is_reached_and_stopped_in_the_proof_container() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
        "nunki-left 57",
    );

    let _ = mutants::read_back(&project, &slot, engine.clone(), &mission);
    let _ = mutants::end(&project, &slot, engine.clone());

    let asked: Vec<String> = engine
        .calls()
        .into_iter()
        .filter_map(|c| match c {
            nunki::engine::fake::Call::Exec(_, service, _) => Some(service),
            _ => None,
        })
        .collect();
    assert!(!asked.is_empty(), "{:?}", engine.calls());
    assert!(
        asked.iter().all(|s| s == nunki::compose::PROOF_SERVICE),
        "{asked:?}"
    );
}

/// A campaign whose script has ended is not over: what the script started —
/// `cargo-mutants`, its builds, its test binaries — is reparented when it
/// goes, and goes on rewriting the copy. So it is stopped by its tag, and
/// asked about again, before it is read back and forgotten.
#[test]
fn a_campaign_whose_script_ended_is_stopped_by_its_tag_before_it_is_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-ended",
        "nunki-left",
    );

    let progress = mutants::read_back(&project, &slot, engine.clone(), &mission)
        .unwrap()
        .unwrap();

    assert!(
        matches!(progress, mutants::Progress::Lost(_)),
        "{progress:?}"
    );
    stopped_by_its_tag(&engine);
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none(),
        "a campaign confirmed over is still filed"
    );
}

/// The case the security round proved: the script is killed — by something
/// the campaign ran, say — while what it started keeps running. The record
/// stays filed and every door into the copy shut, on every path: the
/// monitor's reading, `--cancel`, and a profile switch, which ends it and
/// leaves the forgetting to the container's removal.
#[test]
fn a_campaign_whose_script_was_killed_while_its_children_run_keeps_its_record_and_every_door_shut()
{
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_left(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-ended",
        "nunki-left 57 63",
    );
    let still_filed = || {
        assert!(
            mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .is_some(),
            "the campaign was forgotten while something of it still runs"
        );
        let door = nunki::exec::refresh(&project, &slot, engine.clone()).unwrap_err();
        assert!(
            matches!(door, nunki::exec::ExecError::CampaignInFlight { .. }),
            "{door}"
        );
    };

    let progress = mutants::read_back(&project, &slot, engine.clone(), &paths.dir)
        .unwrap()
        .unwrap();
    let mutants::Progress::Running {
        unstopped: Some(why),
        ..
    } = &progress
    else {
        panic!("read back as over: {progress:?}");
    };
    assert!(why.contains("its script has ended"), "{why}");
    assert!(why.contains("57 63"), "{why}");
    stopped_by_its_tag(&engine);
    still_filed();

    let err = mutants::cancel_and_say(
        &project,
        &slot,
        engine.clone(),
        &paths,
        "Alex Martin",
        "wasted",
    )
    .unwrap_err();
    assert!(matches!(err, mutants::MutantsError::NotStopped(_)), "{err}");
    assert!(err.to_string().contains("57 63"), "{err}");
    still_filed();

    assert_eq!(
        nunki::run::end_campaign_before_switching(&project, &slot, engine.clone(), &paths.dir)
            .unwrap(),
        Some("2026-09-18T22:52:37Z".to_string()),
        "a switch did not end the campaign"
    );
    still_filed();

    assert_eq!(mutants::read(&paths.dir).unwrap(), None, "recorded");
    assert!(!paths.followup.exists(), "written to FOLLOWUP_HQ.md");
    assert_eq!(refreshed(&execs(&engine)), None, "the copy was reset");
}

/// When whether the script still runs cannot be asked — the check printed
/// neither of its words — nothing is known, and nothing is forgotten: the
/// record stays, the doors stay shut, and the reading and `--cancel` both
/// say why.
#[test]
fn a_campaign_nobody_could_ask_about_keeps_its_record_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "sh: 1: tr: Permission denied",
    );

    let progress = mutants::read_back(&project, &slot, engine.clone(), &paths.dir)
        .unwrap()
        .unwrap();
    let mutants::Progress::Running {
        unstopped: Some(why),
        ..
    } = &progress
    else {
        panic!("a campaign nobody could ask about was read as {progress:?}");
    };
    assert!(why.contains("could not be told"), "{why}");
    assert!(why.contains("asks again"), "{why}");

    let err = mutants::cancel_and_say(
        &project,
        &slot,
        engine.clone(),
        &paths,
        "Alex Martin",
        "wasted",
    )
    .unwrap_err();
    assert!(matches!(err, mutants::MutantsError::NotStopped(_)), "{err}");
    assert!(err.to_string().contains("could not be told"), "{err}");

    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "forgotten on a question nobody answered"
    );
    let door = nunki::exec::refresh(&project, &slot, engine.clone()).unwrap_err();
    assert!(
        matches!(door, nunki::exec::ExecError::CampaignInFlight { .. }),
        "{door}"
    );
    assert_eq!(mutants::read(&paths.dir).unwrap(), None, "recorded");
    assert!(!paths.followup.exists(), "written to FOLLOWUP_HQ.md");
}

/// `--cancel` on a campaign whose script had ended, frozen before the
/// reading that follows: still in flight, so an error — never "the campaign
/// had already ended".
#[test]
fn a_campaign_called_off_that_freezes_once_its_script_ended_is_not_said_to_have_ended() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight_with(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-ended",
        stops_whole(nunki::engine::fake::FakeEngine::default()).with_livenesses(
            "cafe1234",
            vec![
                nunki::engine::Liveness::Running,
                nunki::engine::Liveness::Paused,
            ],
        ),
    );

    let err = mutants::cancel_and_say(&project, &slot, engine, &paths, "Alex Martin", "wasted")
        .unwrap_err();

    assert!(matches!(err, mutants::MutantsError::NotStopped(_)), "{err}");
    assert!(err.to_string().contains("still in flight"), "{err}");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some()
    );
    assert!(!paths.followup.exists(), "written to FOLLOWUP_HQ.md");
}

/// How a mission's campaigns are listed says an incomplete one is.
#[test]
fn an_incomplete_campaign_is_said_as_one() {
    let campaign = Campaign {
        stopped: Some(mutants::Stopped::Deadline { minutes: 45 }),
        fingerprint: "abc".into(),
        head: "abc".into(),
        date: "2026-09-01T00:00:00Z".into(),
        survivors: vec![],
        tried: None,
        files: None,
        chain: Default::default(),
    };
    let said = mutants::chain_said(&campaign, &Default::default()).join("\n");
    assert!(
        said.contains("incomplete, stopped at its 45-minute deadline"),
        "{said}"
    );
}

/// `nunki mission mutants --cancel` through the binary: refused without a
/// reason, refused beside a verb it cannot mean together with, and with
/// nothing in flight it says so and writes nothing.
#[test]
fn the_cancel_verb_needs_a_reason_and_says_when_there_is_nothing_to_call_off() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let user_home = dir.path().join("home");
    let home = common::project_home(&root, &user_home, "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    nunki::mission::dir::create(
        &hq_root,
        "m1",
        &nunki::mission::Header {
            branch: "feat/x".into(),
            base: "dev".into(),
            lots: vec![nunki::mission::Lot {
                id: "L1".into(),
                title: "one".into(),
            }],
            integration: nunki::mission::Integration::None {
                reason: "pure domain".into(),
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
        },
        "do it",
    )
    .unwrap();
    // A slot is a clone beside the repository.
    std::fs::create_dir_all(dir.path().join("repo-slots/one/.git")).unwrap();
    // And its lock lives where a started mission leaves the HQ's locks.
    std::fs::create_dir_all(hq_root.join("locks")).unwrap();

    let nunki = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_nunki"))
            .arg("-C")
            .arg(&root)
            .args(["mission", "mutants", "m1"])
            .args(args)
            .env("HOME", &user_home)
            .output()
            .unwrap()
    };

    let out = nunki(&["--slot", "one", "--cancel"]);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.contains("--because"), "{said}");

    let out = nunki(&["--slot", "one", "--cancel", "--because", "x", "--again"]);
    assert!(!out.status.success());

    let out = nunki(&["--slot", "one", "--cancel", "--because", "wasted"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(said.contains("nothing to call off"), "{said}");
    let paths = nunki::mission::dir::Paths::of(&hq_root, "m1");
    assert_eq!(mutants::read(&paths.dir).unwrap(), None);
    let followup = std::fs::read_to_string(&paths.followup).unwrap_or_default();
    assert!(!followup.contains("called off"), "{followup}");
}

/// Whether a tool answers `--version` on this machine.
fn has(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The shipped Rust `mutation.sh`, on a branch whose files carry the names
/// git and a shell mishandle: a space, a colon, a quote, a character outside
/// ASCII, and `:!*.rs`, which git reads as "every file but the Rust ones"
/// when it is taken as a pathspec. Each file's mutants are found, under the
/// name the touched list gives it. Measured before the fix: the campaign
/// found and tried nothing at all, and said so as a finished campaign.
///
/// Played with the real cargo-mutants, so it skips — and says so — where
/// cargo-mutants or jq is not installed, as on CI's runner.
#[test]
fn the_rust_campaign_finds_the_mutants_of_every_awkward_name() {
    if !has("cargo", &["mutants", "--version"]) || !has("jq", &["--version"]) {
        eprintln!("skipped: cargo-mutants and jq are needed to play a real campaign");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("crate");
    std::fs::create_dir_all(root.join("src")).unwrap();
    git(&root, &["init", "-q", "-b", "dev"]);
    git(&root, &["config", "user.email", "a@b.c"]);
    git(&root, &["config", "user.name", "t"]);
    // The library's root is the file named like a pathspec, at the
    // repository's root, where a pathspec's magic applies.
    write(
        &root,
        "Cargo.toml",
        "[package]\nname = \"awkward\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [lib]\npath = \":!*.rs\"\n",
    );
    write(&root, ":!*.rs", "pub fn base() -> u8 { 1 }\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);

    let awkward = [
        ("src/with space.rs", "spaced"),
        ("src/with:colon.rs", "coloned"),
        ("src/with\"quote.rs", "quoted"),
        ("src/é.rs", "accented"),
    ];
    let mut lib =
        String::from("pub fn base() -> u8 { 1 }\npub fn magic(n: u8) -> bool {\n    n > 3\n}\n");
    for (path, name) in awkward {
        write(
            &root,
            path,
            &format!("pub fn {name}(n: u8) -> bool {{\n    n > 3\n}}\n"),
        );
        lib.push_str(&format!("#[path = {path:?}]\npub mod {name};\n",));
    }
    write(&root, ":!*.rs", &lib);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "awkward names"]);

    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();
    let script = dir
        .path()
        .join("nunki/stacks/rust")
        .join(nunki::mutants::SCRIPT);
    let mut handed: Vec<&str> = vec![":!*.rs"];
    handed.extend(awkward.iter().map(|(path, _)| *path));
    let out = bare(Command::new(&script))
        .arg("campaign-1")
        .args(&handed)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&root)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(mutants::completed(&stdout), "{stdout}");

    let survivors = mutants::parse(&stdout);
    for path in &handed {
        let found = survivors.iter().filter(|s| s.file == *path).count();
        assert_eq!(found, 5, "{path}: {found} mutant(s) found\n{stdout}");
        assert!(
            survivors
                .iter()
                .filter(|s| s.file == *path)
                .all(|s| s.line == 2 || s.line == 3 && *path == ":!*.rs"),
            "{path}: {survivors:?}"
        );
    }
    let files = mutants::by_file(&stdout, "HEAD").expect("each file is counted");
    for path in &handed {
        assert_eq!(
            files.get(*path).map(|m| m.tried),
            Some(5),
            "{path}: {files:?}"
        );
    }
    assert_eq!(mutants::tried(&stdout), Some(25), "{stdout}");
}

/// The shipped Rust `mutation.sh`, on a branch whose files hold a tab and a
/// newline in their names — `#[path]` reaches both. Every survivor the tool
/// reports is recorded, under its own file, as many as the tool's own
/// account says. Measured before the fix, on cargo-mutants 27.1.0: the tool
/// reported 10 missed; the 5 lines of the tab's file were not JSON and were
/// dropped, and the newline split each of the other 5 into two lines that
/// were — 10 lines read, as many as the tool reported, and not one of them a
/// survivor it found.
///
/// Played with the real cargo-mutants, so it skips — and says so — where
/// cargo-mutants or jq is not installed, as on CI's runner.
#[test]
fn the_rust_campaign_records_every_survivor_of_a_name_with_a_tab_or_a_newline() {
    if !has("cargo", &["mutants", "--version"]) || !has("jq", &["--version"]) {
        eprintln!("skipped: cargo-mutants and jq are needed to play a real campaign");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("crate");
    std::fs::create_dir_all(root.join("src")).unwrap();
    git(&root, &["init", "-q", "-b", "dev"]);
    git(&root, &["config", "user.email", "a@b.c"]);
    git(&root, &["config", "user.name", "t"]);
    write(
        &root,
        "Cargo.toml",
        "[package]\nname = \"controlled\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(&root, "src/lib.rs", "\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);

    let controlled = [
        ("src/with\ttab.rs", "tabbed"),
        ("src/with\nnewline.rs", "split"),
    ];
    let mut lib = String::new();
    for (path, name) in controlled {
        write(
            &root,
            path,
            &format!("pub fn {name}(n: u8) -> bool {{\n    n > 3\n}}\n"),
        );
        lib.push_str(&format!("#[path = {:?}]\npub mod {name};\n", &path[4..]));
    }
    write(&root, "src/lib.rs", &lib);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "controlled names"]);

    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();
    let script = dir
        .path()
        .join("nunki/stacks/rust")
        .join(nunki::mutants::SCRIPT);
    let out = bare(Command::new(&script))
        .arg("campaign-1")
        .args(controlled.iter().map(|(path, _)| *path))
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&root)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(mutants::completed(&stdout), "{stdout}");

    // What the tool itself says it missed, from its own account.
    let outcomes = root.join("target/mutants-campaign-1/mutants.out/outcomes.json");
    let outcomes: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&outcomes).unwrap()).unwrap();
    assert_eq!(outcomes["missed"], 10, "{outcomes}");

    assert_eq!(mutants::unmeasured(&stdout), None, "{stdout}");
    let recorded = tempfile::tempdir().unwrap();
    mutants::record_finished(recorded.path(), "fp", "HEAD", &stdout).unwrap();
    let campaign = mutants::read(recorded.path()).unwrap().unwrap();
    assert_eq!(campaign.survivors.len(), 10, "{stdout}");
    for (path, name) in controlled {
        let mine: Vec<&Survivor> = campaign
            .survivors
            .iter()
            .filter(|s| s.file == path)
            .collect();
        assert_eq!(mine.len(), 5, "{path:?}: {mine:?}\n{stdout}");
        for s in mine {
            assert!(s.id.starts_with(&format!("{path}:2:")), "{s:?}");
            assert!(s.description.contains(name), "{s:?}");
            assert_eq!((s.line, s.end_line), (2, Some(2)), "{s:?}");
        }
    }
    let files = mutants::by_file(&stdout, "HEAD").expect("each file is counted");
    for (path, _) in controlled {
        let counted = files.get(path).map(|m| (m.tried, m.found));
        assert_eq!(counted, Some((5, Some(5))), "{path:?}: {files:?}");
    }
    assert_eq!(mutants::tried(&stdout), Some(10), "{stdout}");
    assert_eq!(mutants::found(&stdout), Some(10), "{stdout}");
}

/// What changed between two campaigns is listed by the names the tree
/// holds: a name starting with a space keeps it, and one outside ASCII is not
/// quoted — either would otherwise be a file the chain never finds again.
#[test]
fn what_changed_between_two_campaigns_keeps_each_name_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    let from = git(&tree, &["rev-parse", "HEAD"]);
    for path in [" leading.rs", "src/é.rs", "src/with\"quote.rs"] {
        write(&tree, path, "pub fn f() {}\n");
    }
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "awkward"]);
    let to = git(&tree, &["rev-parse", "HEAD"]);

    let changed = mutants::changed_between(&tree, &from, &to).unwrap();

    assert_eq!(
        changed.into_iter().collect::<Vec<_>>(),
        [" leading.rs", "src/with\"quote.rs", "src/é.rs"]
    );
}

// ---------------------------------------------------------------------------
// What a campaign runs with: only the stacks it calls, read where each runs.
// ---------------------------------------------------------------------------

/// A project with the two stacks a frontend brings: `rust` at the root,
/// `next` in `frontend/`.
fn rust_and_next(dir: &Path) -> (nunki::project::Project, nunki::slot::Slot) {
    let (mut project, slot) = context(dir);
    project.config.stacks = vec![
        "rust".into(),
        nunki::project::Stack::new("next", "frontend").unwrap(),
    ];
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    (project, slot)
}

/// What [`mutants::tooling`] reads over `touched` on [`rust_and_next`],
/// with the `next` stack's version command answering `next_says`, and every
/// argv the container was asked to run.
fn tooling_over(
    touched: &[&str],
    next_says: nunki::engine::ExecOutput,
) -> (Result<String, String>, Vec<Vec<String>>) {
    use nunki::engine::fake::{Call, FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = rust_and_next(dir.path());
    let fake = std::sync::Arc::new(
        FakeEngine::default()
            .with_container(nunki::compose::PROOF_SERVICE, "cafe1234")
            .with_exec_when(
                "/work/stack-next/mutation.sh",
                container_says("#!/bin/sh\n# nunki-tool-version: pnpm exec stryker --version"),
            )
            .with_exec_when(
                "/work/stack/mutation.sh",
                container_says("#!/bin/sh\n# nunki-tool-version: cargo mutants --version"),
            )
            .with_exec_when("stryker --version", next_says)
            .with_exec_when(
                "cargo mutants --version",
                container_says("cargo-mutants 27.1.0"),
            ),
    );
    let engine: std::sync::Arc<dyn nunki::engine::Engine> = fake.clone();
    let judged = nunki::run::judged(&project, "rust");
    let touched: Vec<String> = touched.iter().map(|p| p.to_string()).collect();
    let read = mutants::tooling(&project, &slot, engine, &judged, &touched).unwrap();
    let argvs = fake
        .calls()
        .into_iter()
        .filter_map(|call| match call {
            Call::Exec(_, _, argv) => Some(argv),
            _ => None,
        })
        .collect();
    (read, argvs)
}

fn failed(status: i32, stderr: &str) -> nunki::engine::ExecOutput {
    nunki::engine::ExecOutput {
        status,
        stdout: String::new(),
        stderr: stderr.to_string(),
    }
}

/// A campaign calls a project's one stack whatever was touched, and of
/// several only those owning a touched path — the very stacks
/// [`mutants::several_campaigns`] runs a script for, and no other. Each runs
/// where that script runs: the root for one stack, its own directory among
/// several.
#[test]
fn a_campaign_calls_only_the_stacks_its_branch_touched() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _) = rust_and_next(dir.path());
    let judged = nunki::run::judged(&project, "rust");
    let names = |touched: &[&str]| -> Vec<String> {
        let touched: Vec<String> = touched.iter().map(|p| p.to_string()).collect();
        mutants::called_stacks(&judged, &touched)
            .iter()
            .map(|j| j.stack.name.clone())
            .collect()
    };
    assert_eq!(names(&["src/lib.rs"]), ["rust"]);
    assert_eq!(names(&["frontend/app/page.ts"]), ["next"]);
    assert_eq!(
        names(&["frontend/app/page.ts", "src/lib.rs"]),
        ["rust", "next"]
    );
    // `frontend.rs` at the root is not under `frontend/`.
    assert_eq!(names(&["frontend.rs"]), ["rust"]);
    assert!(names(&[]).is_empty());

    // Agreement with the script that runs them: a stack is called exactly
    // when the campaign's script runs its `mutation.sh`.
    for touched in [
        vec!["src/lib.rs"],
        vec!["frontend/app/page.ts"],
        vec!["src/lib.rs", "frontend/app/page.ts"],
    ] {
        let paths: Vec<String> = touched.iter().map(|p| p.to_string()).collect();
        let script = mutants::several_campaigns(&judged, "abc1234", &paths);
        let called = names(&touched);
        assert_eq!(
            script.contains("/work/stack-next/mutation.sh"),
            called.contains(&"next".to_string()),
            "{touched:?}"
        );
        assert_eq!(
            script.contains("/work/stack/mutation.sh"),
            called.contains(&"rust".to_string()),
            "{touched:?}"
        );
    }

    assert_eq!(mutants::runs_in(&judged, &judged[0]), ".");
    assert_eq!(mutants::runs_in(&judged, &judged[1]), "frontend");
    // One stack runs at the root, as `command` runs its script, wherever
    // the stack says it lives.
    let one = vec![nunki::run::Judged {
        stack: nunki::project::Stack::new("next", "frontend").unwrap(),
        scripts_at: "/work/stack".into(),
        advisories_at: String::new(),
    }];
    assert_eq!(mutants::runs_in(&one, &one[0]), ".");
    assert_eq!(
        mutants::called_stacks(&one, &[]).len(),
        1,
        "a project's one stack is called whatever was touched"
    );
}

/// A stack the branch did not touch is not called, so its tool is not what
/// the campaign runs with: its script is not read and its version command
/// is not run. Its version, unreadable here, does not make the campaign's
/// tooling unreadable — which made every campaign of such a project full.
#[test]
fn a_stack_the_branch_did_not_touch_does_not_count_in_what_a_campaign_runs_with() {
    let (read, argvs) = tooling_over(
        &["src/lib.rs"],
        failed(1, "ERR_PNPM_RECURSIVE_EXEC_NO_PACKAGE No package found"),
    );
    assert!(read.is_ok(), "{read:?}");
    for argv in &argvs {
        assert!(
            !argv
                .iter()
                .any(|a| a.contains("stack-next") || a.contains("stryker")),
            "the untouched stack was asked about: {argv:?}"
        );
    }
    // And what it reads is the rust stack's alone: the same digest whatever
    // the untouched stack would have said.
    let (again, _) = tooling_over(&["src/lib.rs"], container_says("stryker 9.0.0"));
    assert_eq!(read, again);
}

/// Each stack's version command runs where the campaign runs its script:
/// `next`'s in `frontend/`, where its package is, and the root stack's at
/// the root of the clean copy.
#[test]
fn a_stack_tool_version_is_read_where_its_script_runs() {
    let (read, argvs) = tooling_over(
        &["src/lib.rs", "frontend/app/page.ts"],
        container_says("9.0.0"),
    );
    assert!(read.is_ok(), "{read:?}");
    let ran = |command: &str| {
        argvs
            .iter()
            .any(|argv| argv.iter().any(|a| a == &format!("cd {command}")))
    };
    assert!(
        ran("'frontend' && pnpm exec stryker --version"),
        "{argvs:#?}"
    );
    assert!(ran("'.' && cargo mutants --version"), "{argvs:#?}");
}

/// A version that cannot be read is said with its stack, where its command
/// ran and what it answered — and that is the reason the full campaign
/// records, instead of "a stack's mutation.sh, or its tool's version".
#[test]
fn a_tool_version_that_cannot_be_read_names_its_stack_and_what_it_said() {
    let (read, _) = tooling_over(
        &["src/lib.rs", "frontend/app/page.ts"],
        failed(254, "Command \"stryker\" not found"),
    );
    let why = read.expect_err("an unreadable version is not a digest");
    for said in [
        "`next` stack",
        "pnpm exec stryker --version",
        "`frontend`",
        "exited 254",
        "Command \"stryker\" not found",
    ] {
        assert!(why.contains(said), "{said:?} in {why}");
    }
    // Answered with nothing at all, it says so rather than an empty reason.
    let (silent, _) = tooling_over(&["src/lib.rs", "frontend/app/page.ts"], container_says(""));
    let silent = silent.expect_err("a version that says nothing is not one");
    assert!(silent.contains("printed nothing"), "{silent}");

    let scope = mutants::scope(
        Rigor::Standard,
        Replay::WhenChanged,
        Some(&on_file_at("aaaaaaaaaaaaaaaa", vec![], Some(10))),
        Err(&why),
        FORK,
        |_| None,
        |_| true,
        |_| None,
    );
    let Scope::Full { why: recorded } = &scope else {
        panic!("an unreadable tooling continued a chain: {scope:?}");
    };
    assert!(recorded.contains("could not be read"), "{recorded}");
    assert!(recorded.contains("`next` stack"), "{recorded}");
    assert!(
        recorded.contains("Command \"stryker\" not found"),
        "{recorded}"
    );
}

// ---------------------------------------------------------------------------
// Following a campaign never starts one.
// ---------------------------------------------------------------------------

/// What [`mutants::in_flight`] reads: nothing without a record; with one,
/// its fingerprint, start, deadline, scope and the lines its log holds — or
/// why the log could not be read, rather than a count of zero.
#[test]
fn a_campaign_in_flight_is_read_from_its_record_and_its_log_alone() {
    let dir = tempfile::tempdir().unwrap();
    let hq_root = dir.path();
    assert_eq!(mutants::in_flight(hq_root, "one").unwrap(), None);

    let log = hq_root.join("mutants.log");
    std::fs::write(&log, "a\nb\nc\n").unwrap();
    let running = |log: PathBuf| mutants::Running {
        off_mission: None,
        fingerprint: "abc1234def".into(),
        head: "h".into(),
        started_at: "2026-10-14T12:00:00Z".into(),
        container: "cafe1234".into(),
        pid: Some(41),
        log,
        deadline_minutes: 240,
        chain: Chain::default(),
    };
    mutants::write_running(hq_root, "one", &running(log.clone())).unwrap();
    let campaign = mutants::in_flight(hq_root, "one").unwrap().unwrap();
    assert_eq!(campaign.lines, Ok(3));
    let said = mutants::in_flight_said(&campaign);
    for part in [
        "abc1234 in flight since 2026-10-14T12:00:00Z",
        "of 240 minute(s)",
        "full",
        "3 line(s) in its log so far",
    ] {
        assert!(said.contains(part), "{part:?} in {said}");
    }

    // A record edited by hand, whose fingerprint is not ASCII where the
    // line cuts it, is said whole rather than split inside a character.
    let mut odd = running(log.clone());
    odd.fingerprint = "abcdefé9".into();
    mutants::write_running(hq_root, "one", &odd).unwrap();
    let campaign = mutants::in_flight(hq_root, "one").unwrap().unwrap();
    assert!(
        mutants::in_flight_said(&campaign).starts_with("abcdefé9 in flight"),
        "{}",
        mutants::in_flight_said(&campaign)
    );

    mutants::write_running(hq_root, "one", &running(hq_root.join("gone.log"))).unwrap();
    let campaign = mutants::in_flight(hq_root, "one").unwrap().unwrap();
    assert!(campaign.lines.is_err(), "{:?}", campaign.lines);
    let said = mutants::in_flight_said(&campaign);
    assert!(said.contains("its log could not be read"), "{said}");
    assert!(said.contains("gone.log"), "{said}");
}

/// `nunki mission mutants <id> --status` through the binary: it says where
/// the campaign in flight is, or that none is, and the campaigns on file —
/// and it leaves everything as it found it. The bare verb starts a campaign
/// whenever none is in flight, so a loop polling it to wait for the end
/// started a new full one minutes after the previous one crashed.
///
/// No container engine is reachable here, and none is needed: `--status`
/// asks none, so a verb that tried to would fail this test.
#[test]
fn following_a_campaign_with_status_never_starts_or_touches_one() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let user_home = dir.path().join("home");
    let home = common::project_home(&root, &user_home, "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    nunki::mission::dir::create(
        &hq_root,
        "m1",
        &nunki::mission::Header {
            branch: "feat/x".into(),
            base: "dev".into(),
            lots: vec![nunki::mission::Lot {
                id: "L1".into(),
                title: "one".into(),
            }],
            integration: nunki::mission::Integration::None {
                reason: "pure domain".into(),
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
        },
        "do it",
    )
    .unwrap();
    let nunki = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_nunki"))
            .arg("-C")
            .arg(&root)
            .args(["mission", "mutants", "m1"])
            .args(args)
            .env("HOME", &user_home)
            .output()
            .unwrap()
    };
    let paths = nunki::mission::dir::Paths::of(&hq_root, "m1");
    let record = mutants::running_path(&hq_root, "one");

    // Nothing in flight: it says so, names the verb that would start one,
    // and starts none.
    let out = nunki(&["--slot", "one", "--status"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(said.contains("none in slot one"), "{said}");
    assert!(
        said.contains("`nunki mission mutants m1` starts one"),
        "{said}"
    );
    assert!(!record.exists(), "a campaign was filed as started");
    assert_eq!(mutants::read(&paths.dir).unwrap(), None);

    // In flight: said from its record, which is left byte for byte — not
    // read back, not forgotten, not stopped.
    let log = hq_root.join("mutants.log");
    std::fs::write(&log, "{\"progress\":1}\n{\"progress\":2}\n").unwrap();
    mutants::write_running(
        &hq_root,
        "one",
        &mutants::Running {
            off_mission: None,
            fingerprint: "abc1234def".into(),
            head: "h".into(),
            started_at: "2026-10-14T12:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log,
            deadline_minutes: 240,
            chain: Chain::default(),
        },
    )
    .unwrap();
    let before = std::fs::read(&record).unwrap();
    let out = nunki(&["--slot", "one", "--status"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(said.contains("abc1234 in flight since"), "{said}");
    assert!(said.contains("2 line(s) in its log so far"), "{said}");
    assert_eq!(std::fs::read(&record).unwrap(), before);
    assert_eq!(mutants::read(&paths.dir).unwrap(), None);

    // And it means nothing beside a verb that acts.
    let out = nunki(&["--slot", "one", "--status", "--again"]);
    assert!(!out.status.success());
    let out = nunki(&["--slot", "one", "--status", "--cancel", "--because", "x"]);
    assert!(!out.status.success());
    assert_eq!(std::fs::read(&record).unwrap(), before);
}

// ---------------------------------------------------------------------------
// A sample when the whole would not fit the budget (SPEC 4.4, gate 7).
// ---------------------------------------------------------------------------

/// The deadline is the budget and half of it again, rounded up: a guard
/// against a campaign that hangs, never what the campaign is sized to.
#[test]
fn a_campaigns_deadline_is_its_budget_and_half_of_it_again() {
    assert_eq!(mutants::deadline_minutes(45), 68);
    assert_eq!(mutants::deadline_minutes(90), 135);
    assert_eq!(mutants::deadline_minutes(1), 2);
    assert_eq!(mutants::deadline_minutes(0), 0);
    assert_eq!(mutants::deadline_minutes(u32::MAX), u32::MAX);
}

/// What sizes a campaign reaches its script: the budget in seconds always,
/// the pace and the chain's fraction when there are, and nothing of 0.
#[test]
fn a_campaign_is_handed_its_budget_its_pace_and_its_chains_fraction() {
    let env: std::collections::BTreeMap<String, String> =
        mutants::sizing(45, Some(47), Some(3)).into_iter().collect();
    assert_eq!(
        env.get(mutants::BUDGET_ENV).map(String::as_str),
        Some("2700")
    );
    assert_eq!(env.get(mutants::PACE_ENV).map(String::as_str), Some("47"));
    assert_eq!(env.get(mutants::SAMPLE_ENV).map(String::as_str), Some("3"));
    let env: std::collections::BTreeMap<String, String> =
        mutants::sizing(45, None, None).into_iter().collect();
    assert_eq!(env.len(), 1, "{env:?}");
    let env: std::collections::BTreeMap<String, String> =
        mutants::sizing(45, Some(0), Some(0)).into_iter().collect();
    assert_eq!(env.len(), 1, "{env:?}");
}

/// A partial campaign is handed the fraction of the campaign it continues,
/// 1 when that one ran whole or said none; a full one is handed none, and
/// sizes its own.
#[test]
fn a_partial_campaign_runs_at_its_chains_fraction_and_a_full_one_sizes_its_own() {
    let mut previous = on_file_at("aaaa", vec![], Some(10));
    let partial = Scope::Partial {
        since: "aaaa".into(),
    };
    let full = Scope::Full {
        why: "the first campaign of this mission".into(),
    };
    assert_eq!(mutants::fraction(&partial, Some(&previous)), Some(1));
    assert_eq!(mutants::fraction(&partial, None), Some(1));
    previous.chain.sample = Some(mutants::Sample {
        k: 3,
        listed: 30,
        paced: Some(47),
        extras: None,
    });
    assert_eq!(mutants::fraction(&partial, Some(&previous)), Some(3));
    assert_eq!(mutants::fraction(&full, Some(&previous)), None);
}

/// The line that says what a campaign ran at is read once: none from a
/// script that measures no sample, one when it said one, and a fraction of
/// 0 or two lines are a campaign that measured nothing.
#[test]
fn what_a_campaign_ran_at_is_one_line_or_none() {
    let done = "{\"campaign\":\"done\",\"tried\":4,\"found\":4,\"missed\":0}\n";
    assert_eq!(mutants::sampled(done), Ok(None));
    let one = format!("{{\"sampled\":3,\"listed\":12,\"paced\":60,\"pace\":47}}\n{done}");
    let said = mutants::sampled(&one).unwrap().unwrap();
    assert_eq!(
        (said.sampled, said.listed, said.paced, said.pace),
        (3, 12, Some(60), Some(47))
    );
    assert_eq!(mutants::unmeasured(&one), None);
    let zero = format!("{{\"sampled\":0,\"listed\":12}}\n{done}");
    assert!(mutants::sampled(&zero).is_err());
    assert!(mutants::unmeasured(&zero).unwrap().contains("1/0"));
    let two = format!("{{\"sampled\":3,\"listed\":12}}\n{{\"sampled\":2,\"listed\":5}}\n{done}");
    assert!(
        mutants::unmeasured(&two)
            .unwrap()
            .contains("one campaign keeps one fraction")
    );
}

/// A partial campaign continues its chain only at the chain's fraction: at
/// it, it is recorded and keeps it; at another, it is not recorded alone —
/// one sample's counts would be added to another's.
#[test]
fn a_partial_campaign_at_another_fraction_than_its_chains_is_not_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, before, after) = before_and_after(dir.path());
    let mut previous = on_file_with(&before, vec![], &[("src/lib.rs", 3), ("src/other.rs", 2)]);
    previous.chain.sample = Some(mutants::Sample {
        k: 3,
        listed: 15,
        paced: Some(60),
        extras: None,
    });
    let log = |k: u32| {
        format!(
            "{{\"sampled\":{k},\"listed\":9,\"paced\":60,\"pace\":20}}\n{}",
            counted_log(&[], &[("src/lib.rs", 4)])
        )
    };

    let recorded = recorded_partial(dir.path(), &tree, &before, &after, &previous, &log(3));
    assert_eq!(
        recorded.chain.sample,
        Some(mutants::Sample {
            k: 3,
            listed: 9,
            paced: Some(60),
            extras: None,
        })
    );
    assert_eq!(
        recorded.tried,
        Some(6),
        "the chain's reconstruction: 4 and 2"
    );

    let mission = dir.path().join("mission");
    mutants::write(&mission, &previous).unwrap();
    let handed = mutants::changed_between(&tree, &before, &after)
        .unwrap()
        .into_iter()
        .collect();
    let chain = Chain {
        scope: Scope::Partial {
            since: before.clone(),
        },
        tooling: Some("tools-1".into()),
        fork: Some(FORK.into()),
        handed: Some(handed),
        ..Chain::default()
    };
    let err = mutants::record_finished_with_registry(
        &mission,
        &dir.path().join("hq"),
        &tree,
        "fp-volet",
        &after,
        &log(1),
        &chain,
    )
    .unwrap_err();
    match err {
        mutants::MutantsError::Broken(why) => {
            assert!(
                why.contains("a sample of 1/1 and the chain it continues at 1/3"),
                "{why}"
            )
        }
        other => panic!("{other}"),
    }
    assert_eq!(mutants::read(&mission).unwrap(), Some(previous));
}

/// What `mission status`, the monitor and the follow-up say of a campaign
/// that measured a sample: the fraction, of how many, and the pace it was
/// sized with; nothing of one that ran whole.
#[test]
fn a_sampled_campaign_says_its_fraction() {
    let mut campaign = on_file_at("aaaaaaaaaaaaaaaa", vec![], Some(10));
    campaign.chain.sample = Some(mutants::Sample {
        k: 4,
        listed: 40,
        paced: Some(60),
        extras: None,
    });
    let said = mutants::chain_said(&campaign, &std::collections::BTreeMap::new()).join("\n");
    assert!(
        said.contains("a sample of 1/4 of 40, sized at 60 s a mutant"),
        "{said}"
    );
    campaign.chain.sample = Some(mutants::Sample {
        k: 1,
        listed: 40,
        paced: Some(60),
        extras: None,
    });
    let said = mutants::chain_said(&campaign, &std::collections::BTreeMap::new()).join("\n");
    assert!(!said.contains("sample"), "{said}");
}

/// How many mutants the tool ran that the campaign did not choose — the
/// `StructField` mutants cargo-mutants 27.1.0 adds against a filter — is
/// read from the line that says what it ran at, and kept on the campaign's
/// record; a count of 0, or none, keeps nothing.
#[test]
fn the_mutants_a_tool_ran_outside_the_choice_are_read_and_kept() {
    let done = "{\"campaign\":\"done\",\"tried\":4,\"found\":4,\"missed\":0}\n";
    let line =
        format!("{{\"sampled\":3,\"listed\":12,\"paced\":60,\"pace\":47,\"extras\":5}}\n{done}");
    let said = mutants::sampled(&line).unwrap().unwrap();
    assert_eq!((said.extras, said.pace), (Some(5), Some(47)));
    let line = format!("{{\"sampled\":3,\"listed\":12}}\n{done}");
    assert_eq!(mutants::sampled(&line).unwrap().unwrap().extras, None);

    let dir = tempfile::tempdir().unwrap();
    let (tree, before, after) = before_and_after(dir.path());
    let mut previous = on_file_with(&before, vec![], &[("src/lib.rs", 3), ("src/other.rs", 2)]);
    previous.chain.sample = Some(mutants::Sample {
        k: 3,
        listed: 15,
        paced: Some(60),
        extras: None,
    });
    let log = |extras: u32| {
        format!(
            "{{\"sampled\":3,\"listed\":9,\"paced\":60,\"pace\":20,\"extras\":{extras}}}\n{}",
            counted_log(&[], &[("src/lib.rs", 4)])
        )
    };
    let kept = |extras: u32| {
        let at = dir.path().join(format!("extras-{extras}"));
        recorded_partial(&at, &tree, &before, &after, &previous, &log(extras))
            .chain
            .sample
            .unwrap()
            .extras
    };
    assert_eq!(kept(5), Some(5));
    assert_eq!(kept(0), None);
}

/// What `mission status`, the monitor and the follow-up say of a campaign
/// whose tool ran mutants it did not choose: how many, after its fraction —
/// and of one that ran whole under a filter of names, too.
#[test]
fn a_campaign_whose_tool_ran_mutants_it_did_not_choose_says_how_many() {
    let mut campaign = on_file_at("aaaaaaaaaaaaaaaa", vec![], Some(10));
    let sample = |k: u32, extras: Option<u32>| {
        Some(mutants::Sample {
            k,
            listed: 40,
            paced: Some(60),
            extras,
        })
    };
    let said = |campaign: &Campaign| {
        mutants::chain_said(campaign, &std::collections::BTreeMap::new()).join("\n")
    };
    campaign.chain.sample = sample(4, Some(3));
    let line = said(&campaign);
    assert!(
        line.contains(
            "a sample of 1/4 of 40, sized at 60 s a mutant, and 3 mutant(s) not chosen ran \
             unjudged — the tool adds them against the filter"
        ),
        "{line}"
    );
    campaign.chain.sample = sample(1, Some(3));
    let line = said(&campaign);
    assert!(
        line.contains("the whole of 40, and 3 mutant(s) not chosen ran unjudged"),
        "{line}"
    );
    campaign.chain.sample = sample(1, Some(0));
    let line = said(&campaign);
    assert!(
        !line.contains("whole") && !line.contains("unjudged"),
        "{line}"
    );
    campaign.chain.sample = sample(4, Some(0));
    let line = said(&campaign);
    assert!(
        line.contains("a sample of 1/4 of 40, sized at 60 s a mutant —"),
        "{line}"
    );
}

/// A chain whose last campaign reached no mutant says so on that campaign's
/// line, and its judgment names the commits whose counts it carries — those
/// its files were measured on, in the chain's order, and only those — at
/// the chain's fraction rather than as a sample of nothing. Files not
/// counted are carried from the campaigns before it, unnamed. A last
/// campaign that tried mutants, or one that stopped short, says none of it.
#[test]
fn a_chain_whose_last_campaign_reached_no_mutant_says_whose_counts_it_carries() {
    let (a, b, c) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
    let link = |head: &str, scope: Scope, tried: u32| mutants::Link {
        head: head.into(),
        date: "2026-10-01T10:00:00Z".into(),
        scope,
        tried: Some(tried),
    };
    let chained = |files: Option<std::collections::BTreeMap<String, Measured>>, ran: u32| {
        let mut campaign = on_file_at(&c, vec![], Some(7));
        campaign.files = files;
        campaign.chain.ran = Some(ran);
        campaign.chain.scope = Scope::Partial { since: b.clone() };
        campaign.chain.sample = Some(mutants::Sample {
            k: 3,
            listed: 0,
            paced: Some(60),
            extras: None,
        });
        campaign.chain.earlier = vec![
            link(&a, Scope::Full { why: String::new() }, 5),
            link(&b, Scope::Partial { since: a.clone() }, 2),
        ];
        campaign
    };
    let said = |campaign: &Campaign| mutants::chain_said(campaign, &Default::default());

    let mut files = counts(&a, &[("src/a.rs", 5)]);
    files.extend(counts(&b, &[("src/b.rs", 2)]));
    let lines = said(&chained(Some(files), 0));
    assert_eq!(lines.len(), 4, "{lines:#?}");
    assert!(
        lines[2].ends_with("tried 0: it reached no mutant"),
        "{lines:#?}"
    );
    assert!(
        lines[3].contains(
            ", at the chain's fraction of 1/3, carrying the counts measured at aaaaaaaaaaaa, \
             bbbbbbbbbbbb, as the last campaign reached no mutant — tried 7, killed 7"
        ),
        "{lines:#?}"
    );
    assert!(!lines[3].contains("of 0"), "{lines:#?}");

    // Every file measured again since A: B's counts alone are carried.
    let lines = said(&chained(Some(counts(&b, &[("src/b.rs", 7)])), 0));
    assert!(
        lines[3].contains("carrying the counts measured at bbbbbbbbbbbb, as"),
        "{lines:#?}"
    );

    let lines = said(&chained(None, 0));
    assert!(
        lines[3].contains(
            "carrying the counts of the campaigns before it, as the last one reached no mutant"
        ),
        "{lines:#?}"
    );

    // A last campaign that tried mutants carries nothing it has to say.
    let lines = said(&chained(Some(counts(&c, &[("src/c.rs", 7)])), 2));
    assert!(lines[2].ends_with("tried 2"), "{lines:#?}");
    assert!(!lines[3].contains("carrying"), "{lines:#?}");
    assert!(lines[3].contains("a sample of 1/3 of 0"), "{lines:#?}");

    // Nor one that stopped short: its count is not one of no mutant.
    let mut stopped = chained(Some(counts(&a, &[("src/a.rs", 5)])), 0);
    stopped.stopped = Some(mutants::Stopped::Deadline { minutes: 68 });
    let lines = said(&stopped);
    assert!(!lines[2].contains("reached no mutant"), "{lines:#?}");
    assert!(!lines[3].contains("carrying"), "{lines:#?}");
}

/// The pace a campaign measured is kept when it tried enough mutants, and
/// is what the next campaign is handed; a campaign that tried too few, or
/// said no pace, leaves the one on file. A pace file that cannot be read
/// is none.
#[test]
fn a_campaigns_pace_is_kept_for_the_next_when_it_tried_enough() {
    let hq = tempfile::tempdir().unwrap();
    let log = |tried: u32, pace: &str| {
        format!(
            "{{\"sampled\":1,\"listed\":{tried}{pace}}}\n\
             {{\"campaign\":\"done\",\"tried\":{tried},\"found\":{tried},\"missed\":0}}\n"
        )
    };
    assert_eq!(mutants::read_pace(hq.path()), None);
    mutants::keep_pace(hq.path(), &log(mutants::PACE_TRIED, ",\"pace\":47")).unwrap();
    assert_eq!(mutants::read_pace(hq.path()), Some(47));
    mutants::keep_pace(hq.path(), &log(mutants::PACE_TRIED - 1, ",\"pace\":9")).unwrap();
    assert_eq!(mutants::read_pace(hq.path()), Some(47), "too few tried");
    mutants::keep_pace(hq.path(), &log(20, "")).unwrap();
    assert_eq!(mutants::read_pace(hq.path()), Some(47), "no pace said");
    mutants::keep_pace(hq.path(), &log(20, ",\"pace\":30")).unwrap();
    assert_eq!(mutants::read_pace(hq.path()), Some(30));
    std::fs::write(hq.path().join(mutants::PACE_FILE), "not json").unwrap();
    assert_eq!(mutants::read_pace(hq.path()), None);
}

// ---------------------------------------------------------------------------
// Campaigns outside missions (SPEC 4.4): `nunki mutants`.
// ---------------------------------------------------------------------------

/// A campaign outside missions, filed in `slot` as in flight, on `dev` at
/// `commit`, since `since` on the files `changed`, its log `log`.
fn off_mission_filed(
    project: &nunki::project::Project,
    slot: &str,
    log: &Path,
    commit: &str,
    since: Option<(&str, Option<&[&str]>)>,
) {
    mutants::write_running(
        &project.hq_root,
        slot,
        &mutants::Running {
            off_mission: Some(mutants::OffMission {
                base: "dev".into(),
                commit: commit.into(),
                since: since.map(|(s, _)| s.to_string()),
                changed: since
                    .and_then(|(_, changed)| changed)
                    .map(|c| c.iter().map(|f| f.to_string()).collect()),
                owed: None,
            }),
            chain: Default::default(),
            fingerprint: format!("off-mission-{commit}"),
            head: commit.into(),
            started_at: "2026-10-16T02:00:00Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: log.to_path_buf(),
            deadline_minutes: 720,
        },
    )
    .unwrap();
}

/// An engine whose container is up and whose campaign's script has ended,
/// with nothing of it left: what a campaign that finished leaves.
fn ended_engine() -> std::sync::Arc<dyn nunki::engine::Engine> {
    use nunki::engine::{ExecOutput, fake::FakeEngine};
    std::sync::Arc::new(
        stops_whole(FakeEngine::default())
            .with_liveness("cafe1234", nunki::engine::Liveness::Running)
            .with_exec(ExecOutput {
                status: 0,
                stdout: "nunki-run-ended\n".into(),
                stderr: String::new(),
            }),
    )
}

/// A slot with a profile, as a mission's launch leaves it.
fn with_profile(dir: &Path) -> (nunki::project::Project, nunki::slot::Slot) {
    let (project, slot) = context(dir);
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    (project, slot)
}

/// A mission never reads back a campaign outside missions: its reading of
/// the slot, the launch of its campaign, refuse it — naming `nunki mutants
/// status` — and leave it filed, and the mission's file untouched. The other
/// way round, a mission's campaign is not read back as one outside missions.
#[test]
fn a_mission_never_reads_back_a_campaign_outside_missions() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = with_profile(dir.path());
    let mission = dir.path().join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    let log = dir.path().join("off.log");
    std::fs::write(
        &log,
        "{\"campaign\":\"done\",\"tried\":3,\"found\":3,\"missed\":0}\n",
    )
    .unwrap();
    off_mission_filed(&project, &slot.name, &log, "aaaaaaaaaaaaaaaa", None);
    let record = mutants::running_path(&project.hq_root, &slot.name);
    let before = std::fs::read(&record).unwrap();

    let err = mutants::read_back(&project, &slot, ended_engine(), &mission).unwrap_err();
    assert!(
        matches!(err, mutants::MutantsError::OffMission { .. }),
        "{err}"
    );
    assert!(
        err.to_string()
            .contains("`nunki mutants status` reads it back"),
        "{err}"
    );
    let err = mutants::campaign(
        &project,
        &slot,
        ended_engine(),
        &mission,
        "rust",
        &mutants::Asked {
            base: "dev",
            budget_minutes: 45,
            replay: mutants::Replay::WhenChanged,
            rigor: nunki::mission::Rigor::Standard,
            threshold: 80,
            hardening: &[],
        },
    )
    .unwrap_err();
    assert!(
        matches!(err, mutants::MutantsError::OffMission { .. }),
        "{err}"
    );
    assert_eq!(std::fs::read(&record).unwrap(), before);
    assert_eq!(mutants::read(&mission).unwrap(), None);

    // A mission's campaign, the other way round.
    mutants::forget_running(&project.hq_root, &slot.name).unwrap();
    mutants::write_running(
        &project.hq_root,
        &slot.name,
        &mutants::Running {
            off_mission: None,
            ..mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .unwrap_or(mutants::Running {
                    off_mission: None,
                    chain: Default::default(),
                    fingerprint: "abc1234".into(),
                    head: "h".into(),
                    started_at: "2026-10-16T02:00:00Z".into(),
                    container: "cafe1234".into(),
                    pid: Some(41),
                    log: log.clone(),
                    deadline_minutes: 45,
                })
        },
    )
    .unwrap();
    let err = mutants::read_back_off_mission(&project, &slot, ended_engine()).unwrap_err();
    assert!(
        matches!(err, mutants::MutantsError::MissionCampaign { .. }),
        "{err}"
    );
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some()
    );
}

/// A campaign outside missions that finished is read back into the debt.
/// One on the whole code replaces the debt; one on the files changed since
/// replaces what the debt owed in those files with what it found there, and
/// keeps the rest. One that never said it finished leaves the debt as it
/// was. The record is forgotten each time.
#[test]
fn a_campaign_outside_missions_is_read_back_into_the_debt() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = with_profile(dir.path());
    let log = dir.path().join("off.log");
    let survivor = |id: &str, file: &str, description: &str| {
        format!(
            "{{\"id\":\"{id}\",\"file\":\"{file}\",\"line\":3,\"description\":\"{description}\"}}\n"
        )
    };
    let done = |tried: u32, missed: u32| {
        format!(
            "{{\"campaign\":\"done\",\"tried\":{tried},\"found\":{tried},\"missed\":{missed}}}\n"
        )
    };
    let read = |commit: &str, since: Option<(&str, Option<&[&str]>)>, text: String| {
        std::fs::write(&log, text).unwrap();
        off_mission_filed(&project, &slot.name, &log, commit, since);
        let progress = mutants::read_back_off_mission(&project, &slot, ended_engine())
            .unwrap()
            .expect("filed");
        assert!(
            mutants::read_running(&project.hq_root, &slot.name)
                .unwrap()
                .is_none()
        );
        (
            progress,
            nunki::offmission::read_debt(&project.hq_root).unwrap(),
        )
    };

    let (progress, debt) = read(
        "aaaaaaaaaaaaaaaa",
        None,
        survivor("a", "src/lib.rs", "replace one")
            + &survivor("b", "src/other.rs", "replace two")
            + &done(10, 2),
    );
    assert!(
        matches!(progress, mutants::Progress::Finished { survivors: 2, .. }),
        "{progress:?}"
    );
    assert_eq!(debt.owed.len(), 2);
    let last = debt.last.clone().unwrap();
    assert!(last.whole);
    assert_eq!(
        (last.commit.as_str(), last.tried),
        ("aaaaaaaaaaaaaaaa", Some(10))
    );

    // Since the last, on `src/lib.rs` only: what it found there replaces
    // what was owed there, `src/other.rs` keeps its survivor.
    let (_, debt) = read(
        "bbbbbbbbbbbbbbbb",
        Some(("aaaaaaaaaaaaaaaa", Some(&["src/lib.rs"]))),
        survivor("a2", "src/lib.rs", "replace one")
            + &survivor("c", "src/lib.rs", "replace three")
            + &done(4, 2),
    );
    let owed: Vec<(&str, &str)> = debt
        .owed
        .iter()
        .map(|o| (o.survivor.id.as_str(), o.found_at.as_str()))
        .collect();
    assert_eq!(
        owed,
        [
            ("b", "aaaaaaaaaaaaaaaa"),
            ("a2", "bbbbbbbbbbbbbbbb"),
            ("c", "bbbbbbbbbbbbbbbb"),
        ]
    );
    assert!(!debt.last.clone().unwrap().whole);

    // Never said it finished: the debt stays.
    let (progress, after) = read(
        "cccccccccccccccc",
        Some(("bbbbbbbbbbbbbbbb", Some(&["src/lib.rs"]))),
        survivor("d", "src/lib.rs", "x"),
    );
    assert!(
        matches!(progress, mutants::Progress::CouldNotRun(_)),
        "{progress:?}"
    );
    assert_eq!(after, debt);

    // The whole code again: the debt is what it found.
    let (_, debt) = read(
        "dddddddddddddddd",
        None,
        survivor("e", "src/lib.rs", "replace four") + &done(12, 1),
    );
    assert_eq!(debt.owed.len(), 1);
    assert_eq!(debt.owed[0].survivor.description, "replace four");
    assert!(nunki::offmission::debt_said(&debt).contains("1 survivor(s) owed"));
}

/// What the debt owes after each campaign outside missions (SPEC 4.4).
///
/// One on what changed since measured each changed file again whole: the
/// debt replaces what it owed in those files — removed ones included — with
/// what it found there, and keeps the other files' survivors. No survivor
/// owed is matched to one found by its key: two found under one key are
/// two (what cargo-mutants 27.1.0 lists for `a > b && c > d`), a new one
/// never takes an old one's entry, and one found again carries what the
/// campaign said of it, not what an older campaign said. No two entries
/// share an id, even from a record that names no changed files.
#[test]
fn a_debt_keeps_every_survivor_its_campaigns_found() {
    use nunki::offmission::{Debt, Measured, settled};
    let at = |file: &str, line: u32, col: u32| mutants::Survivor {
        id: format!("{file}:{line}:{col}: replace > with == in keep"),
        file: file.into(),
        line,
        end_line: Some(line),
        description: "replace > with == in keep".into(),
        outcome: None,
        refused: None,
        found_on: None,
    };
    let measured = |commit: &str, whole: bool| Measured {
        base: "dev".into(),
        commit: commit.into(),
        date: "2026-10-16T12:00:00Z".into(),
        whole,
        tried: Some(10),
    };
    let owed = |debt: &Debt| -> Vec<(String, String)> {
        debt.owed
            .iter()
            .map(|o| (o.survivor.id.clone(), o.found_at.clone()))
            .collect()
    };
    let pair = |s: &mutants::Survivor, commit: &str| (s.id.clone(), commit.to_string());
    let lib = ["src/lib.rs".to_string()];
    let (a, b) = (at("src/lib.rs", 2, 7), at("src/lib.rs", 2, 16));

    // Two survivors under one key, from one campaign: both owed.
    let twins = settled(
        Debt::default(),
        vec![a.clone(), b.clone()],
        measured("c1", true),
        None,
    );
    assert_eq!(owed(&twins), [pair(&a, "c1"), pair(&b, "c1")]);

    // A new survivor under A's key, on a line added to A's file: the file is
    // measured again whole, A found again beside it, and both are owed.
    let only_a = settled(Debt::default(), vec![a.clone()], measured("c1", true), None);
    let added = at("src/lib.rs", 3, 14);
    let both = settled(
        only_a.clone(),
        vec![a.clone(), added.clone()],
        measured("c2", false),
        Some(&lib),
    );
    assert_eq!(owed(&both), [pair(&a, "c2"), pair(&added, "c2")]);

    // A line inserted above A: a new survivor lands on A's old id, A moves
    // to the next line, and the debt owes both, once each.
    let shifted = at("src/lib.rs", 3, 7);
    let below = settled(
        Debt::default(),
        vec![shifted.clone()],
        measured("c1", true),
        None,
    );
    let moved = at("src/lib.rs", 4, 7);
    let after = settled(
        below,
        vec![shifted.clone(), moved.clone()],
        measured("c2", false),
        Some(&lib),
    );
    assert_eq!(owed(&after), [pair(&shifted, "c2"), pair(&moved, "c2")]);

    // Found again under its id, A carries what this campaign said of it: an
    // older campaign's proposal on code that has changed since is gone.
    let mut proposed = only_a.clone();
    proposed.owed[0].survivor.outcome = Some(mutants::Triage::ProposedByNunki {
        why: "older code".into(),
        from: mutants::ProposedFrom::Registry {
            mission: "m".into(),
            commit: "c0".into(),
            date: "2026-10-01T00:00:00Z".into(),
        },
    });
    let again = settled(proposed, vec![a.clone()], measured("c2", false), Some(&lib));
    assert_eq!(owed(&again), [pair(&a, "c2")]);
    assert_eq!(again.owed[0].survivor.outcome, None);

    // A changed file where nothing survives any more owes nothing; a file
    // removed, nothing; an unchanged file keeps its survivor as it was.
    let other = at("src/other.rs", 5, 9);
    let gone = at("src/gone.rs", 1, 3);
    let three = settled(
        Debt::default(),
        vec![a.clone(), other.clone(), gone.clone()],
        measured("c1", true),
        None,
    );
    let changed = ["src/lib.rs".to_string(), "src/gone.rs".to_string()];
    let kept = settled(three.clone(), vec![], measured("c2", false), Some(&changed));
    assert_eq!(owed(&kept), [pair(&other, "c1")]);

    // A record that names no changed files measured lines: nothing is
    // dropped by file, and one found under an id already owed replaces it.
    let legacy = settled(
        three.clone(),
        vec![added.clone()],
        measured("c2", false),
        None,
    );
    assert_eq!(
        owed(&legacy),
        [
            pair(&a, "c1"),
            pair(&other, "c1"),
            pair(&gone, "c1"),
            pair(&added, "c2")
        ]
    );
    let legacy = settled(three, vec![a.clone()], measured("c2", false), None);
    assert_eq!(
        owed(&legacy),
        [pair(&other, "c1"), pair(&gone, "c1"), pair(&a, "c2")]
    );
}

/// `run` starts nothing while a campaign is filed in the slot, and nothing
/// in a slot no mission ever ran in: no profile, no container.
#[test]
fn a_campaign_outside_missions_starts_only_where_nothing_is_filed() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let asked = nunki::offmission::Asked {
        base: "dev",
        form: nunki::offmission::Form::Whole,
        minutes: 720,
    };
    let err = nunki::offmission::run(&project, &slot, ended_engine(), "rust", &asked).unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::NoProfile(_)),
        "{err}"
    );

    let (project, slot) = with_profile(&dir.path().join("second"));
    let log = dir.path().join("off.log");
    std::fs::write(&log, "").unwrap();
    off_mission_filed(&project, &slot.name, &log, "aaaaaaaaaaaaaaaa", None);
    let record = mutants::running_path(&project.hq_root, &slot.name);
    let before = std::fs::read(&record).unwrap();
    for _ in 0..3 {
        let err =
            nunki::offmission::run(&project, &slot, ended_engine(), "rust", &asked).unwrap_err();
        assert!(
            matches!(err, nunki::offmission::OffMissionError::InFlight { .. }),
            "{err}"
        );
        assert!(
            err.to_string()
                .contains("`nunki mutants status` reads it back"),
            "{err}"
        );
    }
    assert_eq!(std::fs::read(&record).unwrap(), before);
}

/// `nunki mutants status`, asked again and again with nothing filed, says
/// the debt and files nothing: polling it never starts a campaign.
#[test]
fn asking_for_the_status_outside_missions_never_starts_a_campaign() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let user_home = dir.path().join("home");
    let home = common::project_home(&root, &user_home, "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    for _ in 0..3 {
        let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
            .arg("-C")
            .arg(&root)
            .args(["mutants", "status"])
            .env("HOME", &user_home)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{said}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            said.contains("no campaign outside missions has completed on this project"),
            "{said}"
        );
    }
    let campaigns = hq_root.join("campaigns");
    let filed = std::fs::read_dir(&campaigns)
        .map(|entries| entries.count())
        .unwrap_or(0);
    assert_eq!(filed, 0, "a campaign was filed by asking for the status");
    assert!(!nunki::offmission::debt_path(&hq_root).exists());
}

/// The code of a project whose base a campaign outside missions ran on, at
/// the commit it returns: `keep`'s `a > b` once, `a + 1` twice, and
/// `twins`' two `>` under one description, as cargo-mutants 27.1.0 names
/// them for `a > b && c > d`.
fn debt_code(tree: &Path) -> String {
    write(
        tree,
        "src/keep.rs",
        "pub fn keep(a: u8, b: u8) -> bool {\n    a > b\n}\n\
         pub fn twice(a: u8) -> u8 {\n    a + 1\n}\n\
         pub fn again(a: u8) -> u8 {\n    a + 1\n}\n",
    );
    write(
        tree,
        "src/twins.rs",
        "pub fn keep(a: u8, b: u8, c: u8, d: u8) -> bool {\n    a > b && c > d\n}\n",
    );
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-q", "-m", "code"]);
    git(tree, &["rev-parse", "HEAD"])
}

fn owed(id: &str, line: u32, description: &str, found_at: &str) -> nunki::offmission::Owed {
    let file = id.split(':').next().unwrap().to_string();
    nunki::offmission::Owed {
        survivor: Survivor {
            id: id.to_string(),
            file,
            line,
            end_line: Some(line),
            description: description.to_string(),
            outcome: None,
            refused: None,
            found_on: None,
        },
        found_at: found_at.to_string(),
    }
}

const OWED_KEEP: &str = "src/keep.rs:2:7: replace > with == in keep";
const OWED_TWICE: &str = "src/keep.rs:5:7: replace + with - in twice";
const OWED_TWIN_A: &str = "src/twins.rs:2:7: replace > with == in keep";
const OWED_TWIN_B: &str = "src/twins.rs:2:16: replace > with == in keep";

/// A debt on file, as a campaign outside missions at `commit` leaves it.
fn file_debt(project: &nunki::project::Project, owed: Vec<nunki::offmission::Owed>, commit: &str) {
    let debt = nunki::offmission::Debt {
        owed,
        last: Some(nunki::offmission::Measured {
            base: "dev".into(),
            commit: commit.into(),
            date: "2026-10-16T12:00:00Z".into(),
            whole: true,
            tried: Some(40),
        }),
    };
    std::fs::create_dir_all(&project.hq_root).unwrap();
    std::fs::write(
        nunki::offmission::debt_path(&project.hq_root),
        serde_json::to_string_pretty(&debt).unwrap(),
    )
    .unwrap();
}

fn the_debt(project: &nunki::project::Project) -> Vec<u8> {
    std::fs::read(nunki::offmission::debt_path(&project.hq_root)).unwrap()
}

fn the_registry(project: &nunki::project::Project) -> Option<Vec<u8>> {
    std::fs::read(equivalences::path(&project.hq_root)).ok()
}

/// `nunki mutants debt --equivalent` rules a survivor of the debt in the
/// registry of equivalences — found at the commit its campaign ran on, read
/// in the human's own repository, its mission the campaign's name — and it
/// leaves the debt. A mission's campaign later meeting the same code, moved
/// down a line, is proposed that ruling.
#[test]
fn a_survivor_of_the_debt_ruled_equivalent_enters_the_registry_missions_read() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _slot) = context(dir.path());
    let commit = debt_code(&project.root);
    file_debt(
        &project,
        vec![
            owed(OWED_KEEP, 2, "replace > with == in keep", &commit),
            owed(OWED_TWICE, 5, "replace + with - in twice", &commit),
        ],
        &commit,
    );

    nunki::offmission::rule_equivalent(
        &project,
        OWED_KEEP,
        "a > b and a == b agree on every input keep is given",
    )
    .unwrap();

    let registry = equivalences::read(&project.hq_root).unwrap();
    assert_eq!(registry.entries.len(), 1);
    let entry = &registry.entries[0];
    assert_eq!(
        (entry.file.as_str(), entry.description.as_str()),
        ("src/keep.rs", "replace > with == in keep")
    );
    assert_eq!(entry.line, equivalences::span_digest(&["a > b"]));
    assert_eq!(entry.lines, 1);
    assert_eq!(entry.commit, commit);
    assert_eq!(entry.mission, nunki::offmission::campaign_id(&commit));
    assert!(entry.mission.starts_with("off-mission-"));
    let debt = nunki::offmission::read_debt(&project.hq_root).unwrap();
    let left: Vec<&str> = debt.owed.iter().map(|o| o.survivor.id.as_str()).collect();
    assert_eq!(left, [OWED_TWICE]);

    // A mission's campaign, a line added above `keep`.
    let tree = &project.root;
    write(
        tree,
        "src/keep.rs",
        &format!(
            "// moved\n{}",
            std::fs::read_to_string(tree.join("src/keep.rs")).unwrap()
        ),
    );
    git(tree, &["commit", "-q", "-am", "moved"]);
    let mut found = vec![Survivor {
        id: "src/keep.rs:3:7: replace > with == in keep".into(),
        file: "src/keep.rs".into(),
        line: 3,
        end_line: Some(3),
        description: "replace > with == in keep".into(),
        outcome: None,
        refused: None,
        found_on: None,
    }];
    let applied = equivalences::apply(&registry, &mut found, |s| {
        equivalences::identify(tree, "HEAD", s).ok()
    });
    assert_eq!(applied, 1);
    assert!(
        matches!(
            &found[0].outcome,
            Some(Triage::ProposedByNunki {
                from: mutants::ProposedFrom::Registry { mission, commit: at, .. },
                ..
            }) if *mission == nunki::offmission::campaign_id(&commit) && *at == commit
        ),
        "{:?}",
        found[0].outcome
    );
}

/// Nothing is ruled — the registry and the debt left byte for byte — when
/// the registry cannot tell which code the ruling is about: the code
/// occurs twice in its file, two survivors of the debt share the mutation,
/// the commit that found it is not in the human's repository. Nor without
/// a sentence, nor on a survivor the debt does not owe.
#[test]
fn a_ruling_on_the_debt_the_registry_cannot_take_rules_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _slot) = context(dir.path());
    let commit = debt_code(&project.root);
    let gone = "0123456789abcdef0123456789abcdef01234567";
    file_debt(
        &project,
        vec![
            owed(OWED_TWICE, 5, "replace + with - in twice", &commit),
            owed(OWED_TWIN_A, 2, "replace > with == in keep", &commit),
            owed(OWED_TWIN_B, 2, "replace > with == in keep", &commit),
            owed(OWED_KEEP, 2, "replace > with == in keep", gone),
        ],
        &commit,
    );
    let debt = the_debt(&project);
    let refused = |id: &str, why: &str| {
        let err = nunki::offmission::rule_equivalent(&project, id, why).unwrap_err();
        assert_eq!(the_debt(&project), debt, "{id}: {err}");
        assert_eq!(the_registry(&project), None, "{id}: {err}");
        err
    };

    let err = refused(OWED_TWICE, "one more or one less, the caller cannot tell");
    assert!(err.to_string().contains("occurs 2 times"), "{err}");
    assert!(err.to_string().contains("still owes"), "{err}");
    let err = refused(OWED_TWIN_A, "the same");
    assert!(
        err.to_string().contains("the debt holds 2 survivors"),
        "{err}"
    );
    let err = refused(OWED_KEEP, "the same");
    assert!(err.to_string().contains("cannot be read at"), "{err}");
    let err = refused("src/keep.rs:9:9: not owed", "the same");
    assert!(
        matches!(err, nunki::offmission::OffMissionError::NotOwed(_)),
        "{err}"
    );
    let err = refused(OWED_TWICE, "  ");
    assert!(
        matches!(err, nunki::offmission::OffMissionError::Blank),
        "{err}"
    );
}

/// A proposal on the debt, from the registry entry given on `mission` at
/// `c0ffee`.
fn proposed(mut o: nunki::offmission::Owed, why: &str, mission: &str) -> nunki::offmission::Owed {
    o.survivor.outcome = Some(Triage::ProposedByNunki {
        why: why.into(),
        from: mutants::ProposedFrom::Registry {
            mission: mission.into(),
            commit: "c0ffee".into(),
            date: "2026-10-01T00:00:00Z".into(),
        },
    });
    o
}

fn registry_entry(
    file: &str,
    description: &str,
    line: &str,
    why: &str,
    mission: &str,
) -> equivalences::Entry {
    equivalences::Entry {
        file: file.into(),
        description: description.into(),
        line: equivalences::span_digest(&[line]),
        lines: 1,
        why: why.into(),
        by: "the HQ".into(),
        mission: mission.into(),
        commit: "c0ffee".into(),
        date: "2026-10-01T00:00:00Z".into(),
        ratified: vec![],
    }
}

const OWED_AGAIN: &str = "src/keep.rs:8:7: replace + with * in again";

/// The registry's proposal on a survivor of the debt is ratified: the entry
/// it came from keeps its origin and records the ratification, named after
/// the campaign that found it, and the survivor leaves the debt. `--all`
/// ratifies exactly what it listed, and nothing when the listing is stale;
/// a survivor without a proposal is refused.
///
/// A proposal whose entry was lifted since, or replaced by a newer ruling on
/// the same mutation, is not ratified and not listed for `--all`: entering
/// its sentence again would undo the lift, or overwrite the newer ruling.
/// The registry and the debt are left byte for byte.
#[test]
fn the_registrys_proposals_on_the_debt_are_ratified_and_settled() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _slot) = context(dir.path());
    let commit = debt_code(&project.root);
    let entry = registry_entry(
        "src/keep.rs",
        "replace > with == in keep",
        "a > b",
        "keep is only given distinct values",
        "m1",
    );
    let newer = registry_entry(
        "src/keep.rs",
        "replace + with * in again",
        "a + 1",
        "a newer ruling",
        "m-new",
    );
    equivalences::write(
        &project.hq_root,
        &equivalences::Registry {
            entries: vec![entry.clone(), newer.clone()],
        },
    )
    .unwrap();
    file_debt(
        &project,
        vec![
            proposed(
                owed(OWED_KEEP, 2, "replace > with == in keep", &commit),
                "keep is only given distinct values",
                "m1",
            ),
            owed(OWED_TWICE, 5, "replace + with - in twice", &commit),
            proposed(
                owed(OWED_TWIN_A, 2, "replace > with == in keep", &commit),
                "both sides are given 0",
                "m-lifted",
            ),
            proposed(
                owed(OWED_AGAIN, 8, "replace + with * in again", &commit),
                "an older ruling",
                "m-old",
            ),
        ],
        &commit,
    );

    let err = nunki::offmission::ratify(&project, OWED_TWICE).unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::NoProposal(_)),
        "{err}"
    );
    let (debt, registry) = (the_debt(&project), the_registry(&project));
    for gone in [OWED_TWIN_A, OWED_AGAIN] {
        let err = nunki::offmission::ratify(&project, gone).unwrap_err();
        assert!(
            err.to_string().contains("was lifted or replaced since"),
            "{gone}: {err}"
        );
        assert_eq!(the_debt(&project), debt, "{gone}");
        assert_eq!(the_registry(&project), registry, "{gone}");
    }
    let listed = nunki::offmission::pending(&project).unwrap();
    let ids: Vec<&str> = listed.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, [OWED_KEEP]);

    // A stale listing ratifies nothing.
    let mut stale = listed.clone();
    stale[0].why = "another sentence".into();
    let err = nunki::offmission::ratify_all(&project, &stale).unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::Changed(_)),
        "{err}"
    );
    assert_eq!(the_debt(&project), debt);

    let done = nunki::offmission::ratify_all(&project, &listed).unwrap();
    assert_eq!(done, [OWED_KEEP]);
    let after = equivalences::read(&project.hq_root).unwrap();
    assert_eq!(after.entries.len(), 2);
    let kept = &after.entries[0];
    assert_eq!(
        (kept.mission.as_str(), kept.why.as_str()),
        ("m1", entry.why.as_str()),
        "the entry keeps its origin"
    );
    assert_eq!(kept.ratified.len(), 1);
    assert_eq!(
        (
            kept.ratified[0].mission.as_str(),
            kept.ratified[0].commit.as_str()
        ),
        (
            nunki::offmission::campaign_id(&commit).as_str(),
            commit.as_str()
        )
    );
    assert_eq!(after.entries[1], newer, "the newer ruling is untouched");
    let left: Vec<String> = nunki::offmission::read_debt(&project.hq_root)
        .unwrap()
        .owed
        .iter()
        .map(|o| o.survivor.id.clone())
        .collect();
    assert_eq!(left, [OWED_TWICE, OWED_TWIN_A, OWED_AGAIN]);
}

/// The listing names each survivor owed, the commit that found it, the
/// registry's proposal on it, and the survivors that share a mutation; the
/// debt's line counts the proposals. A proposal whose entry the registry no
/// longer holds is said to be one that cannot be ratified, and so is every
/// proposal when the registry cannot be read.
#[test]
fn the_debt_is_listed_with_what_the_registry_proposes() {
    let found = "aaaaaaaaaaaaaaaaaaaa";
    let debt = nunki::offmission::Debt {
        owed: vec![
            proposed(
                owed(OWED_KEEP, 2, "replace > with == in keep", found),
                "keep is only given distinct values",
                "m1",
            ),
            owed(OWED_TWIN_A, 2, "replace > with == in keep", found),
            owed(OWED_TWIN_B, 2, "replace > with == in keep", found),
            proposed(
                owed(OWED_AGAIN, 8, "replace + with * in again", found),
                "an older ruling",
                "m-old",
            ),
        ],
        last: Some(nunki::offmission::Measured {
            base: "dev".into(),
            commit: found.into(),
            date: "2026-10-16T12:00:00Z".into(),
            whole: false,
            tried: Some(9),
        }),
    };
    let registry = equivalences::Registry {
        entries: vec![registry_entry(
            "src/keep.rs",
            "replace > with == in keep",
            "a > b",
            "keep is only given distinct values",
            "m1",
        )],
    };
    let said = nunki::offmission::listing(&debt, Some(&registry));
    for line in [
        OWED_KEEP,
        "  found at aaaaaaaaaaaa, line 2",
        "  proposed equivalent, from the registry: ruled on mission m1 at c0ffee — keep is only \
         given distinct values\nsrc/twins.rs:2:7",
        OWED_TWIN_B,
        "  2 survivors of the debt share this mutation",
        "  proposed equivalent, from the registry: ruled on mission m-old at c0ffee — an older \
         ruling\n  its entry was lifted or replaced since, so it cannot be ratified",
        "debt  4 survivor(s) owed, 2 of them proposed equivalent by the registry",
    ] {
        assert!(said.contains(line), "{line:?} not in:\n{said}");
    }
    assert_eq!(said.matches("share this mutation").count(), 2, "{said}");
    assert_eq!(said.matches("cannot be ratified").count(), 1, "{said}");

    let unread = nunki::offmission::listing(&debt, None);
    assert_eq!(
        unread
            .matches("the registry cannot be read, so it cannot be ratified now")
            .count(),
        2,
        "{unread}"
    );
}

/// The debt's writers hold its lock: while another holds it, a ruling is
/// refused and a campaign outside missions that ended is not read back —
/// it stays filed, the debt as it was — and once the lock is free, it is.
#[test]
fn the_debt_is_written_only_under_its_lock() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = with_profile(dir.path());
    let commit = debt_code(&project.root);
    file_debt(
        &project,
        vec![owed(OWED_KEEP, 2, "replace > with == in keep", &commit)],
        &commit,
    );
    let log = dir.path().join("off.log");
    std::fs::write(
        &log,
        "{\"campaign\":\"done\",\"tried\":3,\"found\":3,\"missed\":0}\n",
    )
    .unwrap();
    off_mission_filed(&project, &slot.name, &log, &commit, None);
    let debt = the_debt(&project);

    let locks = project.hq_root.join("locks");
    std::fs::create_dir_all(&locks).unwrap();
    let held = nunki::state::SlotLock::acquire(&locks, ".debt", "a test").unwrap();
    let err = nunki::offmission::rule_equivalent(&project, OWED_KEEP, "the same").unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::Locked(_)),
        "{err}"
    );
    let err = mutants::read_back_off_mission(&project, &slot, ended_engine()).unwrap_err();
    assert!(matches!(err, mutants::MutantsError::DebtLocked(_)), "{err}");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "the campaign was forgotten unrecorded"
    );
    assert_eq!(the_debt(&project), debt);
    assert_eq!(the_registry(&project), None);

    drop(held);
    mutants::read_back_off_mission(&project, &slot, ended_engine())
        .unwrap()
        .expect("filed");
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_none()
    );
    assert!(
        nunki::offmission::read_debt(&project.hq_root)
            .unwrap()
            .owed
            .is_empty()
    );
}

/// The real binary: `nunki mutants debt` lists an empty debt, and the
/// ruling verbs refuse what they cannot rule on, failing, starting nothing
/// and writing nothing; with nothing proposed, `--ratify --all` says so and
/// succeeds.
#[test]
fn the_debt_verb_lists_and_refuses_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let user_home = dir.path().join("home");
    let home = common::project_home(&root, &user_home, "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    let nunki = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_nunki"))
            .arg("-C")
            .arg(&root)
            .arg("mutants")
            .arg("debt")
            .args(args)
            .env("HOME", &user_home)
            .output()
            .unwrap()
    };
    let out = nunki(&[]);
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("debt  no campaign outside missions has completed on this project"),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    // Each refusal fails the verb; nothing to ratify is no failure.
    for (args, said, ok) in [
        (&["--equivalent", "x"][..], "--because", false),
        (&["--ratify"][..], "or takes --all", false),
        (&["--ratify", "x", "--all"][..], "names no survivor", false),
        (
            &["--equivalent", "x", "--because", "why"][..],
            "is owed",
            false,
        ),
        (&["--ratify", "x"][..], "is owed", false),
        (&["--ratify", "--all"][..], "proposes nothing", true),
    ] {
        let out = nunki(args);
        let both = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(both.contains(said), "{args:?}: {both}");
        assert_eq!(out.status.success(), ok, "{args:?}: {both}");
    }
    assert!(!nunki::offmission::debt_path(&hq_root).exists());
    assert!(!equivalences::path(&hq_root).exists());
}

/// A registry entry as the registry's proposal on `owed` names it: the same
/// mutation, mission, commit, date and sentence.
fn entry_of(owed: &nunki::offmission::Owed, line: &str) -> equivalences::Entry {
    let Some(Triage::ProposedByNunki {
        why,
        from:
            mutants::ProposedFrom::Registry {
                mission,
                commit,
                date,
            },
    }) = &owed.survivor.outcome
    else {
        panic!("not a registry proposal");
    };
    equivalences::Entry {
        file: owed.survivor.file.clone(),
        description: owed.survivor.description.clone(),
        line: equivalences::span_digest(&[line]),
        lines: 1,
        why: why.clone(),
        by: "the HQ".into(),
        mission: mission.clone(),
        commit: commit.clone(),
        date: date.clone(),
        ratified: vec![],
    }
}

/// A proposal of the debt is ratified only on the entry it came from, as it
/// stood: an entry lifted and given again on the same mission and commit —
/// a newer date, or another sentence — is another ruling, and so refused,
/// as is a proposal on a survivor that shares its mutation with another of
/// the debt, which `--all` does not list. Several are ratified in one write
/// of the registry, or none: one that cannot be leaves it byte for byte.
#[test]
fn a_ratification_on_the_debt_holds_only_on_its_entry_as_it_stood() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _slot) = context(dir.path());
    let commit = debt_code(&project.root);
    let keep = proposed(
        owed(OWED_KEEP, 2, "replace > with == in keep", &commit),
        "keep is only given distinct values",
        "m1",
    );
    let twin = proposed(
        owed(OWED_TWIN_A, 2, "replace > with == in keep", &commit),
        "both sides are given 0",
        "m2",
    );
    let refused = |debt: Vec<nunki::offmission::Owed>,
                   entries: Vec<equivalences::Entry>,
                   id: &str,
                   said: &str| {
        file_debt(&project, debt, &commit);
        equivalences::write(&project.hq_root, &equivalences::Registry { entries }).unwrap();
        let (debt, registry) = (the_debt(&project), the_registry(&project));
        let err = nunki::offmission::ratify(&project, id).unwrap_err();
        assert!(err.to_string().contains(said), "{id}: {err}");
        assert_eq!(the_debt(&project), debt, "{id}");
        assert_eq!(the_registry(&project), registry, "{id}");
        assert!(
            nunki::offmission::pending(&project).unwrap().is_empty(),
            "{id} listed for --all"
        );
    };

    let mut later = entry_of(&keep, "a > b");
    later.date = "2026-10-02T00:00:00Z".into();
    refused(
        vec![keep.clone()],
        vec![later],
        OWED_KEEP,
        "lifted or replaced",
    );
    let mut reworded = entry_of(&keep, "a > b");
    reworded.why = "another sentence".into();
    refused(
        vec![keep.clone()],
        vec![reworded],
        OWED_KEEP,
        "lifted or replaced",
    );
    refused(
        vec![
            twin.clone(),
            owed(OWED_TWIN_B, 2, "replace > with == in keep", &commit),
        ],
        vec![entry_of(&twin, "    a > b && c > d")],
        OWED_TWIN_A,
        "the debt holds 2 survivors",
    );

    // Two asked in one write, the second's entry gone: neither is recorded.
    file_debt(&project, vec![keep.clone(), twin.clone()], &commit);
    equivalences::write(
        &project.hq_root,
        &equivalences::Registry {
            entries: vec![entry_of(&keep, "a > b")],
        },
    )
    .unwrap();
    let registry = the_registry(&project);
    let campaign = nunki::offmission::campaign_id(&commit);
    let each = [OWED_KEEP, OWED_TWIN_A].map(|id| equivalences::Ratifying {
        id,
        found_at: &commit,
        campaign: &campaign,
    });
    let owing = equivalences::Owing {
        hq_root: &project.hq_root,
        root: &project.root,
        by: "the HQ",
    };
    let survivors = [keep.survivor.clone(), twin.survivor.clone()];
    let registered = equivalences::ratified_owed(&owing, &survivors, &each);
    assert!(
        matches!(&registered, equivalences::Registered::Not(why) if why.contains("lifted or replaced")),
        "{registered:?}"
    );
    assert_eq!(the_registry(&project), registry);
}

/// The registry first, the debt next: a debt that cannot be written after
/// the registry took the ruling is said as such, the survivors still listed;
/// given again, the same command settles them and records nothing twice —
/// for `--equivalent`, `--ratify`, and `--ratify --all`, whose list is
/// recorded whole before the debt fails, and then settled whole.
#[test]
fn a_ruling_whose_debt_could_not_be_written_is_given_again_once() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _slot) = context(dir.path());
    let commit = debt_code(&project.root);
    let keep = proposed(
        owed(OWED_KEEP, 2, "replace > with == in keep", &commit),
        "keep is only given distinct values",
        "m1",
    );
    let twin = proposed(
        owed(OWED_TWIN_A, 2, "replace > with == in keep", &commit),
        "both sides are given 0",
        "m2",
    );
    let staged = nunki::offmission::debt_path(&project.hq_root).with_extension("json.new");
    let blocked = |on: bool| {
        if on {
            std::fs::create_dir_all(&staged).unwrap();
        } else {
            std::fs::remove_dir(&staged).unwrap();
        }
    };
    let left = || -> Vec<String> {
        nunki::offmission::read_debt(&project.hq_root)
            .unwrap()
            .owed
            .iter()
            .map(|o| o.survivor.id.clone())
            .collect()
    };
    let ratifications = || -> Vec<usize> {
        equivalences::read(&project.hq_root)
            .unwrap()
            .entries
            .iter()
            .map(|e| e.ratified.len())
            .collect()
    };
    let reset = |entries: Vec<equivalences::Entry>| {
        file_debt(&project, vec![keep.clone(), twin.clone()], &commit);
        equivalences::write(&project.hq_root, &equivalences::Registry { entries }).unwrap();
    };

    // `--ratify`.
    reset(vec![entry_of(&keep, "a > b")]);
    let debt = the_debt(&project);
    blocked(true);
    let err = nunki::offmission::ratify(&project, OWED_KEEP).unwrap_err();
    assert!(
        matches!(
            err,
            nunki::offmission::OffMissionError::DebtNotWritten { .. }
        ),
        "{err}"
    );
    assert_eq!(the_debt(&project), debt);
    assert_eq!(ratifications(), [1]);
    blocked(false);
    nunki::offmission::ratify(&project, OWED_KEEP).unwrap();
    assert_eq!(ratifications(), [1], "recorded twice");
    assert_eq!(left(), [OWED_TWIN_A]);

    // `--ratify --all`.
    reset(vec![
        entry_of(&keep, "a > b"),
        entry_of(&twin, "    a > b && c > d"),
    ]);
    let listed = nunki::offmission::pending(&project).unwrap();
    assert_eq!(listed.len(), 2);
    blocked(true);
    let err = nunki::offmission::ratify_all(&project, &listed).unwrap_err();
    assert!(
        err.to_string().contains(OWED_KEEP) && err.to_string().contains(OWED_TWIN_A),
        "{err}"
    );
    assert_eq!(ratifications(), [1, 1]);
    assert_eq!(left(), [OWED_KEEP, OWED_TWIN_A]);
    blocked(false);
    nunki::offmission::ratify_all(&project, &listed).unwrap();
    assert_eq!(ratifications(), [1, 1], "recorded twice");
    assert!(left().is_empty());

    // `--equivalent`.
    reset(vec![]);
    blocked(true);
    let err = nunki::offmission::rule_equivalent(&project, OWED_TWIN_A, "the same").unwrap_err();
    assert!(
        matches!(
            err,
            nunki::offmission::OffMissionError::DebtNotWritten { .. }
        ),
        "{err}"
    );
    assert_eq!(left(), [OWED_KEEP, OWED_TWIN_A]);
    blocked(false);
    nunki::offmission::rule_equivalent(&project, OWED_TWIN_A, "the same").unwrap();
    let entries = equivalences::read(&project.hq_root).unwrap().entries;
    assert_eq!(entries.len(), 1, "entered twice: {entries:?}");
    assert_eq!(left(), [OWED_KEEP]);
}

/// `status` reads a campaign back once. Under the debt's lock the record is
/// read again: one another `status` already read back — the record gone, or
/// a later campaign's filed in its place — is left alone, the debt as it
/// was and the later record still filed.
#[test]
fn a_campaign_read_back_by_another_status_is_not_read_back_twice() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = with_profile(dir.path());
    let log = dir.path().join("off.log");
    std::fs::write(
        &log,
        "{\"id\":\"a\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"x\"}\n\
         {\"campaign\":\"done\",\"tried\":3,\"found\":3,\"missed\":1}\n",
    )
    .unwrap();
    off_mission_filed(&project, &slot.name, &log, "aaaaaaaaaaaaaaaa", None);
    let first = mutants::read_running(&project.hq_root, &slot.name)
        .unwrap()
        .unwrap();
    nunki::offmission::read_ended(&project, &slot, &first)
        .unwrap()
        .expect("read back");
    let debt = the_debt(&project);

    assert_eq!(
        nunki::offmission::read_ended(&project, &slot, &first).unwrap(),
        None
    );
    assert_eq!(the_debt(&project), debt);

    off_mission_filed(
        &project,
        &slot.name,
        &log,
        "bbbbbbbbbbbbbbbb",
        Some(("aaaaaaaaaaaaaaaa", Some(&["src/lib.rs"]))),
    );
    assert_eq!(
        nunki::offmission::read_ended(&project, &slot, &first).unwrap(),
        None
    );
    assert_eq!(the_debt(&project), debt);
    assert!(
        mutants::read_running(&project.hq_root, &slot.name)
            .unwrap()
            .is_some(),
        "the later campaign was forgotten"
    );
}

// ---------------------------------------------------------------------------
// The debt measured by name: a hardening mission, `nunki mutants run --owed`
// (SPEC 4.4, the debt).
// ---------------------------------------------------------------------------

fn survivor_at(id: &str, file: &str, line: u32) -> Survivor {
    Survivor {
        id: id.into(),
        file: file.into(),
        line,
        end_line: Some(line),
        description: id.rsplit(": ").next().unwrap_or(id).into(),
        outcome: None,
        refused: None,
        found_on: None,
    }
}

/// A project's one stack is handed its names in the campaign's environment,
/// as the JSON list its script reads; with none named, the variable is not
/// set at all, and the command is the one it always was.
#[test]
fn a_campaign_hands_one_stack_its_names_in_its_environment() {
    let dir = tempfile::tempdir().unwrap();
    let (project, _slot) = context(dir.path());
    let judged = nunki::run::judged(&project, "rust");
    let named = vec![
        survivor_at("src/lib.rs:1:5: replace > with == in keep", "src/lib.rs", 1),
        survivor_at("src/lib.rs:1:9: replace > with == in keep", "src/lib.rs", 1),
    ];
    let names = mutants::names_by_stack(&judged, &named).unwrap();
    let paths = vec!["src/lib.rs".to_string()];
    let cmd = mutants::command_naming(&judged, "fp", &paths, "fork", 1, &names);
    let handed: Vec<String> =
        serde_json::from_str(cmd.env.get(mutants::NAMES_ENV).expect("names handed")).unwrap();
    assert_eq!(
        handed,
        named.iter().map(|s| s.id.clone()).collect::<Vec<_>>()
    );
    let plain = mutants::command(&judged, "fp", &paths, "fork", 1);
    assert!(!plain.env.contains_key(mutants::NAMES_ENV), "{plain:?}");
    assert_eq!(
        mutants::command_naming(&judged, "fp", &paths, "fork", 1, &Default::default()),
        plain
    );
}

/// Among several stacks, each is handed the names of the survivors in its
/// directory, without the stack's name `nunki` put before their ids, and a
/// stack that names one is called even when it owns no path handed: its
/// script then says it measured nothing, rather than being left out. A
/// survivor whose id names no stack, or another one, is named by none.
#[cfg(unix)]
#[test]
fn among_several_stacks_each_is_handed_the_names_in_its_own_directory() {
    let echo = "#!/bin/sh\nprintf '%s\\n' \"${NUNKI_MUTATION_NAMES:-none}\" >&2\n\
                printf '{\"campaign\":\"done\"}\\n'\n";
    let two = TwoStacks::new(echo, echo);
    let frontend = survivor_at("next:app/page.ts:3: replace x", "frontend/app/page.ts", 3);
    let root = survivor_at("rust:src/lib.rs:1:5: replace y", "src/lib.rs", 1);
    let names = mutants::names_by_stack(&two.judged, &[frontend.clone(), root.clone()]).unwrap();
    assert_eq!(names["next"], vec!["app/page.ts:3: replace x".to_string()]);
    assert_eq!(names["rust"], vec!["src/lib.rs:1:5: replace y".to_string()]);

    let only_next: std::collections::BTreeMap<String, Vec<String>> =
        [("next".to_string(), names["next"].clone())].into();
    let script = mutants::several_campaigns_naming(
        &two.judged,
        "abc1234",
        &["src/lib.rs".to_string()],
        &only_next,
    );
    let out = bare(Command::new("sh"))
        .args(["-c", &script])
        .current_dir(&two.tree)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said: Vec<&str> = stderr.lines().collect();
    assert_eq!(
        said,
        vec!["none", "[\"app/page.ts:3: replace x\"]"],
        "the rust stack without names, the next stack with its own: {stderr}"
    );
    assert!(script.contains("NUNKI_MUTATION_NAMES="), "{script}");
    assert_eq!(
        mutants::several_campaigns_naming(
            &two.judged,
            "abc1234",
            &["src/lib.rs".to_string()],
            &Default::default()
        ),
        mutants::several_campaigns(&two.judged, "abc1234", &["src/lib.rs".to_string()])
    );

    let unprefixed = survivor_at("app/page.ts:3: replace x", "frontend/app/page.ts", 3);
    let err = mutants::named_by(&two.judged, &unprefixed).unwrap_err();
    assert!(err.contains("does not name that stack"), "{err}");
    let elsewhere = survivor_at("rust:app/page.ts:3: replace x", "frontend/app/page.ts", 3);
    assert!(mutants::named_by(&two.judged, &elsewhere).is_err());
}

/// What a mission's campaign runs on is asked through one function, by gate
/// 7, its launcher and `nunki push`. With nothing named, its fingerprint is
/// the one a campaign on file was recorded under. A hardening mission's is
/// handed its survivors' files, and its fingerprint holds their content and
/// the names: a rebase that changes one of those files, or a survivor named
/// otherwise, is other content.
#[test]
fn a_hardening_campaign_runs_on_its_survivors_files_and_is_fingerprinted_by_its_names() {
    let dir = tempfile::tempdir().unwrap();
    let tree = repo(dir.path());
    write(&tree, "src/other.rs", "pub fn other() -> u8 { 1 }\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "other"]);
    write(&tree, "tests/kills.rs", "#[test]\nfn kills() {}\n");
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "a test"]);

    let plain = nunki::gate::campaign_on(&tree, "dev", &[]).unwrap();
    assert_eq!(plain.paths, plain.touched);
    assert!(plain.named.is_empty());
    assert_eq!(
        plain.fingerprint,
        mutants::fingerprint(&tree, &plain.touched).unwrap()
    );

    let hardened = |id: &str| nunki::mission::Hardened {
        id: id.into(),
        file: "src/lib.rs".into(),
        line: 1,
        end_line: Some(1),
        description: "replace one -> u8 with 0".into(),
        found_at: "f".repeat(40),
    };
    let one = [hardened("src/lib.rs:1:20: replace one -> u8 with 0")];
    let on = nunki::gate::campaign_on(&tree, "dev", &one).unwrap();
    assert_eq!(on.touched, plain.touched);
    assert!(
        on.paths.contains(&"src/lib.rs".to_string()),
        "{:?}",
        on.paths
    );
    assert_eq!(on.named, vec![one[0].survivor()]);
    assert_ne!(on.fingerprint, plain.fingerprint);
    assert_eq!(
        nunki::gate::campaign_on(&tree, "dev", &one)
            .unwrap()
            .fingerprint,
        on.fingerprint,
        "the same names on the same content"
    );
    let other = [hardened("src/lib.rs:1:20: replace one -> u8 with 1")];
    assert_ne!(
        nunki::gate::campaign_on(&tree, "dev", &other)
            .unwrap()
            .fingerprint,
        on.fingerprint
    );
    // The survivor's file changes: other content, though the branch's own
    // files did not.
    write(&tree, "src/lib.rs", "pub fn one() -> u8 { 3 }\n");
    git(&tree, &["commit", "-q", "-am", "the base moved"]);
    assert_ne!(
        nunki::gate::campaign_on(&tree, "dev", &one)
            .unwrap()
            .fingerprint,
        on.fingerprint
    );
}

/// The number of mutants a budget measures is the Rust script's
/// arithmetic: the budget over the pace, less the baseline, at least one.
#[test]
fn a_budget_fits_its_minutes_over_the_pace_less_the_baseline() {
    assert_eq!(mutants::fits(45, 60), 44);
    assert_eq!(mutants::fits(45, 47), 56);
    assert_eq!(mutants::fits(10, 600), 1);
    assert_eq!(mutants::fits(0, 60), 1);
    assert_eq!(mutants::fits(45, 0), 2699);
}

/// A campaign on the debt's survivors by name settles exactly those: each
/// one a test now kills leaves, each one still surviving comes back found
/// at the commit it ran on, and every other survivor — and what the debt
/// last measured — stays as it was.
#[test]
fn a_campaign_by_name_settles_the_survivors_it_named_and_nothing_else() {
    let owed = |id: &str, file: &str| nunki::offmission::Owed {
        survivor: survivor_at(id, file, 3),
        found_at: "old".into(),
    };
    let last = nunki::offmission::Measured {
        base: "dev".into(),
        commit: "old".into(),
        date: "2026-10-16T00:00:00Z".into(),
        whole: true,
        tried: Some(9),
    };
    let debt = nunki::offmission::Debt {
        owed: vec![
            owed("killed", "src/a.rs"),
            owed("survives", "src/a.rs"),
            owed("unnamed", "src/b.rs"),
        ],
        last: Some(last.clone()),
    };
    let settled = nunki::offmission::settled_owed(
        debt,
        vec![survivor_at("survives", "src/a.rs", 3)],
        "new",
        &["killed".to_string(), "survives".to_string()],
    );
    let owed: Vec<(&str, &str)> = settled
        .owed
        .iter()
        .map(|o| (o.survivor.id.as_str(), o.found_at.as_str()))
        .collect();
    assert_eq!(owed, vec![("unnamed", "old"), ("survives", "new")]);
    assert_eq!(settled.last, Some(last));
}

/// The debt of a project at `tree`, its stack's script in its home saying
/// it measures by name or not.
fn hardening_project(dir: &Path, by_name: bool) -> (nunki::project::Project, PathBuf) {
    let (project, slot) = context(dir);
    let script = project.fragment("rust").join(mutants::SCRIPT);
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(
        &script,
        if by_name {
            format!("#!/bin/sh\n{}\n", mutants::BY_NAME_MARK)
        } else {
            "#!/bin/sh\n".to_string()
        },
    )
    .unwrap();
    (project, slot.tree)
}

fn write_debt(project: &nunki::project::Project, owed: Vec<nunki::offmission::Owed>) {
    let path = nunki::offmission::debt_path(&project.hq_root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let debt = nunki::offmission::Debt { owed, last: None };
    std::fs::write(&path, serde_json::to_string(&debt).unwrap()).unwrap();
}

/// A hardening mission takes from the debt, oldest first, what can be
/// measured by name on the base: a survivor whose file changed since the
/// campaign that found it is left for `nunki mutants run`, which measures
/// its file again; one the registry proposes as equivalent is left for
/// `--ratify` — every proposal, when the registry cannot be read to say one
/// lapsed; and no more than its campaign's budget measures, so that its
/// gate 7 runs every one of them.
#[test]
fn a_hardening_mission_takes_what_its_budget_measures_by_name_on_the_base() {
    let dir = tempfile::tempdir().unwrap();
    let (project, tree) = hardening_project(dir.path(), true);
    let found = git(&tree, &["rev-parse", "dev"]);
    write(&tree, "src/other.rs", "pub fn other() -> u8 { 1 }\n");
    git(&tree, &["checkout", "-q", "dev"]);
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "other, on the base"]);
    let owed = |id: &str, file: &str| nunki::offmission::Owed {
        survivor: survivor_at(id, file, 1),
        found_at: found.clone(),
    };
    let mut proposed = owed("src/lib.rs:1:22: replace 1 with 2", "src/lib.rs");
    proposed.survivor.outcome = Some(Triage::ProposedByNunki {
        why: "nobody can tell".into(),
        from: mutants::ProposedFrom::Registry {
            mission: "off-mission-aaaa".into(),
            commit: found.clone(),
            date: "2026-10-16T00:00:00Z".into(),
        },
    });
    // A registry that cannot be read cannot say a proposal lapsed: it is
    // taken to hold, and left.
    std::fs::create_dir_all(&project.hq_root).unwrap();
    std::fs::write(nunki::equivalences::path(&project.hq_root), "not json").unwrap();
    write_debt(
        &project,
        vec![
            owed("src/lib.rs:1:20: replace one -> u8 with 0", "src/lib.rs"),
            owed("src/other.rs:1:22: replace 1 with 0", "src/other.rs"),
            proposed,
            owed("src/lib.rs:1:20: replace one -> u8 with 1", "src/lib.rs"),
            owed("src/lib.rs:1:20: replace one -> u8 with 2", "src/lib.rs"),
        ],
    );
    // A budget of three minutes at the default pace measures two.
    let taken = nunki::offmission::hardening(&project, "dev", 3).unwrap();
    let ids: Vec<&str> = taken.taken.iter().map(|o| o.survivor.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "src/lib.rs:1:20: replace one -> u8 with 0",
            "src/lib.rs:1:20: replace one -> u8 with 1"
        ]
    );
    assert_eq!(taken.beyond, 1);
    let left: Vec<(&str, &str)> = taken
        .left
        .iter()
        .map(|(id, why)| (id.as_str(), why.as_str()))
        .collect();
    assert_eq!(left.len(), 2, "{left:?}");
    assert!(
        left[0].0 == "src/other.rs:1:22: replace 1 with 0"
            && left[0]
                .1
                .contains("its file changed since the campaign that found it"),
        "{left:?}"
    );
    assert!(
        left[1].0 == "src/lib.rs:1:22: replace 1 with 2" && left[1].1.contains("--ratify"),
        "{left:?}"
    );
    let header = nunki::offmission::hardened(&taken);
    assert_eq!(header[0].found_at, found);
    assert_eq!(header[0].survivor().outcome, None);
    let brief = nunki::offmission::hardening_brief(&taken);
    assert!(
        brief.contains("`src/lib.rs:1:20: replace one -> u8 with 0`")
            && brief.contains("2 of the 5 the debt owes — 3 left"),
        "{brief}"
    );
}

/// What a hardening mission cannot take is said, and nothing is framed: a
/// debt that owes nothing; a stack whose script does not measure by name; a
/// base the repository does not hold.
#[test]
fn a_hardening_mission_that_can_take_nothing_is_refused_saying_why() {
    let dir = tempfile::tempdir().unwrap();
    let (project, tree) = hardening_project(dir.path(), true);
    let err = nunki::offmission::hardening(&project, "dev", 45).unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::NothingOwed),
        "{err}"
    );

    let found = git(&tree, &["rev-parse", "dev"]);
    write_debt(
        &project,
        vec![nunki::offmission::Owed {
            survivor: survivor_at("src/lib.rs:1:20: replace one -> u8 with 0", "src/lib.rs", 1),
            found_at: found,
        }],
    );
    let err = nunki::offmission::hardening(&project, "nowhere", 45).unwrap_err();
    assert!(
        matches!(err, nunki::offmission::OffMissionError::NoBase { .. }),
        "{err}"
    );

    let unmarked = tempfile::tempdir().unwrap();
    let (project, tree) = hardening_project(unmarked.path(), false);
    let found = git(&tree, &["rev-parse", "dev"]);
    write_debt(
        &project,
        vec![nunki::offmission::Owed {
            survivor: survivor_at("src/lib.rs:1:20: replace one -> u8 with 0", "src/lib.rs", 1),
            found_at: found,
        }],
    );
    let err = nunki::offmission::hardening(&project, "dev", 45).unwrap_err();
    assert!(
        err.to_string().contains("does not measure mutants by name"),
        "{err}"
    );
}

/// A campaign on the debt's survivors by name, read back: the survivors it
/// named and did not find again leave the debt, the others stay, and what
/// the debt last measured does not move — read as a campaign on the whole
/// code, it would have emptied the debt.
#[test]
fn a_campaign_by_name_is_read_back_without_moving_what_the_debt_last_measured() {
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = with_profile(dir.path());
    let log = dir.path().join("off.log");
    let last = nunki::offmission::Measured {
        base: "dev".into(),
        commit: "aaaaaaaaaaaaaaaa".into(),
        date: "2026-10-16T00:00:00Z".into(),
        whole: true,
        tried: Some(10),
    };
    let owed = |id: &str| nunki::offmission::Owed {
        survivor: survivor_at(id, "src/lib.rs", 3),
        found_at: "aaaaaaaaaaaaaaaa".into(),
    };
    let path = nunki::offmission::debt_path(&project.hq_root);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        serde_json::to_string(&nunki::offmission::Debt {
            owed: vec![owed("killed"), owed("survives"), owed("unnamed")],
            last: Some(last.clone()),
        })
        .unwrap(),
    )
    .unwrap();
    std::fs::write(
        &log,
        "{\"id\":\"survives\",\"file\":\"src/lib.rs\",\"line\":3,\"description\":\"x\"}\n\
         {\"campaign\":\"done\",\"tried\":2,\"found\":2,\"missed\":1}\n",
    )
    .unwrap();
    off_mission_filed(&project, &slot.name, &log, "bbbbbbbbbbbbbbbb", None);
    let mut running = mutants::read_running(&project.hq_root, &slot.name)
        .unwrap()
        .unwrap();
    running.off_mission.as_mut().unwrap().owed =
        Some(vec!["killed".to_string(), "survives".to_string()]);
    mutants::write_running(&project.hq_root, &slot.name, &running).unwrap();

    let progress = mutants::read_back_off_mission(&project, &slot, ended_engine())
        .unwrap()
        .expect("filed");
    assert!(
        matches!(progress, mutants::Progress::Finished { survivors: 1, .. }),
        "{progress:?}"
    );
    let debt = nunki::offmission::read_debt(&project.hq_root).unwrap();
    let owed: Vec<(&str, &str)> = debt
        .owed
        .iter()
        .map(|o| (o.survivor.id.as_str(), o.found_at.as_str()))
        .collect();
    assert_eq!(
        owed,
        vec![
            ("unnamed", "aaaaaaaaaaaaaaaa"),
            ("survives", "bbbbbbbbbbbbbbbb")
        ]
    );
    assert_eq!(debt.last, Some(last));
}

/// The real binary frames a hardening mission from the debt: its header
/// holds the survivors frozen, at `standard`, with the one lot nunki writes
/// and a brief that names each survivor. With nothing owed it frames
/// nothing; it refuses another rigor, and a lot of the human's beside it.
#[test]
fn the_binary_frames_a_hardening_mission_from_the_debt() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let user_home = dir.path().join("home");
    let home = common::project_home(&root, &user_home, "harness: claude-code\n");
    let hq_root = home.join(nunki::project::HQ_DIR);
    write(&root, "src/lib.rs", "pub fn one() -> u8 { 1 }\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    git(&root, &["branch", "dev"]);
    let found = git(&root, &["rev-parse", "dev"]);
    let script = home.join("stacks/rust").join(mutants::SCRIPT);
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(&script, format!("#!/bin/sh\n{}\n", mutants::BY_NAME_MARK)).unwrap();
    let nunki = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_nunki"))
            .arg("-C")
            .arg(&root)
            .args(["mission", "new"])
            .args(args)
            .env("HOME", &user_home)
            .output()
            .unwrap();
        (
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    };
    let frame = ["--branch", "hardening/one", "--harden", "--for", "Arbiter"];

    let (ok, said) = nunki(&[&["h0"][..], &frame].concat());
    assert!(!ok && said.contains("owes nothing"), "{said}");
    assert!(!hq_root.join("missions/h0").exists());

    let path = nunki::offmission::debt_path(&hq_root);
    let id = "src/lib.rs:1:20: replace one -> u8 with 0";
    std::fs::write(
        &path,
        serde_json::to_string(&nunki::offmission::Debt {
            owed: vec![nunki::offmission::Owed {
                survivor: survivor_at(id, "src/lib.rs", 1),
                found_at: found.clone(),
            }],
            last: None,
        })
        .unwrap(),
    )
    .unwrap();
    for (args, said_what) in [
        (&["--rigor", "critical"][..], "runs at standard"),
        (&["--lot", "L1:mine"][..], "cannot be used with"),
    ] {
        let (ok, said) = nunki(&[&["h1"][..], &frame, args].concat());
        assert!(!ok && said.contains(said_what), "{args:?}: {said}");
    }
    let (ok, said) = nunki(&["h2", "--branch", "b", "--for", "Arbiter"]);
    assert!(!ok && said.contains("--lot"), "{said}");

    let (ok, said) = nunki(&[&["h3"][..], &frame].concat());
    assert!(ok, "{said}");
    assert!(
        said.contains("a hardening mission: 1 survivor(s) of the debt frozen into its header"),
        "{said}"
    );
    let header = nunki::mission::dir::read_header(&hq_root, "h3").unwrap();
    assert_eq!(header.rigor, nunki::mission::Rigor::Standard);
    assert_eq!(header.lots.len(), 1);
    assert_eq!(header.lots[0].id, "harden");
    assert_eq!(header.hardening.len(), 1);
    assert_eq!(
        (
            header.hardening[0].id.as_str(),
            header.hardening[0].found_at.as_str()
        ),
        (id, found.as_str())
    );
    let brief = std::fs::read_to_string(hq_root.join("missions/h3/MISSION.md")).unwrap();
    assert!(brief.contains(&format!("`{id}`")), "{brief}");
    assert!(brief.contains("This is a hardening mission"), "{brief}");
}

/// No campaign is handed more names than fit in
/// [`mutants::NAMES_MAX_BYTES`]: past it, the oldest go first and the rest
/// is counted beyond, for the next campaign — never cut, which would hand
/// the script a list it cannot read.
#[test]
fn no_campaign_is_handed_more_names_than_fit() {
    let dir = tempfile::tempdir().unwrap();
    let (project, tree) = hardening_project(dir.path(), true);
    let found = git(&tree, &["rev-parse", "dev"]);
    let long = "x".repeat(1000);
    let owed: Vec<nunki::offmission::Owed> = (0..80)
        .map(|i| nunki::offmission::Owed {
            survivor: survivor_at(&format!("src/lib.rs:1:{i}: {long}"), "src/lib.rs", 1),
            found_at: found.clone(),
        })
        .collect();
    let judged = nunki::run::judged(&project, "rust");
    let measured = nunki::offmission::measurable(&project, &judged, &owed, &found, None);
    assert!(measured.beyond > 0, "{}", measured.taken.len());
    assert_eq!(measured.taken.len() + measured.beyond, 80);
    assert!(measured.left.is_empty(), "{:?}", measured.left);
    let names: Vec<String> = measured
        .taken
        .iter()
        .map(|o| o.survivor.id.clone())
        .collect();
    assert!(serde_json::to_string(&names).unwrap().len() <= mutants::NAMES_MAX_BYTES);
    assert_eq!(names[0], owed[0].survivor.id, "the oldest first");
}

// ---------------------------------------------------------------------------
// The recheck at the final HEAD (SPEC 4.4: one campaign, then a recheck).
// ---------------------------------------------------------------------------

/// Record `log` as a recheck since `since`, at `head`, over the campaign on
/// file, as a launch hands it: the files changed since and `by_file`
/// besides, and `named` by their ids; what is on file afterwards.
#[allow(clippy::too_many_arguments)]
fn recorded_recheck(
    dir: &Path,
    tree: &Path,
    since: &str,
    head: &str,
    previous: &Campaign,
    log: &str,
    named: &[&str],
    by_file: &[&str],
) -> Campaign {
    let mission = dir.join("mission");
    std::fs::create_dir_all(&mission).unwrap();
    mutants::write(&mission, previous).unwrap();
    let mut handed: Vec<String> = mutants::changed_between(tree, since, head)
        .unwrap()
        .into_iter()
        .collect();
    handed.extend(by_file.iter().map(|f| f.to_string()));
    let chain = Chain {
        scope: Scope::Partial {
            since: since.into(),
        },
        tooling: Some("tools-1".into()),
        fork: Some(FORK.into()),
        handed: Some(handed),
        named: (!named.is_empty()).then(|| named.iter().map(|n| n.to_string()).collect()),
        ..Chain::default()
    };
    mutants::record_finished_with_registry(
        &mission,
        &dir.join("hq"),
        tree,
        "fp-recheck",
        head,
        log,
        &chain,
    )
    .unwrap();
    mutants::read(&mission).unwrap().unwrap()
}

/// The recheck's own log: the survivors it reported, each file's count, and
/// the terminal line, its total the sum of the counts it printed.
fn rechecked(survivors: &[Survivor], files: &[(&str, u32)]) -> String {
    counted_log(survivors, files)
}

/// A file unchanged since the campaign keeps the campaign's counts, and of
/// its survivors those the recheck found again by name; the one it killed
/// leaves the list. The recheck's own count for that file — the named
/// mutants alone — is never taken as the file's. A survivor found again is
/// the recheck's own, measured on its content: no `found_on`.
#[test]
fn a_recheck_keeps_the_survivors_it_found_again_by_name_and_drops_the_ones_it_killed() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let lives = survivor_at("src/b.rs:2:5: replace * with + in b", "src/b.rs", 2);
    let killed = survivor_at("src/b.rs:2:5: replace * with / in b", "src/b.rs", 2);
    let changed = survivor_at("src/a.rs:2:7: replace > with >= in a", "src/a.rs", 2);
    let previous = on_file_with(
        &first,
        vec![lives.clone(), killed.clone(), changed],
        &[("src/a.rs", 3), ("src/b.rs", 4)],
    );
    let new_in_a = survivor_at("src/a.rs:2:7: replace > with == in a", "src/a.rs", 2);
    let log = rechecked(
        &[new_in_a.clone(), lives.clone()],
        &[("src/a.rs", 5), ("src/b.rs", 2)],
    );
    let on_file = recorded_recheck(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &log,
        &[&lives.id, &killed.id],
        &[],
    );
    let ids: std::collections::BTreeSet<&str> =
        on_file.survivors.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [new_in_a.id.as_str(), lives.id.as_str()]
            .into_iter()
            .collect(),
        "{on_file:?}"
    );
    assert!(
        on_file.survivors.iter().all(|s| s.found_on.is_none()),
        "found again is found here: {:?}",
        on_file.survivors
    );
    let files = on_file.files.expect("the reconstruction is trusted");
    assert_eq!(files["src/a.rs"].tried, 5);
    assert_eq!(files["src/a.rs"].on, second);
    assert_eq!(files["src/b.rs"].tried, 4, "the campaign's count stands");
    assert_eq!(files["src/b.rs"].on, first);
    assert_eq!(on_file.tried, Some(9));
    assert_eq!(on_file.chain.ran, Some(7), "what the recheck itself tried");
    assert_eq!(
        on_file.chain.named,
        Some(vec![lives.id.clone(), killed.id.clone()])
    );
}

/// A file handed besides the files changed — a survivor's file, for a stack
/// whose script does not look for a name outside the files handed — is the
/// recheck's whole: its counts and its survivors come from it alone.
#[test]
fn a_recheck_measures_again_whole_the_files_it_was_handed_besides() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let old = survivor_at("src/b.rs:2:5: replace * with + in b", "src/b.rs", 2);
    let previous = on_file_with(
        &first,
        vec![old.clone()],
        &[("src/a.rs", 3), ("src/b.rs", 4)],
    );
    let new_in_b = survivor_at("src/b.rs:2:5: replace * with / in b", "src/b.rs", 2);
    let log = rechecked(
        std::slice::from_ref(&new_in_b),
        &[("src/a.rs", 3), ("src/b.rs", 6)],
    );
    let on_file = recorded_recheck(
        dir.path(),
        &tree,
        &first,
        &second,
        &previous,
        &log,
        &[],
        &["src/b.rs"],
    );
    assert_eq!(
        on_file.survivors.iter().map(|s| &s.id).collect::<Vec<_>>(),
        vec![&new_in_b.id],
        "{on_file:?}"
    );
    let files = on_file.files.expect("the reconstruction is trusted");
    assert_eq!(files["src/b.rs"].tried, 6);
    assert_eq!(files["src/b.rs"].on, second);
    assert_eq!(on_file.tried, Some(9));
}

/// A recheck the reconstruction cannot trust is recorded without a count:
/// one that reports, in a file unchanged since, a survivor it was not handed
/// by name, or that counts a file it neither measured again nor measured by
/// name.
#[test]
fn a_recheck_that_answers_for_what_it_was_not_handed_is_recorded_without_a_count() {
    let dir = tempfile::tempdir().unwrap();
    let (tree, first, second) = two_commits(
        dir.path(),
        &[("src/a.rs", A), ("src/b.rs", B), ("src/c.rs", B)],
        &[(
            "src/a.rs",
            Some("pub fn a(n: u8) -> bool {\n    n > 5\n}\n"),
        )],
    );
    let named = survivor_at("src/b.rs:2:5: replace * with + in b", "src/b.rs", 2);
    let previous = on_file_with(
        &first,
        vec![named.clone()],
        &[("src/a.rs", 3), ("src/b.rs", 4), ("src/c.rs", 2)],
    );
    let stray = survivor_at("src/b.rs:2:5: replace * with / in b", "src/b.rs", 2);
    for log in [
        rechecked(
            &[named.clone(), stray.clone()],
            &[("src/a.rs", 3), ("src/b.rs", 2)],
        ),
        rechecked(
            std::slice::from_ref(&named),
            &[("src/a.rs", 3), ("src/b.rs", 1), ("src/c.rs", 1)],
        ),
    ] {
        let on_file = recorded_recheck(
            dir.path(),
            &tree,
            &first,
            &second,
            &previous,
            &log,
            &[&named.id],
            &[],
        );
        assert_eq!(on_file.files, None, "{log}");
        assert_eq!(on_file.tried, None, "{log}");
    }
}

/// How a recheck measures the survivors of the files unchanged since: by
/// name for a stack whose script looks for a name in every file, by their
/// files for any other, and all by file when their names would not fit in
/// what a campaign is handed.
#[cfg(unix)]
#[test]
fn a_recheck_names_the_survivors_of_a_stack_that_looks_everywhere_and_hands_the_others_files() {
    let two = TwoStacks::new("#!/bin/sh\n", "#!/bin/sh\n");
    let rust = survivor_at("rust:src/lib.rs:1:5: replace y", "src/lib.rs", 1);
    let next = survivor_at("next:app/page.ts:3: replace x", "frontend/app/page.ts", 3);
    let anywhere: std::collections::BTreeSet<String> = ["rust".to_string()].into();
    let plan = mutants::recheck_plan(&two.judged, &[rust.clone(), next.clone()], &anywhere);
    assert_eq!(
        plan.names,
        [(
            "rust".to_string(),
            vec!["src/lib.rs:1:5: replace y".to_string()]
        )]
        .into()
    );
    assert_eq!(plan.ids, vec![rust.id.clone()]);
    assert_eq!(plan.by_file, vec!["frontend/app/page.ts".to_string()]);

    let none = mutants::recheck_plan(&two.judged, &[rust.clone(), next], &Default::default());
    assert!(none.names.is_empty() && none.ids.is_empty(), "{none:?}");
    assert_eq!(none.by_file.len(), 2);

    let long = "x".repeat(1024);
    let many: Vec<Survivor> = (0..80)
        .map(|n| survivor_at(&format!("rust:src/lib.rs:{n}:5: {long}"), "src/lib.rs", n))
        .collect();
    let over = mutants::recheck_plan(&two.judged, &many, &anywhere);
    assert!(over.names.is_empty() && over.ids.is_empty(), "{over:?}");
    assert_eq!(over.by_file, vec!["src/lib.rs".to_string()]);
}

/// The new line is half of a promise: a script says it looks for a name in
/// every file only when it says it reads names at all.
#[test]
fn a_script_looks_for_names_everywhere_only_when_it_reads_them() {
    let both = format!(
        "#!/bin/sh\n{}\n{}\n",
        mutants::BY_NAME_MARK,
        mutants::BY_NAME_ANYWHERE_MARK
    );
    assert!(mutants::measures_by_name_anywhere(&both));
    let alone = format!("#!/bin/sh\n{}\n", mutants::BY_NAME_ANYWHERE_MARK);
    assert!(!mutants::measures_by_name_anywhere(&alone));
    let older = format!("#!/bin/sh\n{}\n", mutants::BY_NAME_MARK);
    assert!(!mutants::measures_by_name_anywhere(&older));
}

/// Read in the clean copy, as the recheck will run it: only the stacks whose
/// script carries both lines are handed names, and one that cannot be read
/// is not.
#[test]
fn a_recheck_reads_in_the_clean_copy_which_stacks_look_everywhere() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = rust_and_next(dir.path());
    let both = format!(
        "#!/bin/sh\n{}\n{}\n",
        mutants::BY_NAME_MARK,
        mutants::BY_NAME_ANYWHERE_MARK
    );
    let judged = nunki::run::judged(&project, "rust");
    let stacks: std::collections::BTreeSet<String> =
        ["rust".to_string(), "next".to_string()].into();
    for (rust_says, next_says, want) in [
        (
            container_says(&both),
            container_says(&both),
            vec!["next", "rust"],
        ),
        (
            container_says(&both),
            container_says("#!/bin/sh\n"),
            vec!["rust"],
        ),
        (
            failed(1, "No such file"),
            container_says(&both),
            vec!["next"],
        ),
    ] {
        let fake = std::sync::Arc::new(
            FakeEngine::default()
                .with_container(nunki::compose::PROOF_SERVICE, "cafe1234")
                .with_exec_when("/work/stack/mutation.sh", rust_says)
                .with_exec_when("/work/stack-next/mutation.sh", next_says),
        );
        let anywhere = mutants::named_anywhere(&project, &slot, fake, &judged, &stacks).unwrap();
        assert_eq!(
            anywhere.iter().map(String::as_str).collect::<Vec<_>>(),
            want
        );
    }
}

/// Rule A as one function: on a measure of the content being judged, the
/// coder's `killed` on a survivor that measure found is refuted; not on
/// other content, not on a survivor kept from an earlier campaign, not a
/// `bug`, and not a `killed` whose test is no test name.
#[test]
fn a_measure_of_this_content_refutes_a_killed_on_what_it_found_and_nothing_else() {
    let found = survivor_at("found", "src/lib.rs", 1);
    let kept = Survivor {
        found_on: Some("e".repeat(40)),
        ..survivor_at("kept", "src/lib.rs", 2)
    };
    let frozen = survivor_at("frozen", "src/lib.rs", 3);
    let nameless = survivor_at("nameless", "src/lib.rs", 4);
    let campaign = on_file_at("h", vec![found, kept, frozen, nameless], None);
    let coders: std::collections::BTreeMap<String, Triage> = [
        (
            "found",
            Triage::Killed {
                test: "it_holds".into(),
            },
        ),
        (
            "kept",
            Triage::Killed {
                test: "it_holds".into(),
            },
        ),
        (
            "frozen",
            Triage::Bug {
                test: "it_holds".into(),
            },
        ),
        ("nameless", Triage::Killed { test: "a b".into() }),
    ]
    .into_iter()
    .map(|(id, t)| (id.to_string(), t))
    .collect();
    let refuted = mutants::refuted(&campaign, &coders, true);
    assert_eq!(
        refuted,
        [("found".to_string(), "it_holds".to_string())].into()
    );
    assert!(mutants::refuted(&campaign, &coders, false).is_empty());
    let standing = mutants::unrefuted(coders.clone(), &campaign, true);
    assert!(!standing.contains_key("found"));
    assert_eq!(standing.len(), 3);
    assert_eq!(mutants::unrefuted(coders.clone(), &campaign, false), coders);
}

/// The log of [`in_flight`]'s campaign, last written an hour after the
/// campaign's recorded start.
fn last_written_an_hour_in(mission: &Path) {
    let start = nunki::state::epoch_of("2026-09-18T22:52:37Z").unwrap();
    std::fs::File::options()
        .write(true)
        .open(mission.join("mutants.log"))
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(start + 3_600))
        .unwrap();
}

/// What `max_work_hours` counts of a campaign is kept beside it (SPEC 7):
/// every way a mission's campaign is read back ended times it, from its start
/// to its log's last write — not to the reading, which may come hours later.
#[test]
fn every_way_a_campaign_ends_times_it_from_its_start_to_its_logs_last_write() {
    let an_hour = mutants::Worked {
        seconds: 3_600,
        untimed: 0,
    };

    // Past its deadline, and stopped.
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        45,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
    );
    last_written_an_hour_in(&mission);
    let progress = mutants::read_back(&project, &slot, engine, &mission).unwrap();
    assert!(
        matches!(progress, Some(mutants::Progress::Overrun { .. })),
        "{progress:?}"
    );
    assert_eq!(mutants::worked(&mission).unwrap(), an_hour, "overrun");

    // Its script ended.
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight_left(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-ended",
        "nunki-left",
    );
    last_written_an_hour_in(&mission);
    let progress = mutants::read_back(&project, &slot, engine, &mission).unwrap();
    assert!(
        matches!(progress, Some(mutants::Progress::Lost(_))),
        "{progress:?}"
    );
    assert_eq!(mutants::worked(&mission).unwrap(), an_hour, "ended");

    // Its container went.
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let mission = dir.path().join("mission");
    let engine = in_flight(
        &project,
        &slot,
        &mission,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Gone,
        "nunki-run-running",
    );
    last_written_an_hour_in(&mission);
    let progress = mutants::read_back(&project, &slot, engine, &mission).unwrap();
    assert!(
        matches!(progress, Some(mutants::Progress::Lost(_))),
        "{progress:?}"
    );
    assert_eq!(mutants::worked(&mission).unwrap(), an_hour, "vanished");

    // Called off by the HQ.
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = context(dir.path());
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    let engine = in_flight(
        &project,
        &slot,
        &paths.dir,
        HALF_A_CAMPAIGN,
        u32::MAX,
        nunki::engine::Liveness::Running,
        "nunki-run-running",
    );
    last_written_an_hour_in(&paths.dir);
    let cancelled =
        mutants::cancel_and_say(&project, &slot, engine, &paths, "Alex Martin", "not needed")
            .unwrap();
    assert!(
        matches!(cancelled, mutants::Cancelled::Stopped { .. }),
        "{cancelled:?}"
    );
    assert_eq!(mutants::worked(&paths.dir).unwrap(), an_hour, "cancelled");
}

/// A campaign is one start: read back twice — a crash between its line and
/// its record's removal — it counts once. One started and never read back
/// ended, or a line a crash cut short, is untimed: said, never zero.
#[test]
fn a_missions_campaigns_count_once_each_and_the_untimed_apart() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        mutants::worked(dir.path()).unwrap(),
        mutants::Worked::default(),
        "no file, nothing worked"
    );
    std::fs::write(
        dir.path().join(mutants::TIME_FILE),
        "{\"fingerprint\":\"f1\",\"started_at\":\"2026-10-14T12:00:00Z\"}\n\
         {\"fingerprint\":\"f1\",\"started_at\":\"2026-10-14T12:00:00Z\",\"seconds\":600}\n\
         {\"fingerprint\":\"f1\",\"started_at\":\"2026-10-14T12:00:00Z\",\"seconds\":900}\n\
         {\"fingerprint\":\"f1\",\"started_at\":\"2026-10-14T14:00:00Z\",\"seconds\":60}\n\
         {\"fingerprint\":\"f2\",\"started_at\":\"2026-10-14T15:00:00Z\"}\n\
         {\"fingerprint\":\"f3\",\"started_",
    )
    .unwrap();
    assert_eq!(
        mutants::worked(dir.path()).unwrap(),
        mutants::Worked {
            seconds: 660,
            untimed: 2,
        }
    );
}

/// A campaign stopped midway records what it is, whatever the record of it
/// in flight said: no earlier campaigns behind it and no count of its own.
/// It tried part of what it was handed, and its survivors are only the ones
/// the tool had reported — so it continues no chain, and a count would be a
/// share of the wrong whole. The record in flight is read back from disk,
/// and nothing there is trusted to say otherwise.
#[test]
fn a_stopped_campaign_records_no_chain_behind_it_and_no_count_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let running = mutants::Running {
        off_mission: None,
        chain: mutants::Chain {
            earlier: vec![mutants::Link {
                head: "1111111".into(),
                date: "2026-10-14T12:00:00Z".into(),
                scope: Default::default(),
                tried: Some(40),
            }],
            ran: Some(7),
            fork: Some("abcdef0".into()),
            ..Default::default()
        },
        fingerprint: "f1".into(),
        head: "2222222".into(),
        started_at: "2026-10-15T12:00:00Z".into(),
        container: "c".into(),
        pid: Some(1),
        log: dir.path().join("log"),
        deadline_minutes: 5,
    };
    mutants::record_stopped(
        dir.path(),
        &running,
        "",
        mutants::Stopped::Deadline { minutes: 5 },
    )
    .unwrap();

    let recorded = mutants::read(dir.path()).unwrap().expect("recorded");
    assert!(recorded.chain.earlier.is_empty(), "{:?}", recorded.chain);
    assert_eq!(recorded.chain.ran, None, "{:?}", recorded.chain);
    // The rest of the chain is the record's own.
    assert_eq!(recorded.chain.fork.as_deref(), Some("abcdef0"));
    assert_eq!(
        recorded.stopped,
        Some(mutants::Stopped::Deadline { minutes: 5 })
    );
}
