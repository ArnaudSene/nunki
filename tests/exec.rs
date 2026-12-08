//! `nunki exec` (SPEC 4.2): a command in the slot's container, on a clean copy
//! of `HEAD`.
//!
//! The live test is the only one that means anything here: what is being
//! claimed is that a proof replayed by `nunki` cannot see what an agent left
//! uncommitted, and only a real container with a real git can show that.

mod common;

/// The live proof that what an agent writes never reaches a proof: red on
/// `dev`, green on this branch. Its own file, so that it compiles on `dev`
/// too, as a test target of its own (see its documentation).
#[path = "live/proof.rs"]
mod proof_live;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use nunki::exec::{self, On, PROOF_AT};
use nunki::project::{Config, Project};
use nunki::slot::Slot;

#[test]
fn a_mission_names_its_own_copy_and_the_proof_mounts_it_where_the_spec_says() {
    let slot = Slot {
        name: "one".into(),
        tree: PathBuf::from("/h/slots/one"),
    };
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let plan = nunki::run::proof_plan(&project, &slot, "m1", "0123abcd4567", "rust");
    assert_eq!(plan.copy.name, "nunki-one-proof.m1.0123abcd4567");
    assert_eq!(plan.copy.at, PathBuf::from(PROOF_AT));
    // The mirror nunki keeps beside the slot, and nowhere in the tree.
    assert_eq!(
        plan.mirror,
        (
            PathBuf::from("/h/slots/.nunki-git/one"),
            PathBuf::from(exec::MIRROR_AT)
        )
    );
    // Not the working tree, and that is the whole point of the verb.
    assert_ne!(PROOF_AT, nunki::run::TREE_AT);
    // And never the volume every nunki before kept the copy in.
    assert_eq!(exec::legacy_proof_volume("one"), "nunki-one-proof");
    assert_ne!(plan.copy.name, exec::legacy_proof_volume("one"));
}
#[test]
fn a_slot_with_no_profile_up_says_what_to_do_about_it() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = Slot {
        name: "gone".into(),
        tree: dir.path().join("tree"),
    };
    let engine: Arc<dyn nunki::engine::Engine> =
        Arc::new(nunki::engine::fake::FakeEngine::default());
    let err = exec::run(&project, &slot, engine, &["true".into()], On::Proof).unwrap_err();
    let said = err.to_string();
    assert!(said.contains("nunki mission start"), "{said}");
    assert!(said.contains("nunki slot rebuild"), "{said}");
}

/// A campaign in flight owns the clean copy of `HEAD`, and this is the door
/// everything else reaches it through.
///
/// `mutation.sh` runs `cargo mutants --in-place` there for up to an hour,
/// while `exec::run(On::Proof)` opens with `git reset --hard` and `git clean`.
/// Whoever gets there second wrecks the other: the caller reads a mutant back
/// as the project's code, and the campaign loses the tree under it. The
/// battery then comes back 101 on a function whose body cargo-mutants has
/// replaced, and the flow sends the coder back for a failure that is not in
/// the code.
///
/// Gates 6 and 8 stand down on their own, one layer up. This is for the four
/// callers that do not: `nunki exec`, `nunki mission gates`, and whatever asks
/// next.
#[test]
fn nothing_touches_the_copy_a_campaign_is_rewriting() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = Slot {
        name: "one".into(),
        tree: dir.path().join("tree"),
    };
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    nunki::mutants::write_running(
        &project.hq_root,
        &slot.name,
        &nunki::mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: "def5678".into(),
            started_at: "2026-09-18T22:52:37Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: dir.path().join("mutants.log"),
            deadline_minutes: 45,
        },
    )
    .unwrap();
    let engine = || -> Arc<dyn nunki::engine::Engine> {
        Arc::new(nunki::engine::fake::FakeEngine::default())
    };

    let err = exec::run(&project, &slot, engine(), &["true".into()], On::Proof).unwrap_err();
    let said = err.to_string();
    assert!(said.contains("2026-09-18T22:52:37Z"), "{said}");
    assert!(said.contains("reset --hard"), "{said}");

    // The refresh on its own too: a campaign launcher calls it directly.
    let err = exec::refresh(&project, &slot, engine()).unwrap_err();
    assert!(err.to_string().contains("2026-09-18T22:52:37Z"), "{err}");

    // The working tree is the agent's, and no campaign touches it.
    assert!(
        exec::run(&project, &slot, engine(), &["true".into()], On::Tree).is_ok(),
        "the tree was refused for a campaign that is not in it"
    );

    // And once the campaign is gone, the door opens again — it fails further
    // in, on a tree this fixture never made, which is the point: the refusal
    // is no longer the answer.
    nunki::mutants::forget_running(&project.hq_root, &slot.name).unwrap();
    let after = exec::refresh(&project, &slot, engine())
        .unwrap_err()
        .to_string();
    assert!(!after.contains("2026-09-18T22:52:37Z"), "{after}");
}

