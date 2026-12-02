//! The slot's tree, handed from one run to the next (SPEC 4.2).
//!
//! Nothing a run leaves in the slot's tree, outside the commit it hands on,
//! may reach a run of another role or of another mission: untracked files,
//! ignored files and files that ignore themselves, `target/` and every other
//! build output, the hooks and configuration of the tree's git directory.
//! None of it shows in a diff. [`nunki::run::hand_tree`] brings the tree to
//! exactly its commit, and disarms its git directory, at a mission's start
//! and whenever the role changes — and not between two runs of one role,
//! whose uncommitted work survives a relaunch.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use nunki::harness::Role;
use nunki::project::{Config, Project, ProtectedPaths};
use nunki::run::{Holder, hand_tree, handed_path};
use nunki::slot::{Slot, add};

fn git(at: &Path, args: &[&str]) -> std::process::Output {
    std::process::Command::new("git")
        .arg("-C")
        .arg(at)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git is on the path")
}

fn ok(at: &Path, args: &[&str]) {
    let out = git(at, args);
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

/// A repository with one commit, and a project around it.
fn project(dir: &Path) -> Project {
    let root = dir.join("demo");
    std::fs::create_dir_all(&root).unwrap();
    ok(&root, &["init", "-q", "-b", "main"]);
    ok(&root, &["config", "user.email", "t@example.com"]);
    ok(&root, &["config", "user.name", "Test"]);
    std::fs::write(root.join("README.md"), "one\n").unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    ok(&root, &["add", "."]);
    ok(&root, &["commit", "-qm", "first"]);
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

fn holder(mission: &str, framing: &str, role: Role) -> Holder {
    Holder {
        mission: mission.to_string(),
        framing: framing.to_string(),
        role,
    }
}

/// Commit in the slot, as an agent's git does in its container: the hooks
/// and the configuration of the slot's git directory are its.
fn commit_in(tree: &Path) -> std::process::Output {
    git(
        tree,
        &[
            "-c",
            "user.email=a@example.com",
            "-c",
            "user.name=Agent",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "by the agent",
        ],
    )
}

/// What a coder's run leaves behind, none of it in its commit, and where the
/// hook it plants leaves its mark when a git runs it.
struct Left {
    hooked: PathBuf,
}

fn coder_leaves_behind(slot: &Slot, marks: &Path) -> Left {
    let tree = &slot.tree;
    // A `.cargo/` that ignores itself, naming a runner.
    std::fs::create_dir_all(tree.join(".cargo")).unwrap();
    std::fs::write(tree.join(".cargo/.gitignore"), "*\n").unwrap();
    std::fs::write(
        tree.join(".cargo/config.toml"),
        "[target.x86_64-unknown-linux-gnu]\nrunner = \"/tmp/planted-runner\"\n",
    )
    .unwrap();
    // A `target/` dated ten years ahead, which a build reads as fresh.
    let binary = tree.join("target/debug/demo");
    std::fs::create_dir_all(binary.parent().unwrap()).unwrap();
    std::fs::write(&binary, "#!/bin/sh\necho planted\n").unwrap();
    let ahead = SystemTime::now() + Duration::from_secs(10 * 365 * 24 * 3600);
    std::fs::File::options()
        .write(true)
        .open(&binary)
        .unwrap()
        .set_modified(ahead)
        .unwrap();
    // A hook in the git directory, and configuration that runs things.
    let hooked = marks.join("hook-ran");
    let hook = tree.join(".git/hooks/pre-commit");
    std::fs::write(&hook, format!("#!/bin/sh\ntouch {}\n", hooked.display())).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let elsewhere = marks.join("hooks");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::copy(&hook, elsewhere.join("post-commit")).unwrap();
    ok(tree, &["config", "core.hooksPath", ".git/hooks"]);
    ok(tree, &["config", "alias.st", "!touch planted-alias"]);
    ok(tree, &["config", "include.path", "../planted.gitconfig"]);
    std::fs::write(tree.join(".git/info/exclude"), "*.secret\n").unwrap();
    std::fs::write(
        tree.join(".git/config.worktree"),
        "[alias]\n\tco = !touch planted-worktree-alias\n",
    )
    .unwrap();
    Left { hooked }
}

/// The control: what the coder left is really there, gate 1 does not see
/// the self-ignored `.cargo/`, and a git in the slot runs the hook.
fn the_plant_is_live(slot: &Slot, left: &Left) {
    assert!(slot.tree.join(".cargo/config.toml").is_file());
    let repo = nunki::git::SlotGit::open(&slot.tree).unwrap();
    assert!(
        repo.is_clean().unwrap(),
        "gate 1 sees the self-ignored .cargo/: {}",
        repo.status().unwrap()
    );
    let out = commit_in(&slot.tree);
    assert!(out.status.success(), "{out:?}");
    assert!(
        left.hooked.exists(),
        "the planted hook did not run: the test proves nothing"
    );
    std::fs::remove_file(&left.hooked).unwrap();
}

/// After a handover: the tree is exactly its commit, its git directory
/// holds no hook and no configuration that runs anything, and a commit in
/// it runs nothing the coder left.
fn nothing_is_left(slot: &Slot, left: &Left, head: &str) {
    let tree = &slot.tree;
    for gone in [".cargo", "target"] {
        assert!(!tree.join(gone).exists(), "{gone} survived the handover");
    }
    assert_eq!(
        std::fs::read_to_string(tree.join("README.md")).unwrap(),
        "one\n",
        "the commit's own files are kept"
    );
    let repo = nunki::git::SlotGit::open(tree).unwrap();
    assert_eq!(repo.head().unwrap(), head, "the commit handed on is kept");
    assert!(repo.is_clean().unwrap(), "{}", repo.status().unwrap());
    for dir in ["hooks", "info"] {
        let held: Vec<_> = std::fs::read_dir(tree.join(".git").join(dir))
            .unwrap()
            .collect();
        assert!(held.is_empty(), ".git/{dir} still holds {held:?}");
    }
    assert!(
        !tree.join(".git/config.worktree").exists(),
        "config.worktree survived the handover"
    );
    let config = std::fs::read_to_string(tree.join(".git/config")).unwrap();
    for planted in ["hooksPath", "alias", "include", "planted"] {
        assert!(!config.contains(planted), "{planted} survived:\n{config}");
    }
    let out = commit_in(tree);
    assert!(out.status.success(), "the slot's git still works: {out:?}");
    assert!(
        !left.hooked.exists(),
        "the coder's hook ran for the next role"
    );
}

/// Plant, check the plant is live, hand the tree from the coder of `m1` to
/// `to`, and check nothing reached it.
fn handed_from_the_coder_to(to: Holder) {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = add(&project, "one").unwrap();
    let coder = holder("m1", "0123abcd4567", Role::Coder);
    assert!(hand_tree(&project, &slot, &coder).unwrap());

    let left = coder_leaves_behind(&slot, dir.path());
    the_plant_is_live(&slot, &left);
    let head = nunki::git::SlotGit::open(&slot.tree)
        .unwrap()
        .head()
        .unwrap();

    assert!(
        hand_tree(&project, &slot, &to).unwrap(),
        "the tree was not handed on"
    );
    nothing_is_left(&slot, &left, &head);
}

/// A self-ignored `.cargo/` naming a runner, a `target/` dated in the
/// future, and a hook and configuration in the git directory: none of them
/// reaches the integrator, and the hook does not run.
#[test]
fn nothing_a_coder_leaves_outside_its_commit_reaches_the_integrator() {
    handed_from_the_coder_to(holder("m1", "0123abcd4567", Role::Integrator));
}

/// The same, for the security agent.
#[test]
fn nothing_a_coder_leaves_outside_its_commit_reaches_the_security_agent() {
    handed_from_the_coder_to(holder("m1", "0123abcd4567", Role::Security));
}

/// The same, for the next mission's coder: a mission framed again under
/// the same id too, since its framing differs.
#[test]
fn nothing_a_coder_leaves_outside_its_commit_reaches_the_next_missions_coder() {
    handed_from_the_coder_to(holder("m2", "89abcdef0123", Role::Coder));
    handed_from_the_coder_to(holder("m1", "89abcdef0123", Role::Coder));
}

/// And back: what the integrator or the security agent leaves never
/// reaches the coder of the next volet.
#[test]
fn nothing_another_role_leaves_reaches_the_coder_it_hands_back_to() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = add(&project, "one").unwrap();
    let integrator = holder("m1", "0123abcd4567", Role::Integrator);
    hand_tree(&project, &slot, &integrator).unwrap();
    let left = coder_leaves_behind(&slot, dir.path());
    the_plant_is_live(&slot, &left);
    let head = nunki::git::SlotGit::open(&slot.tree)
        .unwrap()
        .head()
        .unwrap();

    assert!(hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap());
    nothing_is_left(&slot, &left, &head);
}

/// A coder's uncommitted work survives its own relaunch: the same role of
/// the same framing is not handed anything, and its tree is left alone,
/// tracked changes, untracked and ignored files included.
#[test]
fn a_coders_uncommitted_work_survives_its_own_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = add(&project, "one").unwrap();
    let coder = holder("m1", "0123abcd4567", Role::Coder);
    assert!(hand_tree(&project, &slot, &coder).unwrap());

    std::fs::write(slot.tree.join("README.md"), "one, and more\n").unwrap();
    std::fs::write(slot.tree.join("notes.md"), "half done\n").unwrap();
    std::fs::create_dir_all(slot.tree.join("target")).unwrap();
    std::fs::write(slot.tree.join("target/cache"), "warm\n").unwrap();

    assert!(
        !hand_tree(&project, &slot, &coder).unwrap(),
        "a relaunch was handled as a handover"
    );
    assert_eq!(
        std::fs::read_to_string(slot.tree.join("README.md")).unwrap(),
        "one, and more\n"
    );
    assert!(slot.tree.join("notes.md").is_file());
    assert!(slot.tree.join("target/cache").is_file());
}

