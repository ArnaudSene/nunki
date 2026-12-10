//! Slots (SPEC 4.2, 3.2, 3.3): a clone without hard links, beside the
//! repository, that refuses to be removed while it holds work.

use std::path::{Path, PathBuf};

use nunki::project::{Config, Project, ProtectedPaths};
use nunki::slot::{SlotError, add, find, list, rm, slots_dir};

fn git(at: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(at)
        .args(args)
        .output()
        .expect("git is on the path");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A real repository with one commit, so the clone has something to carry.
fn repository(dir: &Path) -> Project {
    let root = dir.join("demo");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@example.com"]);
    git(&root, &["config", "user.name", "Test"]);
    std::fs::write(root.join("README.md"), "one\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "first"]);

    Project::at(
        root,
        Config {
            root: None,
            harness: "claude-code".to_string(),
            forge: Vec::new(),
            stacks: Vec::new(),
            protected_branches: vec!["main".to_string()],
            protected_paths: ProtectedPaths::default(),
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
    )
}

#[test]
fn a_slot_is_a_clone_beside_the_repository_with_no_hard_links() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();

    assert_eq!(slot.tree, slots_dir(&project).join("one"));
    assert_eq!(
        slot.tree.parent().unwrap().parent(),
        project.root.parent(),
        "the slot lives beside the repository, on the same filesystem"
    );
    assert_eq!(git(&slot.tree, &["log", "-1", "--format=%s"]), "first");

    // No hard links: a local clone shares its objects otherwise, and a raw
    // write in a container corrupts the human's history too (SPEC 3.2).
    assert!(!shares_objects(&project.root, &slot.tree));
}

/// Do the two repositories share an object file? A hard-linked clone does.
fn shares_objects(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let inodes = |root: &Path| -> Vec<(u64, u64)> {
        let mut out = Vec::new();
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else {
                    out.push(p);
                }
            }
        }
        let mut files = Vec::new();
        walk(&root.join(".git/objects"), &mut files);
        for f in files {
            if let Ok(m) = std::fs::metadata(&f) {
                out.push((m.dev(), m.ino()));
            }
        }
        out
    };
    let left = inodes(a);
    let right = inodes(b);
    left.iter().any(|i| right.contains(i))
}

#[test]
fn a_slot_keeps_the_repository_as_an_origin_a_container_cannot_reach() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();

    let origin = git(&slot.tree, &["remote", "get-url", "origin"]);
    // A host path, not a URL: nothing in the container mounts it, so there
    // is nowhere to push (SPEC 3.2).
    assert_eq!(origin, project.root.display().to_string());
    assert!(!origin.contains("://"), "{origin}");
}

#[test]
fn two_slots_of_the_same_name_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    assert!(matches!(
        add(&project, "one").unwrap_err(),
        SlotError::Exists(..)
    ));
}

#[test]
fn a_name_that_compose_would_refuse_is_refused_here_first() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    for bad in ["Feat/One", "-one", "", "un espace"] {
        assert!(
            matches!(add(&project, bad).unwrap_err(), SlotError::BadName(_)),
            "{bad:?} should be refused"
        );
    }
    assert!(add(&project, "lot_2-b").is_ok());
}

#[test]
fn slots_are_listed_in_order_and_found_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "two").unwrap();
    add(&project, "one").unwrap();

    let names: Vec<String> = list(&project).into_iter().map(|s| s.name).collect();
    assert_eq!(names, vec!["one", "two"]);
    assert_eq!(find(&project, "two").unwrap().name, "two");
    assert!(matches!(
        find(&project, "three").unwrap_err(),
        SlotError::Unknown(..)
    ));
}

#[test]
fn removing_a_slot_that_holds_commits_is_refused_and_names_the_branch() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();

    git(&slot.tree, &["config", "user.email", "t@example.com"]);
    git(&slot.tree, &["config", "user.name", "Test"]);
    git(&slot.tree, &["checkout", "-qb", "feat/work"]);
    std::fs::write(slot.tree.join("new.txt"), "work\n").unwrap();
    git(&slot.tree, &["add", "."]);
    git(&slot.tree, &["commit", "-qm", "the work nobody fetched"]);

    let err = rm(&project, "one", false).unwrap_err();
    match &err {
        SlotError::Unfetched { branch, count, .. } => {
            assert_eq!(branch, "feat/work", "the human is told where the work is");
            assert_eq!(*count, 1);
        }
        other => panic!("expected a refusal, got {other}"),
    }
    assert!(err.to_string().contains("nunki mission fetch"), "{err}");
    assert!(slot.tree.exists(), "nothing was removed");

    // Said explicitly, it goes.
    rm(&project, "one", true).unwrap();
    assert!(!slot.tree.exists());
}

#[test]
fn removing_a_slot_with_uncommitted_work_is_refused_too() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("scratch.txt"), "not committed\n").unwrap();

    assert!(matches!(
        rm(&project, "one", false).unwrap_err(),
        SlotError::Dirty(_)
    ));
    assert!(slot.tree.exists());
}

#[test]
fn a_slot_that_carries_nothing_new_is_removed_without_argument() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    rm(&project, "one", false).unwrap();
    assert!(!slot.tree.exists());
    assert!(list(&project).is_empty());
}

/// `nunki slot reset` puts a slot back to a clean state without destroying it.
///
/// What it removes, and what it deliberately does not: the **clone stays** —
/// `nunki slot rm` is the verb that deletes one, and a reset that quietly did
/// the same would be a name lying about a destructive act. What goes is the
/// work in progress, and the slot's named volumes, which is the real reason
/// to reach for it.
#[test]
fn resetting_discards_the_work_in_progress_and_keeps_the_clone() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    std::fs::write(slot.tree.join("README.md"), "changed\n").unwrap();
    assert!(!nunki::git::is_clean(&slot.tree).unwrap());

    // An engine holding no volume: a volume never created is not an error —
    // a slot reset before its first run has none.
    let reset = nunki::slot::reset(
        &project,
        "one",
        &nunki::engine::fake::FakeEngine::default(),
        false,
    )
    .unwrap();
    assert!(reset.discarded);
    assert!(reset.volumes.is_empty());
    assert!(nunki::git::is_clean(&slot.tree).unwrap());
    assert!(!slot.tree.join("half-written.rs").exists());
    assert!(slot.tree.join(".git").is_dir(), "the clone stays");
    let _ = dir;
}