/// A slot whose containers are down is lifted before its copy is refreshed,
/// and one whose containers are up is left as it is.
///
/// Without it a slot taken down between two runs — for a refresh of the
/// fragments, or by a restart — has every gate played in the copy come back
/// unplayed, and since the next run is only launched once those gates are
/// played, nothing ever moves again.
#[test]
fn a_slot_whose_containers_are_down_is_lifted_before_its_copy_is_refreshed() {
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    let slot = Slot {
        name: "one".into(),
        tree: tree.clone(),
    };
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let ups = |fake: &FakeEngine| {
        fake.calls()
            .iter()
            .filter(|c| matches!(c, Call::Up(_)))
            .count()
    };

    // Down: lifted first, then refreshed.
    let down = Arc::new(FakeEngine::default());
    let _ = exec::refresh(&project, &slot, down.clone());
    assert_eq!(ups(&down), 1, "{:?}", down.calls());
    let calls = down.calls();
    let up = calls.iter().position(|c| matches!(c, Call::Up(_))).unwrap();
    let exec = calls
        .iter()
        .position(|c| matches!(c, Call::Exec(..)))
        .expect("the refresh ran");
    assert!(up < exec, "lifted after the refresh: {calls:?}");

    // The same through `run`, which is how the gates reach the copy.
    let through_run = Arc::new(FakeEngine::default());
    let _ = exec::run(
        &project,
        &slot,
        through_run.clone(),
        &["true".into()],
        On::Proof,
    );
    assert_eq!(ups(&through_run), 1, "{:?}", through_run.calls());

    // Up: not lifted again. The proof container is the one asked about:
    // the copy lives there.
    let up_already =
        Arc::new(FakeEngine::default().with_container(nunki::compose::PROOF_SERVICE, "cafe1234"));
    let _ = exec::refresh(&project, &slot, up_already.clone());
    assert_eq!(ups(&up_already), 0, "{:?}", up_already.calls());

    // The agent's container up and the proof container down is a slot whose
    // copy has nowhere to be refreshed: lifted.
    let agent_only =
        Arc::new(FakeEngine::default().with_container(nunki::compose::AGENT_SERVICE, "cafe1234"));
    let _ = exec::refresh(&project, &slot, agent_only.clone());
    assert_eq!(ups(&agent_only), 1, "{:?}", agent_only.calls());

    // And `--tree` asks after the agent's container, where it runs.
    let tree_up =
        Arc::new(FakeEngine::default().with_container(nunki::compose::AGENT_SERVICE, "cafe1234"));
    let _ = exec::run(&project, &slot, tree_up.clone(), &["true".into()], On::Tree);
    assert_eq!(ups(&tree_up), 0, "{:?}", tree_up.calls());
}