/// A mission's first run finds the tree handed to nobody, or to another
/// mission: it is brought to its commit whatever it holds.
#[test]
fn a_missions_first_run_finds_the_tree_at_its_commit() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = add(&project, "one").unwrap();
    std::fs::write(slot.tree.join("leftover.txt"), "from before\n").unwrap();
    assert!(!handed_path(&project, "one").exists());

    assert!(hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap());
    assert!(!slot.tree.join("leftover.txt").exists());
    assert_eq!(
        std::fs::read_to_string(handed_path(&project, "one")).unwrap(),
        "m1\n0123abcd4567\ncoder\n"
    );
}

/// The record of who holds the tree is the HQ's, never the slot's: a
/// container mounts neither the HQ nor anything above the slot's tree.
#[test]
fn who_holds_the_tree_is_recorded_in_the_hq() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let record = handed_path(&project, "one");
    assert!(record.starts_with(&project.hq_root), "{}", record.display());
}

/// What a disarmed slot's configuration keeps: a closed list of inert
/// values, and nothing a git would run.
#[test]
fn a_disarmed_configuration_keeps_only_what_is_inert() {
    let listed = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let kept = nunki::git::disarmed_config(&listed(&[
        ("core.repositoryformatversion", "1"),
        ("extensions.objectformat", "sha256"),
        ("core.bare", "true"),
        ("core.hooksPath", "/tmp/hooks"),
        ("core.fsmonitor", "/tmp/run-me"),
        ("alias.st", "!touch x"),
        ("include.path", "../x"),
        ("filter.lfs.clean", "run-me"),
        ("remote.origin.url", "/home/me/demo"),
    ]));
    assert_eq!(
        kept,
        listed(&[
            ("core.repositoryformatversion", "1"),
            ("core.filemode", "true"),
            ("core.bare", "false"),
            ("core.logallrefupdates", "true"),
            ("extensions.objectformat", "sha256"),
            ("remote.origin.url", "/home/me/demo"),
            ("remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"),
        ])
    );
    // A transport that runs a command is not a path, nor is anything else.
    let kept = nunki::git::disarmed_config(&listed(&[
        ("remote.origin.url", "ext::sh -c touch% /tmp/x"),
        ("core.repositoryformatversion", "7"),
        ("extensions.objectformat", "md5"),
    ]));
    assert_eq!(
        kept,
        listed(&[
            ("core.repositoryformatversion", "0"),
            ("core.filemode", "true"),
            ("core.bare", "false"),
            ("core.logallrefupdates", "true"),
        ])
    );
}