/// It refuses on the same grounds as `rm`, and for the same reason: commits
/// the repository does not have are work nobody else holds, and a verb that
/// discarded them because its name sounds mild would be the worst kind of
/// verb.
#[test]
fn resetting_refuses_while_the_slot_holds_work_the_repository_lacks() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("new.rs"), "pub fn two() {}\n").unwrap();
    git(&slot.tree, &["add", "-A"]);
    git(
        &slot.tree,
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-qm",
            "work nobody else has",
        ],
    );

    let err = nunki::slot::reset(
        &project,
        "one",
        &nunki::engine::fake::FakeEngine::default(),
        false,
    )
    .unwrap_err();
    assert!(
        matches!(err, nunki::slot::SlotError::Unfetched { .. }),
        "{err}"
    );
    // The commit is still there: refused means refused.
    assert_eq!(
        nunki::git::commits_not_in(&slot.tree, &project.root)
            .unwrap()
            .len(),
        1
    );

    // And said explicitly, it goes.
    nunki::slot::reset(
        &project,
        "one",
        &nunki::engine::fake::FakeEngine::default(),
        true,
    )
    .unwrap();
    let _ = dir;
}

/// Which volumes a slot owns is listed from the project, not from a profile
/// file: a profile is regenerated at every launch and may not exist at all,
/// and a reset must be able to clean a slot whose last profile is gone.
#[test]
fn a_slots_volumes_are_known_without_a_profile_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = repository(dir.path());
    project.config.stacks = vec!["rust".into()];
    std::fs::create_dir_all(project.fragment("rust")).unwrap();
    std::fs::write(
        project.fragment("rust").join(nunki::project::WRITABLE_FILE),
        "target\nmy_build-dir\n",
    )
    .unwrap();
    let slot = nunki::slot::Slot {
        name: "one".to_string(),
        tree: dir.path().join("nowhere"),
    };
    std::fs::write(
        project.fragment("rust").join(nunki::project::CACHES_FILE),
        "/home/agent/.cargo/registry\n",
    )
    .unwrap();

    let names = nunki::slot::volumes_of(&project, &slot);
    assert!(
        names.contains(&nunki::exec::legacy_proof_volume("one")),
        "{names:?}"
    );
    assert!(
        names.contains(&"nunki-one-harness".to_string()),
        "{names:?}"
    );
    // The per-slot names every nunki before per-mission state wrote: a
    // reset still removes them.
    assert!(
        names.contains(&"nunki-one-security-target".to_string()),
        "{names:?}"
    );
    // A path holding `_` and `-` keeps both, as the per-slot names spelled
    // them: a reset that spelled it otherwise would leave that volume.
    assert!(
        names.contains(&"nunki-one-security-my_build-dir".to_string()),
        "{names:?}"
    );
    assert!(
        names.contains(&"nunki-one-cache--home-agent--cargo-registry".to_string()),
        "{names:?}"
    );

    // The per-mission ones are named after a value frozen in each mission's
    // state, so they are recognised rather than listed: whatever the
    // mission, its framing or the role, they are this slot's. A project
    // service's volume, and another slot's, are not.
    for key in [
        nunki::run::harness_volume("one", "m1", "0123abcd4567", nunki::harness::Role::Coder),
        nunki::run::cache_volume(
            "one",
            "gone",
            "89abcdef0123",
            nunki::harness::Role::Security,
            "/home/agent/.cargo/registry",
        ),
        nunki::run::writable_volume("one", "m2", "fedcba987654", "target"),
        nunki::run::proof_volume("one", "gone", "89abcdef0123"),
        nunki::run::proof_cache_volume("one", "m2", "fedcba987654", "/home/agent/.cargo/registry"),
    ] {
        assert!(nunki::slot::owns(&project, &slot, &key), "{key}");
    }
    for key in [
        "dbdata".to_string(),
        nunki::run::harness_volume("two", "m1", "0123abcd4567", nunki::harness::Role::Coder),
        "nunki-one-harnessed".to_string(),
        nunki::run::proof_volume("two", "m1", "0123abcd4567"),
        "nunki-one-proofed".to_string(),
    ] {
        assert!(!nunki::slot::owns(&project, &slot, &key), "{key}");
    }
}

/// The slot's Compose project, as `nunki` names it.
fn compose_project(project: &Project) -> String {
    nunki::compose::project_name(&project.session(), "one").unwrap()
}

/// A container of the slot's profile, up and mounting its volumes.
fn the_agent() -> nunki::engine::Container {
    nunki::engine::Container {
        id: "cafe1234".into(),
        service: "agent".into(),
        digest: None,
    }
}

/// `slot reset` really empties the caches while a profile stands: an engine
/// refuses to remove a volume a container mounts, so the slot's containers go
/// first — containers only, through a call that never takes a volume — and
/// then its named volumes, by name. A volume that is not the slot's is never
/// touched.
#[test]
fn resetting_takes_the_slots_containers_down_and_then_empties_its_caches() {
    use nunki::engine::fake::{Call, FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    let cache = nunki::exec::legacy_proof_volume("one");
    let harness = "nunki-one-harness".to_string();
    let engine = FakeEngine::default()
        .with_lifted(the_agent())
        .with_volume(&cache)
        .with_volume(&harness)
        .with_volume("someone-elses-volume");

    // The control: with the container standing, the engine refuses.
    assert!(
        nunki::engine::Engine::remove_volume(
            &FakeEngine::default()
                .with_lifted(the_agent())
                .with_volume(&cache),
            "nunki-one",
            &cache
        )
        .is_err(),
        "the fake does not model a volume in use, and this test proves nothing"
    );

    let reset = nunki::slot::reset(&project, "one", &engine, false).unwrap();

    assert_eq!(reset.taken_down, ["agent"]);
    let mut removed = reset.volumes.clone();
    removed.sort();
    let mut expected = vec![cache.clone(), harness.clone()];
    expected.sort();
    assert_eq!(removed, expected);
    assert!(reset.failed.is_empty(), "{:?}", reset.failed);
    assert_eq!(engine.volumes(), ["someone-elses-volume"]);

    // In that order, and the containers by id: never `down --volumes`.
    let calls = engine.calls.lock().unwrap().clone();
    let removed_at = calls
        .iter()
        .position(|c| *c == Call::Remove(vec!["cafe1234".into()]))
        .expect("the slot's containers were taken down");
    let first_volume = calls
        .iter()
        .position(|c| matches!(c, Call::RemoveVolume(_)))
        .unwrap();
    assert!(removed_at < first_volume, "{calls:?}");
    assert!(
        calls.contains(&Call::Containers(compose_project(&project))),
        "{calls:?}"
    );
    assert!(
        !calls.iter().any(|c| matches!(c, Call::Down(..))),
        "{calls:?}"
    );
    let _ = slot;
}

/// A volume the engine still will not remove is said, with the engine's
/// reason, rather than counted as one there was nothing to remove.
#[test]
fn a_volume_reset_could_not_remove_is_said() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    let cache = nunki::exec::legacy_proof_volume("one");
    let engine = FakeEngine::default().with_volume_held(&cache);

    let reset = nunki::slot::reset(&project, "one", &engine, false).unwrap();

    assert!(reset.volumes.is_empty());
    assert_eq!(reset.failed.len(), 1, "{:?}", reset.failed);
    assert_eq!(reset.failed[0].0, cache);
    assert!(reset.failed[0].1.contains("in use"), "{:?}", reset.failed);
}