/// A profile nunki wrote for slot `one`, holding `services` beside its own
/// two, and the slot it belongs to. Its containers are down, so the next
/// `nunki exec` or gate lifts it again.
fn written_profile(root: &Path, services: &str) -> (Project, Slot) {
    let project = project(root);
    let slot = Slot {
        name: "one".into(),
        tree: root.join("tree"),
    };
    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(
        &profile,
        format!(
            "services:\n  agent:\n    image: nunki/agent\n  firewall:\n    image: \
             nunki/firewall\n{services}"
        ),
    )
    .unwrap();
    std::fs::create_dir_all(&project.hq_root).unwrap();
    std::fs::write(
        nunki::services::file(&project),
        r#"{"approved": [
            {"digest": "sha256:approved", "by": "A", "at": "t", "rendering": ""},
            {"digest": "sha256:older", "by": "A", "at": "t", "rendering": ""}
        ]}"#,
    )
    .unwrap();
    (project, slot)
}

fn container(id: &str, service: &str, digest: Option<&str>) -> nunki::engine::Container {
    nunki::engine::Container {
        id: id.into(),
        service: service.into(),
        digest: digest.map(str::to_string),
    }
}

/// A profile written before approvals existed lifts the project's services
/// unlabelled and unfenced. Its containers down, `nunki exec` and the gates
/// lift it again — and that is a second way to lift, beside the launch,
/// unless it goes through the same check: a profile one of whose services
/// is not labelled with an approved rendering starts nothing.
#[test]
fn a_stale_profile_with_an_unapproved_service_is_not_lifted_again() {
    use nunki::engine::fake::{Call, FakeEngine};
    for (why, db) in [
        (
            "written before approvals",
            "  db:\n    image: postgres:16\n    privileged: true\n",
        ),
        (
            "labelled with a rendering nobody approved",
            "  db:\n    image: postgres:16\n    labels:\n      nunki.services: sha256:nobody\n",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (project, slot) = written_profile(dir.path(), db);
        let engine = Arc::new(FakeEngine::default());
        let err = exec::refresh(&project, &slot, engine.clone()).unwrap_err();
        let said = err.to_string();
        assert!(
            said.contains("\"db\"") && said.contains("no human approved"),
            "{why}: {said}"
        );
        let calls = engine.calls();
        assert!(
            !calls
                .iter()
                .any(|c| matches!(c, Call::Up(_) | Call::Remove(_))),
            "{why}: nothing is started, nor taken down: {calls:?}"
        );
        // Through `run` too, which is how the gates reach the copy.
        let engine = Arc::new(FakeEngine::default());
        assert!(exec::run(&project, &slot, engine.clone(), &["true".into()], On::Proof).is_err());
        assert!(
            !engine.calls().iter().any(|c| matches!(c, Call::Up(_))),
            "{why}"
        );
    }
}

/// A profile whose services all carry an approved label is lifted again,
/// and first what it does not lift under that label is taken down, as a
/// launch does: an unlabelled container, an older approved definition, a
/// service the profile does not start. What it lifts stays, and so do
/// nunki's own.
#[test]
fn a_profile_lifted_again_takes_down_what_it_does_not_lift_first() {
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = written_profile(
        dir.path(),
        "  db:\n    image: postgres:16\n    labels:\n      nunki.services: sha256:approved\n",
    );
    let engine = Arc::new(
        FakeEngine::default()
            .with_lifted(container("keep", "db", Some("sha256:approved")))
            .with_lifted(container("unlabelled", "db", None))
            .with_lifted(container("older", "db", Some("sha256:older")))
            .with_lifted(container("miner", "miner", Some("sha256:approved")))
            .with_lifted(container("fw", "firewall", None)),
    );
    let _ = exec::refresh(&project, &slot, engine.clone());
    let calls = engine.calls();
    let removed = calls
        .iter()
        .position(|c| *c == Call::Remove(vec!["unlabelled".into(), "older".into(), "miner".into()]))
        .unwrap_or_else(|| panic!("not taken down as expected: {calls:?}"));
    let up = calls
        .iter()
        .position(|c| matches!(c, Call::Up(_)))
        .unwrap_or_else(|| panic!("not lifted: {calls:?}"));
    assert!(removed < up, "taken down after the lift: {calls:?}");
}

/// A profile that lifts none of the project's services — a mission
/// profile — leaves up what a human approved, as a launch of it does
/// (SPEC 4.2: the services stay up between profiles), and takes down the
/// rest.
#[test]
fn a_profile_lifting_no_service_lifted_again_keeps_what_was_approved() {
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let (project, slot) = written_profile(dir.path(), "");
    let engine = Arc::new(
        FakeEngine::default()
            .with_lifted(container("keep", "db", Some("sha256:older")))
            .with_lifted(container("unlabelled", "db", None)),
    );
    let _ = exec::refresh(&project, &slot, engine.clone());
    let calls = engine.calls();
    assert!(
        calls.contains(&Call::Remove(vec!["unlabelled".into()])),
        "{calls:?}"
    );
    assert!(calls.iter().any(|c| matches!(c, Call::Up(_))), "{calls:?}");
}

/// A profile nunki cannot read back as one starts nothing.
#[test]
fn a_profile_that_cannot_be_read_back_is_not_lifted_again() {
    use nunki::engine::fake::{Call, FakeEngine};
    for (text, wanted) in [
        ("services: [agent]\n", "it has no services"),
        ("name: one\n", "it has no services"),
        ("services: {\n", "is not a profile nunki wrote"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let (project, slot) = written_profile(dir.path(), "");
        std::fs::write(nunki::run::profile_path(&project, &slot.name), text).unwrap();
        let engine = Arc::new(FakeEngine::default());
        let said = exec::refresh(&project, &slot, engine.clone())
            .unwrap_err()
            .to_string();
        assert!(said.contains(wanted), "{text:?}: {said}");
        assert!(
            !engine.calls().iter().any(|c| matches!(c, Call::Up(_))),
            "{text:?}"
        );
    }
}

fn project(root: &Path) -> Project {
    Project::at(
        root.join("repo"),
        Config {
            root: None,
            harness: "claude-code".into(),
            forge: vec!["github.com".into()],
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
        root.join("nunki"),
    )
}

fn git(at: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=Exec Test", "-c", "user.email=exec@test"])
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

/// What `nunki exec` is for, proved the only way it can be.
///
/// A tree with one commit, an **uncommitted** file beside it, and the build
/// cache its stack declares (`target`). The copy must hold the commit, must
/// not hold the uncommitted file — that is the defect this verb exists to
/// prevent, a battery replayed in a tree an agent has been living in — and
/// must keep the declared cache across a refresh, because SPEC 4.4 wants
/// the cache warmed once per mission and kept. What the project ignores and
/// the stack does not declare is not a cache, and is cleaned.
///
/// ```text
/// cargo test --test exec -- --ignored --nocapture
/// ```
#[test]
#[ignore = "lifts real containers; run by hand"]
fn live_a_proof_runs_on_the_commit_and_never_on_what_the_agent_left_behind() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    // The copy's build cache, as the Rust stack declares it in its
    // `writable.txt`: what a refresh spares, by name. Never the project's
    // ignore rules, which a proof can write (volet 1).
    std::fs::create_dir_all(project.fragment("rust")).unwrap();
    std::fs::write(
        project.fragment("rust").join(nunki::project::WRITABLE_FILE),
        "target\n",
    )
    .unwrap();
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    git(&tree, &["init", "-q", "-b", "work"]);
    std::fs::write(tree.join(".gitignore"), "target/\nscratch/\n").unwrap();
    std::fs::write(tree.join("hello.txt"), "from the commit\n").unwrap();
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "the lot"]);
    let head = git(&tree, &["rev-parse", "HEAD"]);
    // What an agent leaves in its tree and what a proof must never see.
    std::fs::write(tree.join("stray.txt"), "an uncommitted Makefile, morally\n").unwrap();

    let slot = Slot {
        name: "execlive".into(),
        tree: tree.clone(),
    };
    let file = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // Alpine plus git: this test is about what the copy contains, not about
    // ownership — that one is settled by the mount point nunki's own image
    // layer creates, and measured there.
    //
    // Which is why `safe.directory` is set below. A real profile runs as the
    // host's own uid (`compose::generate` writes `user:`), so git in the
    // container and the owner of the mounted tree are the same person and it
    // never asks. This fixture runs as root, because it installs git at
    // start-up and `apk` needs to. On Linux git then refuses the host-owned
    // mirror —
    // "detected dubious ownership", measured on the ubuntu runner — while on
    // macOS the engine's file sharing hides the mismatch and it passes. The
    // fixture says out loud what the real profile gets by construction. The
    // refresh reads no global configuration, so it says `safe.directory` for
    // its two repositories on its own command line; the global one here is
    // for the commands this test runs in the copy.
    let volume = nunki::run::proof_volume(&slot.name, "m1", "execlive");
    // The mirror exists before anything mounts it, as it does for every slot
    // nunki makes: a bind whose source is missing is created by the engine,
    // empty and as root.
    let mirror = nunki::git::SlotGit::open(&tree)
        .unwrap()
        .mirror()
        .to_path_buf();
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
             \x20     - {volume}:{PROOF_AT}\n\
             \x20     - {mirror}:{mirror_at}:ro\n\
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
            mirror = mirror.display(),
            mirror_at = nunki::exec::MIRROR_AT,
        ),
    )
    .unwrap();

    let engine: Arc<dyn nunki::engine::Engine> = Arc::new(nunki::engine::docker::Docker::real());
    let compose_project = nunki::compose::project_name(&project.session(), &slot.name).unwrap();
    let _ = engine.down(&file, &compose_project, true);
    let down = common::taken_down(engine.clone(), &[&file], &compose_project);
    engine.up(&file, &compose_project).unwrap();

    let say = |argv: &[&str], on: On| {
        exec::run(
            &project,
            &slot,
            engine.clone(),
            &argv.iter().map(|a| a.to_string()).collect::<Vec<_>>(),
            on,
        )
        .unwrap()
    };

    // The copy holds the commit.
    let out = say(&["cat", "hello.txt"], On::Proof);
    assert!(out.ok(), "{out:?}");
    assert_eq!(out.stdout.trim(), "from the commit");
    let at = say(&["git", "rev-parse", "HEAD"], On::Proof);
    assert_eq!(at.stdout.trim(), head, "the copy is at the slot's HEAD");

    // And not what the agent left uncommitted. This is the defect the verb
    // exists to prevent.
    let stray = say(&["ls", "stray.txt"], On::Proof);
    assert!(
        !stray.ok(),
        "an uncommitted file must not reach the copy: {stray:?}"
    );

    // The build cache the stack declares survives a refresh; a stray left in
    // the copy does not, and neither does a path the project ignores and the
    // stack does not declare.
    let seeded = say(
        &[
            "sh",
            "-c",
            "mkdir -p target scratch && date > target/warm && touch scratch/ignored leftover",
        ],
        On::Proof,
    );
    assert!(seeded.ok(), "{seeded:?}");
    let kept = say(&["cat", "target/warm"], On::Proof);
    assert!(
        kept.ok() && !kept.stdout.trim().is_empty(),
        "the declared cache is warmed once per mission and kept (SPEC 4.4): {kept:?}"
    );
    let ignored = say(&["ls", "scratch/ignored"], On::Proof);
    assert!(
        !ignored.ok(),
        "an ignored path the stack does not declare is cleaned: {ignored:?}"
    );
    let leftover = say(&["ls", "leftover"], On::Proof);
    assert!(
        !leftover.ok(),
        "an untracked leftover from a previous exec is cleaned: {leftover:?}"
    );

    // `--tree` really is the other tree, which is why it is not the default.
    let in_tree = say(&["ls", "stray.txt"], On::Tree);
    assert!(in_tree.ok(), "{in_tree:?}");

    // A command's own status comes back, so a red battery is red.
    let failed = say(&["sh", "-c", "exit 3"], On::Proof);
    assert_eq!(failed.status, 3);

    down.now().unwrap();
}

