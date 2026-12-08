//! The live proof of the proof container (SPEC 4.2, `nunki exec`; 4.4,
//! gate 7): what an agent writes, from its own container, never reaches a
//! proof.
//!
//! **Red on `dev`, green on this branch.** On `dev` the clean copy of `HEAD`
//! is mounted read-write in the agent's container, and every proof runs
//! there: a file the agent drops in the copy's build cache, or in the cargo
//! registry it sees, is read by the next `nunki exec`. On this branch the
//! copy and the proof's caches belong to the proof container alone, and the
//! proof sees neither file.
//!
//! **Self-contained on purpose.** It uses only what `dev` already has —
//! `run::plan`, `compose::generate`, `exec::run`, `gate::at_verification`,
//! `mutants::campaign` — and no helper of the suite that includes it, so the
//! same file compiles on `dev`, as its own test target, and goes red there:
//!
//! ```text
//! git worktree add /tmp/nunki-dev origin/dev
//! cp tests/live/proof.rs /tmp/nunki-dev/tests/proof_live.rs
//! cd /tmp/nunki-dev && cargo test --test proof_live -- --ignored --nocapture
//! ```
//!
//! On this branch it is part of `tests/exec.rs`, which the `containers` job
//! of CI plays:
//!
//! ```text
//! cargo test --test exec live_an_agent_writes_nothing_the_proof_reads -- --ignored --nocapture
//! ```
//!
//! It builds two images — the firewall from what the binary carries, and a
//! stand-in stack image (alpine and git, the directories a profile mounts)
//! — and lifts the profile `run::plan` writes for a coder. It skips, and
//! does not fail, on a machine with no container engine.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use nunki::engine::Engine;
use nunki::exec::{self, On};
use nunki::harness::Role;
use nunki::project::{Config, Project};
use nunki::slot::Slot;

const FIREWALL_IMAGE: &str = "nunki/firewall:prooflive";
const STACK_IMAGE: &str = "nunki/prooflive:test";
const SLOT: &str = "prooflive";
/// The cache the stand-in stack declares: where cargo keeps its registry in
/// the images nunki writes, and where every role's cache is mounted.
const CACHE: &str = "/home/agent/.cargo/registry";
const PLANTED: &str = "planted by the agent";

/// Whether this machine has an engine to lift a profile with: `docker`
/// answering, and its compose plugin. Without them the test skips.
fn an_engine_is_there() -> bool {
    let answers = |args: &[&str]| {
        Command::new("docker")
            .args(args)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    };
    answers(&["info"]) && answers(&["compose", "version"])
}