/// Taking the slot's container down under a run, or under a campaign, would
/// end it under the mission that owns it: refused, and nothing touched.
#[test]
fn resetting_refuses_while_a_run_or_a_campaign_is_in_flight_in_the_slot() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    let header = nunki::mission::Header {
        branch: "mission/x".into(),
        base: "main".into(),
        lots: vec![nunki::mission::Lot {
            id: "L1".into(),
            title: "one".into(),
        }],
        integration: nunki::mission::Integration::None {
            reason: "none".into(),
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
    nunki::mission::dir::create(&project.hq_root, "m1", &header, "do it").unwrap();
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    let mut state = nunki::state::MissionState {
        id: "m1".into(),
        slot: "one".into(),
        flow: nunki::mission::flow::Flow::new(header).unwrap(),
        run: Some(nunki::harness::RunHandle {
            session: nunki::harness::SessionId("s1".into()),
            container: "cafe1234".into(),
            pid: Some(41),
            log: PathBuf::from("/dev/null"),
        }),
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
        updated_at: "2026-09-10T00:00:00Z".into(),
        revision: 0,
        framing: None,
    };
    store.save(&state).unwrap();
    let engine = FakeEngine::default().with_lifted(the_agent());

    let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
    assert!(matches!(err, SlotError::Busy { .. }), "{err}");
    assert!(err.to_string().contains("mission m1"), "{err}");
    assert!(
        slot.tree.join("half-written.rs").exists(),
        "refused means refused"
    );
    assert!(engine.calls.lock().unwrap().is_empty());

    // The run is over; a campaign rewrites the copy now.
    state.run = None;
    store.save(&state).unwrap();
    nunki::mutants::write_running(
        &project.hq_root,
        "one",
        &nunki::mutants::Running {
            off_mission: None,
            chain: Default::default(),
            fingerprint: "abc1234".into(),
            head: "def5678".into(),
            started_at: "2026-09-18T22:52:37Z".into(),
            container: "cafe1234".into(),
            pid: Some(41),
            log: PathBuf::from("/dev/null"),
            deadline_minutes: 45,
        },
    )
    .unwrap();
    let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
    assert!(err.to_string().contains("mutation campaign"), "{err}");

    // Neither: it resets.
    nunki::mutants::forget_running(&project.hq_root, "one").unwrap();
    nunki::slot::reset(&project, "one", &engine, true).unwrap();
    assert!(!slot.tree.join("half-written.rs").exists());
}

/// Frame mission `id` in `project`'s HQ, as `mission new` does, with no
/// state: never started.
fn framed(project: &Project, id: &str) {
    let header = nunki::mission::Header {
        branch: "mission/x".into(),
        base: "main".into(),
        lots: vec![nunki::mission::Lot {
            id: "L1".into(),
            title: "one".into(),
        }],
        integration: nunki::mission::Integration::None {
            reason: "none".into(),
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
    nunki::mission::dir::create(&project.hq_root, id, &header, "do it").unwrap();
}

/// A state that cannot be read is not a state that says nothing runs: the
/// reset refuses, names the file and why, says how to get past it, and
/// changes nothing — not the tree, not a container, not a volume. Whether
/// the file is not JSON or cannot be read at all.
#[test]
fn resetting_refuses_when_a_missions_state_cannot_be_read() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    framed(&project, "m1");
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    let file = store.root().join("missions/m1.json");
    let cache = nunki::exec::legacy_proof_volume("one");

    for unreadable in ["corrupt", "a directory"] {
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::remove_dir(&file);
        match unreadable {
            "corrupt" => std::fs::write(&file, "{ half a state").unwrap(),
            _ => std::fs::create_dir(&file).unwrap(),
        }
        let engine = FakeEngine::default()
            .with_lifted(the_agent())
            .with_volume(&cache);

        let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
        assert!(
            matches!(err, SlotError::StateUnreadable { .. }),
            "{unreadable}: {err}"
        );
        let said = err.to_string();
        assert!(said.contains(&file.display().to_string()), "{said}");
        assert!(said.contains("mission m1"), "{said}");
        assert!(said.contains("nothing in it was changed"), "{said}");
        assert!(said.contains("nunki mission archive m1"), "{said}");
        assert!(
            slot.tree.join("half-written.rs").exists(),
            "{unreadable}: refused means refused"
        );
        assert!(engine.calls.lock().unwrap().is_empty(), "{unreadable}");
        assert_eq!(
            engine.volumes(),
            std::slice::from_ref(&cache),
            "{unreadable}"
        );
    }
}

/// Only the missions not archived count: once the broken mission is
/// archived — its folder and its state out of `missions/` — the reset
/// proceeds. So does one beside a mission framed and never started, which
/// has no state and nothing in flight.
#[test]
fn an_archived_broken_state_or_a_mission_never_started_does_not_block_a_reset() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    framed(&project, "never-started");
    framed(&project, "broken");
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    let file = store.root().join("missions/broken.json");
    std::fs::write(&file, "{ half a state").unwrap();
    let engine = FakeEngine::default().with_lifted(the_agent());
    assert!(nunki::slot::reset(&project, "one", &engine, true).is_err());

    // What `mission archive` leaves: both under `archive/`.
    let archive = project.hq_root.join("archive/broken");
    std::fs::create_dir_all(project.hq_root.join("archive")).unwrap();
    std::fs::rename(project.hq_root.join("missions/broken"), &archive).unwrap();
    std::fs::rename(&file, archive.join("broken.json")).unwrap();

    let reset = nunki::slot::reset(&project, "one", &engine, true).unwrap();
    assert!(reset.discarded);
    assert_eq!(reset.taken_down, ["agent"]);
    assert!(!slot.tree.join("half-written.rs").exists());
}

/// A state store that will not open says nothing about what runs either:
/// refused, with the reason, and nothing changed.
#[test]
fn resetting_refuses_when_the_state_store_will_not_open() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    let state = project.hq_root.join("state");
    let _ = std::fs::remove_dir_all(&state);
    std::fs::create_dir_all(&project.hq_root).unwrap();
    std::fs::write(&state, "not a directory").unwrap();
    let engine = FakeEngine::default().with_lifted(the_agent());

    let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
    assert!(matches!(err, SlotError::StoreUnreadable { .. }), "{err}");
    assert!(
        err.to_string().contains("nothing in it was changed"),
        "{err}"
    );
    assert!(slot.tree.join("half-written.rs").exists());
    assert!(engine.calls.lock().unwrap().is_empty());
}