/// A slot whose tree holds one commit, and whose profile is written: what
/// every door into the copy needs to get as far as the engine.
fn committed_slot(root: &Path) -> (Project, Slot, String) {
    let project = project(root);
    let tree = root.join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["init", "-q"]);
    git(&["commit", "-q", "--allow-empty", "-m", "base"]);
    let head = git(&["rev-parse", "HEAD"]);
    let profile = nunki::run::profile_path(&project, "one");
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    (
        project,
        Slot {
            name: "one".into(),
            tree,
        },
        head,
    )
}

/// The services each `exec` the fake engine was asked for named, and
/// whether its command works in the copy.
fn execs(fake: &nunki::engine::fake::FakeEngine) -> Vec<(String, bool)> {
    fake.calls()
        .into_iter()
        .filter_map(|c| match c {
            nunki::engine::fake::Call::Exec(_, service, argv) => {
                Some((service, argv.iter().any(|a| a.contains(PROOF_AT))))
            }
            _ => None,
        })
        .collect()
}

/// Every door that works in the clean copy of `HEAD` reaches the proof
/// container, the only one that mounts it — `exec::run(On::Proof)`, the
/// refreshes, and the lift before them — and `nunki exec --tree` still
/// reaches the agent's, where the working tree is. A door into the copy that
/// named the agent's service would refresh and run in an empty directory of
/// the agent's image, which is not the copy.
#[test]
fn every_door_into_the_copy_reaches_the_proof_container_and_the_tree_the_agents() {
    use nunki::compose::{AGENT_SERVICE, PROOF_SERVICE};
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let (project, slot, head) = committed_slot(dir.path());
    let up = || {
        Arc::new(
            FakeEngine::default()
                .with_container(PROOF_SERVICE, "proof1234")
                .with_container(AGENT_SERVICE, "agent1234"),
        )
    };

    let doors: Vec<(&str, Arc<FakeEngine>)> = vec![
        ("run on the copy", {
            let fake = up();
            exec::run(&project, &slot, fake.clone(), &["true".into()], On::Proof).unwrap();
            fake
        }),
        ("refresh", {
            let fake = up();
            exec::refresh(&project, &slot, fake.clone()).unwrap();
            fake
        }),
        ("refresh to a commit", {
            let fake = up();
            exec::refresh_to(&project, &slot, fake.clone(), "HEAD", &head).unwrap();
            fake
        }),
    ];
    for (door, fake) in doors {
        let asked = execs(&fake);
        assert!(!asked.is_empty(), "{door}: nothing ran");
        assert!(
            asked
                .iter()
                .all(|(service, in_copy)| *in_copy && service == PROOF_SERVICE),
            "{door}: {asked:?}"
        );
        // The lift before it asks after the proof container, not the agent's.
        assert!(
            fake.calls()
                .iter()
                .any(|c| matches!(c, Call::ContainerOf(_, s) if s == PROOF_SERVICE)),
            "{door}: {:?}",
            fake.calls()
        );
        assert!(
            !fake
                .calls()
                .iter()
                .any(|c| matches!(c, Call::ContainerOf(_, s) if s == AGENT_SERVICE)),
            "{door}: {:?}",
            fake.calls()
        );
    }

    // `--tree`: the agent's container, on the tree, and nothing refreshed.
    let fake = up();
    exec::run(&project, &slot, fake.clone(), &["true".into()], On::Tree).unwrap();
    let asked = execs(&fake);
    assert_eq!(asked, vec![(AGENT_SERVICE.to_string(), false)]);
    let Some(Call::Exec(_, _, argv)) = fake
        .calls()
        .into_iter()
        .find(|c| matches!(c, Call::Exec(..)))
    else {
        unreachable!("asked above");
    };
    assert!(argv.contains(&nunki::run::TREE_AT.to_string()), "{argv:?}");
}