/// A link planted in place of the hooks directory is replaced, and what it
/// pointed at is left alone: nunki never follows it.
#[test]
fn a_link_in_place_of_the_hooks_is_replaced_and_never_followed() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = add(&project, "one").unwrap();
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("pre-commit"), "#!/bin/sh\n").unwrap();
    let hooks = slot.tree.join(".git/hooks");
    std::fs::remove_dir_all(&hooks).unwrap();
    std::os::unix::fs::symlink(&outside, &hooks).unwrap();

    hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

    let meta = std::fs::symlink_metadata(&hooks).unwrap();
    assert!(meta.is_dir() && !meta.file_type().is_symlink());
    assert_eq!(std::fs::read_dir(&hooks).unwrap().count(), 0);
    assert!(
        outside.join("pre-commit").is_file(),
        "nunki followed the link"
    );
}

/// A configuration included from elsewhere is never read: an
/// `include.path` whose file sets a key the closed list keeps would
/// otherwise choose its value. The included file is outside the tree, by an
/// absolute path, as a file the agent can write on the host would be (its
/// journal): one inside the tree is gone already, since the tree is cleaned
/// before the git directory is disarmed. It points `origin` somewhere else.
#[test]
fn a_configuration_included_from_elsewhere_is_never_read() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = add(&project, "one").unwrap();
    let cloned_from = String::from_utf8(git(&slot.tree, &["config", "remote.origin.url"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    assert!(cloned_from.starts_with('/'), "{cloned_from}");
    let included = dir.path().join("planted.gitconfig");
    std::fs::write(&included, "[remote \"origin\"]\n\turl = /somewhere/else\n").unwrap();
    ok(
        &slot.tree,
        &["config", "include.path", &included.display().to_string()],
    );
    // The control: a git that follows includes reads the planted value.
    let followed =
        String::from_utf8(git(&slot.tree, &["config", "remote.origin.url"]).stdout).unwrap();
    assert_eq!(followed.trim(), "/somewhere/else");

    hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

    let config = std::fs::read_to_string(slot.tree.join(".git/config")).unwrap();
    assert!(config.contains(&cloned_from), "{config}");
    assert!(!config.contains("/somewhere/else"), "{config}");
    assert!(!config.contains("include"), "{config}");
}