/// A run in another slot is not this slot's: the reset proceeds.
#[test]
fn a_run_in_another_slot_does_not_block_a_reset() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    framed(&project, "m1");
    let header = nunki::mission::dir::read_header(&project.hq_root, "m1").unwrap();
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    let mut state = nunki::state::MissionState {
        id: "m1".into(),
        slot: "two".into(),
        flow: nunki::mission::flow::Flow::new(header).unwrap(),
        run: Some(nunki::harness::RunHandle {
            session: nunki::harness::SessionId("s1".into()),
            container: "cafe1234".into(),
            pid: Some(41),
            log: PathBuf::from("/dev/null"),
        }),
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
        updated_at: "2026-09-10T00:00:00Z".into(),
        revision: 0,
        framing: None,
    };
    store.save(&state).unwrap();

    let engine = FakeEngine::default().with_lifted(the_agent());
    nunki::slot::reset(&project, "one", &engine, true).unwrap();
    // The control: the same run, in this slot, refuses.
    state.slot = "one".into();
    store.save(&state).unwrap();
    assert!(nunki::slot::reset(&project, "one", &engine, true).is_err());
}

/// A live run of mission `id` in slot `one`, recorded in the state store,
/// its mission framed as `mission new` frames it.
fn running(project: &Project, id: &str) -> nunki::state::MissionState {
    framed(project, id);
    let header = nunki::mission::dir::read_header(&project.hq_root, id).unwrap();
    let state = nunki::state::MissionState {
        id: id.into(),
        slot: "one".into(),
        flow: nunki::mission::flow::Flow::new(header).unwrap(),
        run: Some(nunki::harness::RunHandle {
            session: nunki::harness::SessionId("s1".into()),
            container: "cafe1234".into(),
            pid: Some(41),
            log: PathBuf::from("/dev/null"),
        }),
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
        updated_at: "2026-09-10T00:00:00Z".into(),
        revision: 0,
        framing: None,
    };
    nunki::state::Store::open(&project.hq_root)
        .unwrap()
        .save(&state)
        .unwrap();
    state
}

/// A list of missions that cannot be read is not an empty list: with a live
/// run in the slot and `missions/` unreadable — at mode 000, or not a
/// directory at all — the reset refuses, names the directory and why, and
/// changes nothing: not the tree, not a container, not a volume.
#[test]
fn resetting_refuses_when_the_list_of_missions_cannot_be_read() {
    use nunki::engine::fake::FakeEngine;
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    running(&project, "m1");
    let missions = project.hq_root.join("missions");
    let cache = nunki::exec::legacy_proof_volume("one");

    for unreadable in ["mode 000", "a file"] {
        match unreadable {
            "mode 000" => {
                std::fs::set_permissions(&missions, std::fs::Permissions::from_mode(0o000))
                    .unwrap();
                // Under a uid that reads through any mode, this case
                // proves nothing; the other one still does.
                if std::fs::read_dir(&missions).is_ok() {
                    eprintln!("mode 000 does not stop this uid: case not measured");
                    std::fs::set_permissions(&missions, std::fs::Permissions::from_mode(0o755))
                        .unwrap();
                    continue;
                }
            }
            _ => {
                std::fs::set_permissions(&missions, std::fs::Permissions::from_mode(0o755))
                    .unwrap();
                std::fs::rename(&missions, dir.path().join("missions-aside")).unwrap();
                std::fs::write(&missions, "not a directory").unwrap();
            }
        }
        let engine = FakeEngine::default()
            .with_lifted(the_agent())
            .with_volume(&cache);

        let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
        assert!(
            matches!(err, SlotError::MissionsUnreadable { .. }),
            "{unreadable}: {err}"
        );
        let said = err.to_string();
        assert!(said.contains(&missions.display().to_string()), "{said}");
        assert!(said.contains("nothing in it was changed"), "{said}");
        assert!(
            slot.tree.join("half-written.rs").exists(),
            "{unreadable}: refused means refused"
        );
        assert!(engine.calls.lock().unwrap().is_empty(), "{unreadable}");
        assert_eq!(
            engine.volumes(),
            std::slice::from_ref(&cache),
            "{unreadable}"
        );
    }
}

/// A run the state store records in this slot blocks the reset whether or
/// not its mission folder is listed: without its `MISSION.md`, or without
/// its folder at all. The control: the same mission with no run in flight,
/// everything readable, and the reset proceeds as it always did.
#[test]
fn a_run_the_state_records_blocks_a_reset_without_its_mission_folder() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("half-written.rs"), "fn oops(").unwrap();
    let mut state = running(&project, "m1");
    let folder = project.hq_root.join("missions/m1");
    let engine = FakeEngine::default().with_lifted(the_agent());

    std::fs::remove_file(folder.join("MISSION.md")).unwrap();
    let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
    assert!(matches!(err, SlotError::Busy { .. }), "{err}");
    assert!(err.to_string().contains("mission m1"), "{err}");

    std::fs::remove_dir_all(&folder).unwrap();
    let err = nunki::slot::reset(&project, "one", &engine, true).unwrap_err();
    assert!(matches!(err, SlotError::Busy { .. }), "{err}");
    assert!(slot.tree.join("half-written.rs").exists());
    assert!(engine.calls.lock().unwrap().is_empty());

    framed(&project, "m1");
    state.run = None;
    nunki::state::Store::open(&project.hq_root)
        .unwrap()
        .save(&state)
        .unwrap();
    let reset = nunki::slot::reset(&project, "one", &engine, true).unwrap();
    assert_eq!(reset.taken_down, ["agent"]);
    assert!(!slot.tree.join("half-written.rs").exists());
}