/// Which service a command on each tree runs in, said once.
#[test]
fn the_copy_is_the_proof_containers_and_the_tree_the_agents() {
    assert_eq!(On::Proof.service(), nunki::compose::PROOF_SERVICE);
    assert_eq!(On::Tree.service(), nunki::compose::AGENT_SERVICE);
}

/// The one spawner a campaign is launched, reached and stopped through
/// names the proof container.
#[test]
fn a_campaign_is_spawned_in_the_proof_container() {
    use nunki::harness::spawn::Spawner;
    let dir = tempfile::tempdir().unwrap();
    let (project, slot, _) = committed_slot(dir.path());
    let fake = Arc::new(
        nunki::engine::fake::FakeEngine::default()
            .with_liveness("proof1234", nunki::engine::Liveness::Running),
    );
    let spawner = exec::proof_spawner(&project, &slot.name, fake.clone()).unwrap();
    // Asked whether a campaign is still there, it asks the proof container.
    let _ = spawner.alive(&nunki::harness::spawn::Spawned {
        pid: Some(57),
        container: "proof1234".into(),
    });
    let asked = execs(&fake);
    assert!(!asked.is_empty(), "{:?}", fake.calls());
    assert!(
        asked
            .iter()
            .all(|(service, _)| service == nunki::compose::PROOF_SERVICE),
        "{asked:?}"
    );
}