fn git(at: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args(["-c", "user.name=Proof Live", "-c", "user.email=proof@live"])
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

fn write(path: &Path, body: &str, executable: bool) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
    if executable {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn build(tag: &str, context: &Path) {
    let out = Command::new("docker")
        .args(["build", "-q", "-t", tag])
        .arg(context)
        .output()
        .expect("docker is on the path");
    assert!(
        out.status.success(),
        "building {tag} failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The firewall, from what the binary carries; and a stand-in stack image:
/// alpine with git, and the directories a profile mounts volumes on, owned
/// by the host's uid, which every container of a profile runs as.
fn build_images(dir: &Path) {
    let firewall = dir.join("firewall-context");
    std::fs::create_dir_all(&firewall).unwrap();
    nunki::firewall::materialise(&firewall).unwrap();
    build(FIREWALL_IMAGE, &firewall);

    // Owned by the host's uid, as the real images own their mount points
    // (measured on the Rust, Python and Next.js images): a fresh volume
    // takes its mount point's owner, and the refresh gives its owner back
    // the rights it needs (`chmod u+rwx /work/proof`), which only the owner
    // may. Made as root and opened to all, the volume was root's, and that
    // `chmod` failed as the host's uid (measured by the HQ on OrbStack).
    let (uid, gid) = nunki::image::host_ids();
    let stack = dir.join("stack-context");
    write(
        &stack.join("Dockerfile"),
        &format!(
            "FROM alpine:3.20\n\
             RUN apk add --no-cache git\n\
             RUN mkdir -p /work/tree /work/mission /work/proof /work/stack /run/nunki \
             /nunki {CACHE} && chown -R {uid}:{gid} /work /home/agent /nunki\n"
        ),
        false,
    );
    build(STACK_IMAGE, &stack);
}

/// A slot on a mission branch one commit ahead of `dev`, with the base
/// recorded the way the host records it, and its host mirror made — as
/// every slot nunki makes has one before a profile mounts it.
fn slot_at(dir: &Path) -> Slot {
    let tree = dir.join("slots").join(SLOT);
    std::fs::create_dir_all(&tree).unwrap();
    git(&tree, &["init", "-q", "-b", "dev"]);
    write(&tree.join(".gitignore"), "target/\n", false);
    write(
        &tree.join("src/lib.rs"),
        "pub fn one() -> u8 { 1 }\n",
        false,
    );
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "base"]);
    git(&tree, &["checkout", "-q", "-b", "mission/x"]);
    write(
        &tree.join("src/lib.rs"),
        "pub fn one() -> u8 { 2 }\n",
        false,
    );
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-q", "-m", "L1"]);
    // The human's repository, where `project()` says it is: what the host
    // records the base from, at a launch and for a campaign outside missions.
    let origin = dir.join("repo");
    git(
        tree.parent().unwrap(),
        &[
            "clone",
            "-q",
            "--bare",
            tree.to_str().unwrap(),
            origin.to_str().unwrap(),
        ],
    );
    nunki::git::SlotGit::open(&tree)
        .unwrap()
        .fetch_origin(&origin)
        .unwrap();
    Slot {
        name: SLOT.into(),
        tree,
    }
}

fn project(dir: &Path) -> Project {
    Project::at(
        dir.join("repo"),
        Config {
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
        dir.join("nunki"),
    )
}

/// The stand-in stack, in the project's home: a cache it declares outside
/// the tree, the build cache it declares in it (`target`, as the Rust stack
/// does), a battery, and a campaign that prints what nunki reads without the
/// tool — and a third survivor, `seen`, when the copy holds a file the last
/// mission's code left there.
fn stack(project: &Project) {
    let fragment = project.fragment("rust");
    write(
        &fragment.join(nunki::project::CACHES_FILE),
        &format!("{CACHE}\n"),
        false,
    );
    write(
        &fragment.join(nunki::project::WRITABLE_FILE),
        "target\n",
        false,
    );
    write(
        &fragment.join(nunki::gate::BATTERY),
        "#!/bin/sh\nset -eu\ngrep -q 'u8 { 2 }' src/lib.rs\n",
        true,
    );
    write(
        &fragment.join(nunki::mutants::SCRIPT),
        "#!/bin/sh\n\
         echo \"campaign $1 on $# path(s)\" >&2\n\
         sleep 2\n\
         echo '{\"id\":\"src/lib.rs:1\",\"file\":\"src/lib.rs\",\"line\":1,\
         \"description\":\"replace one with 0\"}'\n\
         echo '{\"id\":\"src/lib.rs:1b\",\"file\":\"src/lib.rs\",\"line\":1,\
         \"description\":\"replace one with 255\"}'\n\
         if [ -e target/left-by-mission ]; then\n\
         \x20 echo '{\"id\":\"seen\",\"file\":\"src/lib.rs\",\"line\":1,\
         \"description\":\"the last mission left a file in this copy\"}'\n\
         fi\n\
         echo '{\"campaign\":\"done\"}'\n",
        true,
    );
}

fn header() -> nunki::mission::Header {
    nunki::mission::Header {
        branch: "mission/x".into(),
        base: "dev".into(),
        lots: vec![nunki::mission::Lot {
            id: "L1".into(),
            title: "one".into(),
        }],
        integration: nunki::mission::Integration::None {
            reason: "no external service".into(),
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
    }
}

/// The profile taken down, its volumes with it, however the test ends.
struct Lifted {
    engine: Arc<dyn Engine>,
    file: PathBuf,
    project: String,
}

impl Drop for Lifted {
    fn drop(&mut self) {
        let _ = self.engine.down(&self.file, &self.project, true);
    }
}

/// Everything the live proof lifts, planned and not yet lifted: the project
/// with its stand-in stack, the slot, the mission's folder, and the coder's
/// profile as a launch plans it.
struct Setup {
    project: Project,
    slot: Slot,
    header: nunki::mission::Header,
    paths: nunki::mission::dir::Paths,
    plan: nunki::compose::Plan,
}

fn setup(dir: &Path) -> Setup {
    let project = project(dir);
    stack(&project);
    let slot = slot_at(dir);
    let header = header();
    let paths = nunki::mission::dir::Paths::of(&project.hq_root, "m1");
    std::fs::create_dir_all(&paths.dir).unwrap();
    for file in nunki::compose::any_agent_writable() {
        std::fs::write(paths.dir.join(file), "").unwrap();
    }

    // The coder's profile, as a launch writes it.
    let (uid, gid) = nunki::image::host_ids();
    let images = nunki::image::Images {
        agent: STACK_IMAGE.into(),
        firewall: FIREWALL_IMAGE.into(),
        prober: "unused".into(),
    };
    let mut plan = nunki::run::plan(
        &project,
        &slot,
        "rust",
        &images,
        &paths,
        &header,
        Role::Coder,
        "live0123abcd",
    )
    .unwrap();
    assert_eq!((plan.user.uid, plan.user.gid), (uid, gid));
    // No harness is started here; busybox's `sleep` takes seconds.
    plan.command = vec!["sleep".into(), "3600".into()];
    plan.start = None;
    Setup {
        project,
        slot,
        header,
        paths,
        plan,
    }
}

/// From the agent's container, write a file into `/work/proof` — into the
/// build cache, which a refresh keeps — and another into the cargo registry
/// the agent sees. Then `nunki exec` on the copy. On `dev` the proof reads
/// both: red. On this branch it reads neither, the agent's `/work/proof` is
/// not the copy, and the battery and a small campaign run in the proof
/// container and end as they do on `dev`.
#[test]
#[ignore = "builds two images and lifts containers; run by hand"]
fn live_an_agent_writes_nothing_the_proof_reads() {
    if !an_engine_is_there() {
        eprintln!("skipped: no container engine on this machine");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    build_images(dir.path());
    let Setup {
        project,
        slot,
        header,
        paths,
        plan,
    } = setup(dir.path());
    let engine: Arc<dyn Engine> = Arc::new(nunki::engine::docker::Docker::real());
    let file = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        nunki::compose::generate(&plan, engine.dialect()).unwrap(),
    )
    .unwrap();
    let compose_project = nunki::compose::project_name(&project.session(), &slot.name).unwrap();
    let _ = engine.down(&file, &compose_project, true);
    let _lifted = Lifted {
        engine: engine.clone(),
        file: file.clone(),
        project: compose_project.clone(),
    };
    engine.up(&file, &compose_project).unwrap();

    let proof = |script: &str| {
        exec::run(
            &project,
            &slot,
            engine.clone(),
            &["sh".to_string(), "-c".to_string(), script.to_string()],
            On::Proof,
        )
        .unwrap()
    };
    // In the agent's container, through `nunki exec --tree`: a proof stops
    // and removes that container, and `--tree` lifts it again.
    let agent = |script: &str| {
        exec::run(
            &project,
            &slot,
            engine.clone(),
            &["sh".to_string(), "-c".to_string(), script.to_string()],
            On::Tree,
        )
        .unwrap()
    };

    // A first proof makes the copy, and it is the commit's.
    let first = proof("cat src/lib.rs");
    assert!(first.ok(), "{first:?}");
    assert!(first.stdout.contains("u8 { 2 }"), "{first:?}");

    // The agent writes where it can. Its writes land, so what the proof
    // does not see below is not a write that failed.
    let planted = agent(&format!(
        "mkdir -p /work/proof/target {CACHE} && \
         echo '{PLANTED}' > /work/proof/target/planted && \
         echo '{PLANTED}' > {CACHE}/planted && \
         cat /work/proof/target/planted {CACHE}/planted"
    ));
    assert!(
        planted.ok(),
        "the agent could not write at all: {planted:?}"
    );
    assert_eq!(planted.stdout.matches(PLANTED).count(), 2, "{planted:?}");

    // The proof, after a refresh, sees neither: not in the copy's build
    // cache, which a refresh keeps, and not in the cargo registry.
    let in_copy = proof("cat target/planted");
    assert!(
        !in_copy.stdout.contains(PLANTED),
        "the proof read what the agent wrote into /work/proof: {in_copy:?}"
    );
    let in_cache = proof(&format!("cat {CACHE}/planted"));
    assert!(
        !in_cache.stdout.contains(PLANTED),
        "the proof read what the agent wrote into its cargo registry: {in_cache:?}"
    );
    // The agent's `/work/proof` is not the copy.
    let agents_copy = agent("test -e /work/proof/.git");
    assert!(
        !agents_copy.ok(),
        "the agent's container holds the copy of HEAD: {agents_copy:?}"
    );

    // A process the agent's run leaves behind, out of its process group and
    // its session: it shares the proof's loopback for as long as it lives.
    let left = agent("setsid sleep 600 > /dev/null 2>&1 < /dev/null & echo started");
    assert!(left.ok() && left.stdout.contains("started"), "{left:?}");
    assert!(
        engine
            .container_of(&file, &compose_project, nunki::compose::AGENT_SERVICE)
            .unwrap()
            .is_some()
    );

    // The battery runs on the copy and passes, as on `dev`.
    let head = git(&slot.tree, &["rev-parse", "HEAD"]);
    let journal = paths.dir.join("JOURNAL.md");
    std::fs::write(
        &journal,
        format!("# Journal\n\n## ÉTAT DE REPRISE\n\nHEAD is `{head}`.\n"),
    )
    .unwrap();
    let pr = paths.dir.join("PR.md");
    std::fs::write(&pr, "# What this changes\n").unwrap();
    let branches = vec!["main".to_string(), "dev".to_string()];
    let protected = nunki::project::ProtectedPaths::default();
    let report = nunki::gate::at_verification(
        &nunki::gate::Subject {
            role: Role::Coder,
            tree: &slot.tree,
            journal: &journal,
            pr: &pr,
            verdict: &paths.dir.join("VERDICT.json"),
            mission_dir: &paths.dir,
            header: &header,
            protected_branches: &branches,
            protected_paths: &protected,
            services_file: None,
            coder_head: None,
        },
        &nunki::gate::Verification {
            project: &project,
            slot: &slot,
            engine: engine.clone(),
            stack: "rust",
        },
    )
    .unwrap();
    let battery = report
        .outcomes
        .into_iter()
        .find(|o| o.gate == nunki::gate::Gate::Battery)
        .expect("the battery is played at verification")
        .decision;
    assert_eq!(battery, nunki::gate::Decision::Passed);
    // And the battery played with no process of the agent's run beside it:
    // its container, with everything in it, was removed first.
    assert_eq!(
        engine
            .container_of(&file, &compose_project, nunki::compose::AGENT_SERVICE)
            .unwrap(),
        None,
        "the agent's container, and what its run left running, outlived the battery"
    );

    // And a small campaign, launched, watched and read back.
    let go = || {
        nunki::mutants::campaign(
            &project,
            &slot,
            engine.clone(),
            &paths.dir,
            "rust",
            &nunki::mutants::Asked {
                base: "dev",
                budget_minutes: 45,
                replay: nunki::mutants::Replay::WhenChanged,
                rigor: nunki::mission::Rigor::Critical,
                threshold: 80,
                hardening: &[],
            },
        )
        .unwrap()
    };
    match go() {
        nunki::mutants::Progress::Started { .. } => {}
        other => panic!("expected a launch, got {other:?}"),
    }
    let mut finished = None;
    for _ in 0..120 {
        match go() {
            nunki::mutants::Progress::Running { .. } => {
                std::thread::sleep(std::time::Duration::from_millis(500))
            }
            other => {
                finished = Some(other);
                break;
            }
        }
    }
    match finished.expect("the campaign ended within a minute") {
        nunki::mutants::Progress::Finished { survivors, .. } => assert_eq!(survivors, 2),
        other => panic!("expected a finished campaign, got {other:?}"),
    }

    // The mission's code leaves a file in its copy's build cache, which a
    // refresh keeps for the mission. A campaign outside missions, on the
    // base's code, then runs in a copy of its own and never sees it: the
    // stand-in reports `seen` if it does.
    let left_by_mission = proof("mkdir -p target && echo mission > target/left-by-mission");
    assert!(left_by_mission.ok(), "{left_by_mission:?}");
    nunki::offmission::run(
        &project,
        &slot,
        engine.clone(),
        "rust",
        &nunki::offmission::Asked {
            base: "dev",
            form: nunki::offmission::Form::Whole,
            minutes: 720,
        },
    )
    .unwrap();
    let mut read = None;
    for _ in 0..120 {
        match nunki::mutants::read_back_off_mission(&project, &slot, engine.clone()).unwrap() {
            Some(nunki::mutants::Progress::Running { .. }) => {
                std::thread::sleep(std::time::Duration::from_millis(500))
            }
            other => {
                read = Some(other);
                break;
            }
        }
    }
    assert!(read.is_some(), "the campaign outside missions never ended");
    let owed: Vec<String> = nunki::offmission::read_debt(&project.hq_root)
        .unwrap()
        .owed
        .into_iter()
        .map(|o| o.survivor.id)
        .collect();
    assert!(
        owed.contains(&"src/lib.rs:1".to_string()),
        "the campaign outside missions measured nothing: {owed:?} ({read:?})"
    );
    assert!(
        !owed.contains(&"seen".to_string()),
        "the campaign outside missions ran in the last mission's copy: {owed:?}"
    );
}

/// The named volumes `service` mounts in `doc`, as (name, path in the
/// container); none for a service the profile does not hold.
fn named_volumes(doc: &nunki::yaml::Value, service: &str) -> Vec<(String, String)> {
    doc["services"][service]["volumes"]
        .as_sequence()
        .map(|mounts| {
            mounts
                .iter()
                .filter_map(|m| m.as_str()?.split_once(':'))
                .filter(|(name, _)| !name.starts_with('/'))
                .map(|(name, at)| (name.to_string(), at.to_string()))
                .collect()
        })
        .unwrap_or_default()
}

/// The profile the live proof lifts, read without lifting it: the same
/// verdict as the live test on a machine with no engine, red on `dev` and
/// green on this branch. The copy of `HEAD` is mounted by the proof
/// container and by no agent's; the proof keeps a cargo registry of its
/// own, which the agent — who has one at the same path — does not mount.
#[test]
fn the_profile_the_live_proof_lifts_keeps_the_copy_and_the_proofs_cache_from_the_agent() {
    let dir = tempfile::tempdir().unwrap();
    let setup = setup(dir.path());
    let engine = nunki::engine::fake::FakeEngine::default();
    let yaml = nunki::compose::generate(&setup.plan, engine.dialect()).unwrap();
    let doc: nunki::yaml::Value = nunki::yaml::from_str(&yaml).unwrap();
    let agent = named_volumes(&doc, nunki::compose::AGENT_SERVICE);
    let proof = named_volumes(&doc, "proof");

    assert!(
        proof.iter().any(|(_, at)| at == exec::PROOF_AT),
        "no proof container mounts the copy:\n{yaml}"
    );
    assert!(
        !agent.iter().any(|(_, at)| at == exec::PROOF_AT),
        "the agent's container mounts the copy:\n{yaml}"
    );
    // The agent has a registry of its own, so its absence below is measured.
    assert!(agent.iter().any(|(_, at)| at == CACHE), "{yaml}");
    let (cache, _) = proof
        .iter()
        .find(|(_, at)| at == CACHE)
        .unwrap_or_else(|| panic!("the proof keeps no registry of its own:\n{yaml}"));
    assert!(
        !agent.iter().any(|(name, _)| name == cache),
        "the agent mounts the proof's registry {cache}:\n{yaml}"
    );
    assert!(
        !doc["services"]["proof"]["volumes"]
            .as_sequence()
            .into_iter()
            .flatten()
            .filter_map(|m| m.as_str())
            .any(|m| m.split(':').nth(1) == Some(nunki::run::TREE_AT)),
        "the proof container mounts the agent's tree:\n{yaml}"
    );
}