/// What `slot rebuild` is handed to build with, and whether it was called:
/// the build stands behind a closure, so a refusal is proved by a build that
/// never ran rather than by an error alone.
fn rebuilt(
    project: &Project,
    slot: Option<&str>,
    engine: std::sync::Arc<dyn nunki::engine::Engine>,
) -> (
    Result<PathBuf, nunki::slot::RebuildError>,
    std::cell::Cell<bool>,
) {
    let called = std::cell::Cell::new(false);
    let got = nunki::slot::rebuild(project, slot, engine, |tree| {
        called.set(true);
        tree.to_path_buf()
    });
    (got, called)
}

/// A container up, backing `service`, with `mounts` — where each lands in
/// the container, and whether it is writable — as
/// [`nunki::engine::Engine::writers`] reports one.
fn up(id: &str, service: &str, mounts: &[(&str, bool)]) -> nunki::engine::Writer {
    nunki::engine::Writer {
        id: id.into(),
        service: service.into(),
        mounts: mounts
            .iter()
            .map(|(at, writable)| nunki::engine::Mounted {
                destination: PathBuf::from(at),
                writable: *writable,
            })
            .collect(),
    }
}

/// The mount a coder's or an integrator's agent holds: the slot's tree,
/// writable, where nunki mounts it in every container it lifts for a slot.
const WRITES: &[(&str, bool)] = &[(nunki::run::TREE_AT, true)];

/// The Compose project slot `one` of `project` lives in.
fn slot_one_project(project: &Project) -> String {
    nunki::compose::project_name(&project.session(), "one").unwrap()
}

/// A container of the slot that mounts its tree writable and is up refuses
/// the rebuild, whatever any run's log says: an agent, or a process one
/// left, writes the tree the host would read the versions in. The refusal
/// names the container, the slot and the mission whose run is recorded
/// there, says why and what to do — including the engine's own stop for
/// the container — and nothing is built. It was the engine that was asked,
/// about this slot's project.
#[test]
fn a_rebuild_refuses_while_a_container_that_writes_the_slots_tree_is_up() {
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    running(&project, "m1");
    let engine = std::sync::Arc::new(FakeEngine::default().with_writer(up(
        "cafe1234abcdef99",
        "agent",
        WRITES,
    )));

    let (got, called) = rebuilt(&project, Some("one"), engine.clone());
    let err = got.unwrap_err();
    assert!(
        matches!(&err, nunki::slot::RebuildError::Writing { slot, containers, .. }
            if slot == "one" && containers == &["cafe1234abcdef99".to_string()]),
        "{err}"
    );
    let said = err.to_string();
    assert!(said.contains("nothing was built"), "{said}");
    assert!(
        said.contains("agent (cafe1234abcd) of slot \"one\" is up"),
        "{said}"
    );
    assert!(said.contains("can write its tree"), "{said}");
    assert!(
        said.contains("while the rebuild reads the versions"),
        "{said}"
    );
    assert!(said.contains("Mission m1 has a run in this slot"), "{said}");
    assert!(said.contains("nunki mission stop m1 --now"), "{said}");
    assert!(
        said.contains("`fake-engine stop cafe1234abcdef99`"),
        "{said}"
    );
    assert!(!called.get(), "refused means nothing built");
    assert_eq!(
        *engine.calls.lock().unwrap(),
        [
            Call::Writers(slot_one_project(&project)),
            Call::Writers(nunki::probe::compose_project(&project.session(), "one").unwrap()),
        ]
    );
}

/// The case the security review found: the run's log holds its result, so
/// its state reads ended, and its container is still up with the tree
/// mounted writable — it outlives the run until the slot's next launch. The
/// rebuild refuses, and with no run recorded at all it still does: the
/// missions' state decides nothing, the engine does.
#[test]
fn a_rebuild_refuses_when_the_run_has_ended_but_its_container_is_still_up() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    running(&project, "m1");
    let log = dir.path().join("run.jsonl");
    std::fs::write(
        &log,
        "{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"result\":\"done\"}\n",
    )
    .unwrap();
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    let mut state = store.load("m1").unwrap();
    state.run.as_mut().unwrap().log = log;
    store.save(&state).unwrap();
    let leftover =
        || std::sync::Arc::new(FakeEngine::default().with_writer(up("cafe1234", "agent", WRITES)));

    let (got, called) = rebuilt(&project, Some("one"), leftover());
    assert!(
        matches!(got, Err(nunki::slot::RebuildError::Writing { .. })),
        "{got:?}"
    );
    assert!(!called.get());

    // The run concluded and forgotten: the container is still there.
    state.run = None;
    store.save(&state).unwrap();
    let (got, called) = rebuilt(&project, Some("one"), leftover());
    let said = got.unwrap_err().to_string();
    assert!(!said.contains("Mission m1"), "no run to stop: {said}");
    assert!(
        said.contains("taken down by the slot's next launch"),
        "{said}"
    );
    assert!(!called.get());
}

/// Whether a container can write the tree is read from where its mounts
/// land in the container, never from the host path the engine reports. The
/// tree's path, writable, refuses. The security agent as measured on
/// Docker 29.8.2 — the tree read-only, a named volume writable at
/// `/work/tree/target` — does not, nor does a writable mount anywhere else,
/// above the tree's path or below it: nunki mounts the tree there and
/// nowhere else.
#[test]
fn a_rebuild_decides_from_where_a_mount_lands_in_the_container() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    let asked = |mounts: &[(&str, bool)]| {
        let engine =
            std::sync::Arc::new(FakeEngine::default().with_writer(up("cafe1234", "", mounts)));
        rebuilt(&project, Some("one"), engine)
    };

    let (got, called) = asked(&[("/work/mission", false), ("/work/tree", true)]);
    let err = got.unwrap_err();
    assert!(
        err.to_string().contains("container cafe1234 of slot"),
        "{err}"
    );
    assert!(!called.get());

    for mounts in [
        &[("/work/tree", false), ("/work/tree/target", true)][..],
        &[("/work", true)][..],
        &[("/work/tree/src", true)][..],
        &[("/work/treehouse", true)][..],
    ] {
        let (got, called) = asked(mounts);
        assert_eq!(got.unwrap(), one.tree, "{mounts:?}");
        assert!(called.get(), "{mounts:?}");
    }
}