/// No process of an agent's run is left while a proof plays: before every
/// door into the copy runs anything there, the agent's container is
/// stopped and removed — the whole of its PID namespace with it, whatever
/// process group a process left for. `--tree` runs in that container, and
/// stops nothing.
#[test]
fn the_agents_container_is_stopped_before_any_proof_plays() {
    use nunki::compose::{AGENT_SERVICE, PROOF_SERVICE};
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let (project, slot, head) = committed_slot(dir.path());
    let up = || {
        Arc::new(
            FakeEngine::default()
                .with_container(PROOF_SERVICE, "proof1234")
                .with_container(AGENT_SERVICE, "agent1234"),
        )
    };
    let stopped_then_played = |door: &str, fake: &FakeEngine| {
        let calls = fake.calls();
        let stop = calls
            .iter()
            .position(|c| matches!(c, Call::Stop(_, s) if s == &vec![AGENT_SERVICE.to_string()]))
            .unwrap_or_else(|| panic!("{door}: the agent's container was not stopped: {calls:?}"));
        let played = calls
            .iter()
            .position(|c| matches!(c, Call::Exec(_, s, _) if s == PROOF_SERVICE))
            .unwrap_or_else(|| panic!("{door}: nothing played: {calls:?}"));
        assert!(stop < played, "{door}: played before the stop: {calls:?}");
        // Only the agent's: the proof's and the firewall's stay up.
        assert!(
            !calls.iter().any(|c| matches!(c, Call::Stop(_, s)
                if s.iter().any(|s| s != AGENT_SERVICE))),
            "{door}: {calls:?}"
        );
    };

    let fake = up();
    exec::run(&project, &slot, fake.clone(), &["true".into()], On::Proof).unwrap();
    stopped_then_played("run on the copy", &fake);
    let fake = up();
    exec::refresh(&project, &slot, fake.clone()).unwrap();
    stopped_then_played("refresh", &fake);
    let fake = up();
    exec::refresh_to(&project, &slot, fake.clone(), "HEAD", &head).unwrap();
    stopped_then_played("refresh to a commit", &fake);

    let fake = up();
    exec::run(&project, &slot, fake.clone(), &["true".into()], On::Tree).unwrap();
    assert!(
        !fake.calls().iter().any(|c| matches!(c, Call::Stop(..))),
        "{:?}",
        fake.calls()
    );
}