/// An engine that cannot say which containers are up is its own answer,
/// never "none": the rebuild says it could not tell, and why, and builds
/// nothing.
#[test]
fn a_rebuild_refuses_with_its_own_reason_when_the_engine_cannot_say() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    let engine = std::sync::Arc::new(
        FakeEngine::default().with_writers_unanswered("Cannot connect to the Docker daemon"),
    );

    let (got, called) = rebuilt(&project, Some("one"), engine);
    let err = got.unwrap_err();
    assert!(
        matches!(&err, nunki::slot::RebuildError::Unknown { slot, .. } if slot == "one"),
        "{err}"
    );
    let said = err.to_string();
    assert!(said.contains("nothing was built"), "{said}");
    assert!(said.contains("could not tell"), "{said}");
    assert!(
        said.contains("Cannot connect to the Docker daemon"),
        "{said}"
    );
    assert!(!called.get(), "refused means nothing built");
}

/// Nothing up, a container up that writes elsewhere — another slot's tree,
/// a named volume — or one that mounts this tree read-only only: the
/// rebuild builds from the slot's tree. A run recorded in the slot, live or
/// not, changes nothing when its container is down.
#[test]
fn a_rebuild_builds_when_no_container_up_can_write_the_tree() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    add(&project, "two").unwrap();

    let (got, called) = rebuilt(
        &project,
        Some("one"),
        std::sync::Arc::new(FakeEngine::default()),
    );
    assert_eq!(got.unwrap(), one.tree);
    assert!(called.get());

    running(&project, "m1");
    let two = nunki::compose::project_name(&project.session(), "two").unwrap();
    let elsewhere = std::sync::Arc::new(
        FakeEngine::default()
            // Slot two's agent: its own tree, in its own project.
            .with_writer_in(&two, up("aaaa", "agent", WRITES))
            .with_writer(up(
                "bbbb",
                "postgres",
                &[("/var/lib/postgresql/data", true)],
            ))
            // The security agent's: the tree mounted read-only.
            .with_writer(up("cccc", "agent", &[(nunki::run::TREE_AT, false)])),
    );
    let (got, called) = rebuilt(&project, Some("one"), elsewhere);
    assert_eq!(got.unwrap(), one.tree);
    assert!(called.get());
}

/// A mission's state that cannot be read decides nothing now: whether a
/// container can write the tree is the engine's answer. Nothing up builds;
/// a container up still refuses, without naming a mission it could not read.
#[test]
fn a_missions_unreadable_state_does_not_decide_a_rebuild() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    framed(&project, "m1");
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    std::fs::write(store.root().join("missions/m1.json"), "{ half a state").unwrap();

    let (got, called) = rebuilt(
        &project,
        Some("one"),
        std::sync::Arc::new(FakeEngine::default()),
    );
    assert_eq!(got.unwrap(), one.tree);
    assert!(called.get());

    let engine =
        std::sync::Arc::new(FakeEngine::default().with_writer(up("cafe1234", "agent", WRITES)));
    let (got, called) = rebuilt(&project, Some("one"), engine);
    let said = got.unwrap_err().to_string();
    assert!(!said.contains("Mission m1"), "{said}");
    assert!(!called.get());
}

/// Without `--slot`, the rebuild reads the owner's checkout, which no agent
/// writes: it builds from the repository, a container up anywhere or not,
/// and asks the engine nothing.
#[test]
fn a_rebuild_without_a_slot_builds_from_the_repository_as_before() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    running(&project, "m1");
    let engine =
        std::sync::Arc::new(FakeEngine::default().with_writer(up("cafe1234", "agent", WRITES)));

    let (got, called) = rebuilt(&project, None, engine.clone());
    assert_eq!(got.unwrap(), project.root);
    assert!(called.get());
    assert!(engine.calls.lock().unwrap().is_empty());
}

/// An unknown slot is refused as before, nothing is built, and the engine
/// is not asked.
#[test]
fn a_rebuild_of_a_slot_that_does_not_exist_builds_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let engine = std::sync::Arc::new(nunki::engine::fake::FakeEngine::default());
    let (got, called) = rebuilt(&project, Some("nope"), engine.clone());
    assert!(
        matches!(
            got,
            Err(nunki::slot::RebuildError::Slot(SlotError::Unknown(..)))
        ),
        "{got:?}"
    );
    assert!(!called.get());
    assert!(engine.calls.lock().unwrap().is_empty());
}

/// A run that has ended, its container down — exited or gone, so the engine
/// lists nothing up — lets the rebuild build. A container that is up is
/// refused whatever its run says: paused (it is listed up, and a human can
/// unpause it mid-read), or with its result in the log. The test this
/// replaces asserted a build in that last case, from the run's log alone;
/// that was the defect the first security round found.
#[test]
fn a_rebuild_builds_once_the_runs_container_is_down_and_never_while_it_is_up() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    running(&project, "m1");
    let log = dir.path().join("run.jsonl");
    std::fs::write(
        &log,
        "{\"type\":\"result\",\"subtype\":\"success\",\"is_error\":false,\"result\":\"done\"}\n",
    )
    .unwrap();
    let store = nunki::state::Store::open(&project.hq_root).unwrap();
    let mut state = store.load("m1").unwrap();
    state.run.as_mut().unwrap().log = log;
    store.save(&state).unwrap();

    // Down: nothing up.
    let (got, called) = rebuilt(
        &project,
        Some("one"),
        std::sync::Arc::new(FakeEngine::default()),
    );
    assert_eq!(got.unwrap(), one.tree);
    assert!(called.get());

    // Up — running or paused, the engine lists it alike — with the result
    // logged: refused.
    let (got, called) = rebuilt(
        &project,
        Some("one"),
        std::sync::Arc::new(FakeEngine::default().with_writer(up("cafe1234", "agent", WRITES))),
    );
    assert!(
        matches!(got, Err(nunki::slot::RebuildError::Writing { .. })),
        "{got:?}"
    );
    assert!(!called.get());
}

/// `nunki check --slot` lifts its probe in a Compose project of its own,
/// with the slot's tree mounted writable, and takes it down when it is
/// done. One cut short leaves it up: the rebuild asks about that project
/// too, and refuses on it. In any other project, the same container does
/// not count.
#[test]
fn a_rebuild_refuses_while_a_probe_of_the_slot_is_left_up() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    let probe = nunki::probe::compose_project(&project.session(), "one").unwrap();

    let engine = std::sync::Arc::new(
        FakeEngine::default().with_writer_in(&probe, up("cafe1234", "agent", WRITES)),
    );
    let (got, called) = rebuilt(&project, Some("one"), engine);
    assert!(
        matches!(got, Err(nunki::slot::RebuildError::Writing { .. })),
        "{got:?}"
    );
    assert!(!called.get());

    let engine = std::sync::Arc::new(
        FakeEngine::default().with_writer_in("someone-else", up("cafe1234", "agent", WRITES)),
    );
    let (got, called) = rebuilt(&project, Some("one"), engine);
    assert_eq!(got.unwrap(), one.tree);
    assert!(called.get());
}

/// The rebuild takes the slot's lock, the one `nunki verify` holds while it
/// launches runs unattended. Held by another verb, the rebuild refuses,
/// says who holds it, builds nothing and asks the engine nothing: between
/// one role's switch and the next role's lift the engine would answer
/// "nothing up" for a container about to come up with the tree writable.
/// Taken, it is held until the build has read the tree, then released.
#[test]
fn a_rebuild_takes_the_slots_lock_and_refuses_while_another_verb_holds_it() {
    use nunki::engine::fake::FakeEngine;
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    let locks = project.hq_root.join("locks");
    std::fs::create_dir_all(&locks).unwrap();

    let held = nunki::state::SlotLock::acquire(&locks, "one", "verify").unwrap();
    let engine = std::sync::Arc::new(FakeEngine::default());
    let (got, called) = rebuilt(&project, Some("one"), engine.clone());
    let err = got.unwrap_err();
    assert!(matches!(err, nunki::slot::RebuildError::Locked(_)), "{err}");
    let said = err.to_string();
    assert!(said.contains("nothing was built"), "{said}");
    assert!(said.contains("`nunki verify`"), "{said}");
    assert!(said.contains("once it has released the slot"), "{said}");
    assert!(!called.get());
    assert!(engine.calls.lock().unwrap().is_empty());
    drop(held);

    // Held through the build, released after it.
    let during = nunki::slot::rebuild(
        &project,
        Some("one"),
        std::sync::Arc::new(FakeEngine::default()),
        |tree| {
            assert_eq!(tree, one.tree);
            nunki::state::SlotLock::acquire(&locks, "one", "verify").map(|_| ())
        },
    )
    .unwrap();
    assert!(during.is_err(), "the slot was free during the build");
    nunki::state::SlotLock::acquire(&locks, "one", "verify").expect("released after");
}

/// The Docker adapter itself behind the rebuild, its command line answered
/// from a script: `ps` and `inspect` for the slot's project, then `ps` for
/// its probe project, which has nothing up.
fn docker_answering(inspect: &str) -> std::sync::Arc<dyn nunki::engine::Engine> {
    use std::os::unix::process::ExitStatusExt;
    struct Scripted(std::sync::Mutex<std::collections::VecDeque<String>>);
    impl nunki::engine::cli::Cli for Scripted {
        fn run(
            &self,
            _spec: &nunki::harness::spawn::CommandSpec,
        ) -> std::io::Result<std::process::Output> {
            let stdout = self.0.lock().unwrap().pop_front().unwrap_or_default();
            Ok(std::process::Output {
                status: std::process::ExitStatus::from_raw(0),
                stdout: stdout.into_bytes(),
                stderr: Vec::new(),
            })
        }
    }
    let id = inspect.split('\t').next().unwrap().to_string();
    let answers = vec![format!("{id}\n"), inspect.to_string(), String::new()];
    std::sync::Arc::new(nunki::engine::docker::Docker::new(
        nunki::engine::docker::Config {
            compose: vec!["docker".into(), "compose".into()],
            engine: "docker".into(),
            stop_timeout: 20,
        },
        Box::new(Scripted(std::sync::Mutex::new(answers.into()))),
    ))
}

/// From what the engine prints to what the rebuild decides, through the
/// real adapter. The security agent as measured on Docker 29.8.2 — tree
/// read-only, a volume writable inside it — lets it build. A coder's agent
/// whose bind Docker Desktop names under its own host prefix still holds
/// the tree writable where nunki mounted it, and refuses: the decision never
/// rests on that host path.
#[test]
fn a_rebuild_reads_the_engines_own_answer_by_where_the_tree_lands() {
    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let one = add(&project, "one").unwrap();
    let fixture =
        |name: &str| std::fs::read_to_string(format!("tests/fixtures/inspect/{name}")).unwrap();

    let (got, called) = rebuilt(
        &project,
        Some("one"),
        docker_answering(&fixture("security-agent-docker-29.8.2.txt")),
    );
    assert_eq!(got.unwrap(), one.tree);
    assert!(called.get());

    let (got, called) = rebuilt(
        &project,
        Some("one"),
        docker_answering(&fixture("coder-agent-docker-desktop-wsl.txt")),
    );
    let said = got.unwrap_err().to_string();
    assert!(
        said.contains("agent (8d2e4f6a0b1c) of slot \"one\" is up"),
        "{said}"
    );
    assert!(said.contains("`docker stop 8d2e4f6a0b1c"), "{said}");
    assert!(!called.get());
}

/// `slot reset` clears every per-mission volume of the slot, including those
/// of a mission whose folder and state are gone, which no name derived from
/// the HQ could find. It finds them by asking the engine for the slot's
/// Compose project, and removes only its own: never a volume of the
/// project's services, nor another slot's.
#[test]
fn resetting_clears_the_volumes_of_a_mission_whose_folder_and_state_are_gone() {
    use nunki::engine::fake::{Call, FakeEngine};
    use nunki::harness::Role;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    // No folder and no state for `gone`: removed by hand, both.
    assert!(!project.hq_root.join("missions/gone").exists());
    let forgotten = [
        nunki::run::harness_volume("one", "gone", "0123abcd4567", Role::Coder),
        nunki::run::harness_volume("one", "gone", "0123abcd4567", Role::Security),
        nunki::run::cache_volume(
            "one",
            "gone",
            "0123abcd4567",
            Role::Integrator,
            "/home/agent/.cargo/registry",
        ),
        nunki::run::writable_volume("one", "gone", "0123abcd4567", "target"),
        // The proof's copy and cache of that mission, and the copy every
        // nunki before the proof container kept per slot.
        nunki::run::proof_volume("one", "gone", "0123abcd4567"),
        nunki::run::proof_cache_volume(
            "one",
            "gone",
            "0123abcd4567",
            "/home/agent/.cargo/registry",
        ),
        nunki::exec::legacy_proof_volume("one"),
    ];
    let kept = [
        "dbdata".to_string(),
        nunki::run::harness_volume("two", "gone", "0123abcd4567", Role::Coder),
        nunki::run::proof_volume("two", "gone", "0123abcd4567"),
        "someone-elses-volume".to_string(),
    ];
    let mut engine = FakeEngine::default();
    for name in forgotten.iter().chain(kept.iter()) {
        engine = engine.with_volume(name);
    }

    let reset = nunki::slot::reset(&project, "one", &engine, false).unwrap();

    let mut removed = reset.volumes.clone();
    removed.sort();
    let mut expected = forgotten.to_vec();
    expected.sort();
    assert_eq!(removed, expected);
    let mut left = engine.volumes();
    left.sort();
    let mut kept = kept.to_vec();
    kept.sort();
    assert_eq!(left, kept);
    assert!(
        engine
            .calls
            .lock()
            .unwrap()
            .contains(&Call::ProjectVolumes(compose_project(&project))),
        "the engine was not asked for the slot's project"
    );
    let _ = slot;
}

/// On a real engine Compose prefixes the volumes it creates with the
/// project's name. A reset recognises the slot's own by the name the profile
/// declared, and removes them by the engine's name, the only one the engine
/// knows them by.
#[test]
fn resetting_removes_a_compose_volume_by_the_engines_name_and_knows_it_by_its_declared_one() {
    use nunki::harness::Role;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let slot = add(&project, "one").unwrap();
    let prefix = format!("{}_", compose_project(&project));
    let harness = nunki::run::harness_volume("one", "gone", "0123abcd4567", Role::Coder);
    let engine = nunki::engine::fake::FakeEngine::default()
        .with_compose_volume(&format!("{prefix}{harness}"), &harness)
        .with_compose_volume(&format!("{prefix}dbdata"), "dbdata")
        .with_compose_volume(
            &format!("{prefix}{}", nunki::exec::legacy_proof_volume("one")),
            &nunki::exec::legacy_proof_volume("one"),
        );

    let reset = nunki::slot::reset(&project, "one", &engine, false).unwrap();

    let mut removed = reset.volumes.clone();
    removed.sort();
    let mut expected = vec![
        format!("{prefix}{harness}"),
        format!("{prefix}{}", nunki::exec::legacy_proof_volume("one")),
    ];
    expected.sort();
    assert_eq!(removed, expected);
    assert_eq!(engine.volumes(), [format!("{prefix}dbdata")]);
    let _ = slot;
}

/// Where a slot was lifted is forgotten once nothing of it is left on that
/// engine: by a reset that removed everything, and by removing the slot.
/// Its next lift resolves the engine anew. A reset that left a volume
/// behind keeps the record: that volume is still on the engine it names.
#[test]
fn a_slot_reset_or_removed_forgets_which_engine_it_was_lifted_on() {
    use nunki::engine::fake::FakeEngine;

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    add(&project, "one").unwrap();
    let records = nunki::engine::routed::records(&project);
    let own = compose_project(&project);
    let check = nunki::probe::compose_project(&project.session(), "one").unwrap();
    let record = |at: &str| {
        std::fs::create_dir_all(&records).unwrap();
        for compose in [&own, &check] {
            std::fs::write(records.join(compose), format!("{at}\n")).unwrap();
        }
    };
    let recorded = || {
        [&own, &check]
            .iter()
            .filter(|c| records.join(c).exists())
            .count()
    };

    record("unix:///orbstack.sock");
    let held = FakeEngine::default().with_volume_held(&nunki::exec::legacy_proof_volume("one"));
    let reset = nunki::slot::reset(&project, "one", &held, false).unwrap();
    assert_eq!(reset.failed.len(), 1, "{:?}", reset.failed);
    assert_eq!(recorded(), 2);

    let reset = nunki::slot::reset(&project, "one", &FakeEngine::default(), false).unwrap();
    assert!(reset.failed.is_empty(), "{:?}", reset.failed);
    assert_eq!(recorded(), 0);

    record("unix:///orbstack.sock");
    rm(&project, "one", false).unwrap();
    assert_eq!(recorded(), 0);
}

/// An engine answering through an address that may not be pinned — a
/// `tcp://` `DOCKER_HOST` — lifts the slot where it points, as before this
/// mission, records nothing, and the launch is told why, once. A slot whose
/// engine is recorded is not said to be unpinned.
#[test]
fn a_slot_lifted_through_an_address_that_may_not_be_pinned_is_not_pinned_and_says_why() {
    use nunki::engine::fake::{Call, FakeEngine};

    let dir = tempfile::tempdir().unwrap();
    let project = repository(dir.path());
    let compose = compose_project(&project);
    let why = "the docker CLI answers through tcp://10.0.0.2:2376, from DOCKER_HOST";
    let machine = std::sync::Arc::new(FakeEngine::default().unpinned(why));
    let engine = nunki::engine::routed::for_project(&project, machine.clone());

    engine
        .up(std::path::Path::new("/nowhere/profile.yml"), &compose)
        .unwrap();
    assert_eq!(machine.calls(), [Call::Up(compose.clone())]);
    assert!(
        !nunki::engine::routed::records(&project)
            .join(&compose)
            .exists()
    );
    assert_eq!(
        nunki::engine::routed::unpinned(&project, &compose, engine.as_ref()).as_deref(),
        Some(why)
    );

    let records = nunki::engine::routed::records(&project);
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(
        records.join(&compose),
        "context:orbstack@unix:///orb.sock\n",
    )
    .unwrap();
    assert_eq!(
        nunki::engine::routed::unpinned(&project, &compose, engine.as_ref()),
        None
    );
    let pinnable = FakeEngine::default().answering_at("context:orbstack@unix:///orb.sock");
    assert_eq!(
        nunki::engine::routed::unpinned(&project, "nunki-other", &pinnable),
        None
    );
}
