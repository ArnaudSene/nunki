//! The slot's tree, handed from one run to the next (SPEC 4.2).
//!
//! Nothing a run leaves in the slot's tree, outside the commit it hands on,
//! may reach a run of another role or of another mission: untracked files,
//! ignored files and files that ignore themselves, `target/` and every other
//! build output, the hooks and configuration of the tree's git directory.
//! None of it shows in a diff. [`nunki::run::hand_tree`] rebuilds the tree's
//! git directory from the mirror, holding only the mission's branch at the
//! commit handed on and the base's tip as nunki fetched it, and brings the
//! tree to exactly that commit, at a mission's start and whenever the role
//! changes — and not between two runs of one role, whose uncommitted work
//! and operations in progress survive a relaunch.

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
    std::fs::write(root.join("a.txt"), "a\n").unwrap();
    std::fs::write(root.join("b.txt"), "b\n").unwrap();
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
        branch: BRANCH.to_string(),
        base: BASE.to_string(),
    }
}

/// The mission's branch, and its base.
const BRANCH: &str = "feat/x";
const BASE: &str = "main";

/// A slot on the mission's branch, made from the base as a mission's start
/// makes it ([`nunki::run::branch`]): `origin/main` is what nunki fetched.
fn mission_slot(project: &Project) -> Slot {
    let slot = add(project, "one").unwrap();
    nunki::run::branch(&slot, &project.root, BRANCH, BASE).unwrap();
    slot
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
    std::fs::create_dir_all(tree.join(".git/hooks")).unwrap();
    std::fs::create_dir_all(tree.join(".git/info")).unwrap();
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
    the_git_directory_holds_the_closed_list(tree);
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
    let slot = mission_slot(&project);
    let coder = holder("m1", "0123abcd4567", Role::Coder);
    assert!(hand_tree(&project, &slot, &coder).unwrap() == Some(Vec::new()));

    let left = coder_leaves_behind(&slot, dir.path());
    the_plant_is_live(&slot, &left);
    let head = nunki::git::SlotGit::open(&slot.tree)
        .unwrap()
        .head()
        .unwrap();

    assert!(
        hand_tree(&project, &slot, &to).unwrap() == Some(Vec::new()),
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
    let slot = mission_slot(&project);
    let integrator = holder("m1", "0123abcd4567", Role::Integrator);
    hand_tree(&project, &slot, &integrator).unwrap();
    let left = coder_leaves_behind(&slot, dir.path());
    the_plant_is_live(&slot, &left);
    let head = nunki::git::SlotGit::open(&slot.tree)
        .unwrap()
        .head()
        .unwrap();

    assert!(
        hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap()
            == Some(Vec::new())
    );
    nothing_is_left(&slot, &left, &head);
}

/// A coder's uncommitted work survives its own relaunch: the same role of
/// the same framing is not handed anything, and its tree is left alone,
/// tracked changes, untracked and ignored files included.
#[test]
fn a_coders_uncommitted_work_survives_its_own_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let coder = holder("m1", "0123abcd4567", Role::Coder);
    assert!(hand_tree(&project, &slot, &coder).unwrap() == Some(Vec::new()));

    std::fs::write(slot.tree.join("README.md"), "one, and more\n").unwrap();
    std::fs::write(slot.tree.join("notes.md"), "half done\n").unwrap();
    std::fs::create_dir_all(slot.tree.join("target")).unwrap();
    std::fs::write(slot.tree.join("target/cache"), "warm\n").unwrap();

    assert!(
        hand_tree(&project, &slot, &coder).unwrap().is_none(),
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
    let slot = mission_slot(&project);
    std::fs::write(slot.tree.join("leftover.txt"), "from before\n").unwrap();
    assert!(!handed_path(&project, "one").exists());

    assert!(
        hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap()
            == Some(Vec::new())
    );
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

/// A rebuilt slot's configuration is nunki's alone: a closed list, whose
/// values come from the mirror's object format, the filesystem's booleans as
/// the mirror's configuration says them, and the origin as the caller names
/// it. Nothing is taken from the slot's.
#[test]
fn a_handed_configuration_is_nunkis_alone() {
    use nunki::git::{Facts, handed_config};
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    let origin = Path::new("/home/me/demo");
    assert_eq!(
        handed_config("sha1", &Facts::default(), origin),
        pairs(&[
            ("core.repositoryformatversion", "0"),
            ("core.filemode", "true"),
            ("core.bare", "false"),
            ("core.logallrefupdates", "true"),
            ("remote.origin.url", "/home/me/demo"),
            ("remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"),
        ])
    );
    // A case-insensitive, decomposing filesystem without executable bits,
    // in sha256: each fact said as a boolean, the format as git needs it.
    let facts = Facts {
        filemode: Some(false),
        ignorecase: Some(true),
        precomposeunicode: Some(true),
    };
    assert_eq!(
        handed_config("sha256", &facts, origin),
        pairs(&[
            ("core.repositoryformatversion", "1"),
            ("core.filemode", "false"),
            ("core.bare", "false"),
            ("core.logallrefupdates", "true"),
            ("core.ignorecase", "true"),
            ("core.precomposeunicode", "true"),
            ("extensions.objectformat", "sha256"),
            ("remote.origin.url", "/home/me/demo"),
            ("remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"),
        ])
    );
}

/// A link planted in place of the hooks directory is gone with the rest of
/// the old git directory, and what it pointed at is left alone: nunki never
/// follows it.
#[test]
fn a_link_in_place_of_the_hooks_is_dropped_and_never_followed() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("pre-commit"), "#!/bin/sh\n").unwrap();
    let hooks = slot.tree.join(".git/hooks");
    std::fs::remove_dir_all(&hooks).unwrap();
    std::os::unix::fs::symlink(&outside, &hooks).unwrap();

    hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

    assert!(
        std::fs::symlink_metadata(&hooks).is_err(),
        "the hooks survived"
    );
    assert!(
        outside.join("pre-commit").is_file(),
        "nunki followed the link"
    );
}

/// A configuration included from elsewhere is never read. An
/// `include.path` whose file sets `remote.origin.url` would choose the
/// origin if anything read the slot's configuration; nothing does, since a
/// handover writes the configuration from nunki's own facts
/// ([`nunki::git::handed_config`]). The included file is outside the tree,
/// by an absolute path, as a file the agent can write on the host would be
/// (its journal), and it points `origin` somewhere else.
#[test]
fn a_configuration_included_from_elsewhere_is_never_read() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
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

/// A git run the way an agent runs it in its container: the slot's own git
/// directory, replacement objects honoured, and no configuration but the
/// repository's, so that a developer's own neither hides a plant nor
/// enables one.
fn agent_git(tree: &Path, args: &[&str]) -> std::process::Output {
    let mut git = std::process::Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            git.env_remove(key);
        }
    }
    git.arg("-C")
        .arg(tree)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("LC_ALL", "C")
        .output()
        .expect("git is on the path")
}

/// What the agent's git prints, the command having succeeded.
fn agent_says(tree: &Path, args: &[&str]) -> String {
    let out = agent_git(tree, args);
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The names under `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The slot's git directory holds the closed list a handover writes, and
/// nothing else: `HEAD`, `config`, the index, one pack, the mission's
/// branch and the base's remote-tracking ref.
fn the_git_directory_holds_the_closed_list(tree: &Path) {
    let gitdir = tree.join(".git");
    assert_eq!(
        names(&gitdir),
        ["HEAD", "config", "index", "objects", "refs"],
        "the git directory holds more than the closed list"
    );
    assert_eq!(names(&gitdir.join("objects")), ["info", "pack"]);
    assert!(names(&gitdir.join("objects/info")).is_empty());
    for name in names(&gitdir.join("objects/pack")) {
        assert!(
            name.starts_with("pack-")
                && (name.ends_with(".pack") || name.ends_with(".idx") || name.ends_with(".rev")),
            "objects/pack holds {name}"
        );
    }
    assert!(names(&gitdir.join("refs/tags")).is_empty());
    let refs = agent_says(tree, &["for-each-ref", "--format=%(refname)"]);
    let mut listed: Vec<&str> = refs.lines().collect();
    listed.sort();
    let mut expected = vec![format!("refs/heads/{BRANCH}")];
    if tree.join(".git/refs/remotes").exists() {
        expected.push(format!("refs/remotes/origin/{BASE}"));
    }
    expected.sort();
    assert_eq!(listed, expected);
}

/// What a coder's run leaves in the slot's git directory, none of it in its
/// commit, and the commits the checks are made against.
struct Planted {
    /// The commit the coder handed on, on the mission's branch.
    handed: String,
    /// The base's tip, as `fetch_origin` fetched it.
    base: String,
    /// Where the planted rebase's `exec`, and the module's `fsmonitor`,
    /// leave their marks if a git ever runs them.
    marks: Vec<PathBuf>,
}

fn hash(tree: &Path, content: &str) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(tree)
        .args(["hash-object", "-w", "--stdin"])
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(content.as_bytes())?;
            child.wait_with_output()
        })
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn loose(tree: &Path, id: &str) -> PathBuf {
    tree.join(".git/objects").join(&id[..2]).join(&id[2..])
}

/// The HQ's plants, after a coder's commit on the mission's branch, each
/// checked live with the agent's git before the handover:
///
/// - A, a replacement ref for `a.txt`'s blob, loose; and another for
///   `b.txt`'s, in `packed-refs`;
/// - a base blob's loose object, `README.md`'s, rewritten in place;
/// - a note on `HEAD`;
/// - D, a rebase left in progress whose todo holds an `exec`;
/// - B, a `MERGE_HEAD` naming another commit;
/// - C, a `modules/x/config` setting `core.fsmonitor`;
/// - a tag, a `shallow`, a `worktrees/` entry, another branch;
/// - `refs/remotes/origin/<base>` moved to another commit;
/// - `HEAD` pointing at that other branch.
fn coder_leaves_in_the_git_directory(slot: &Slot, marks_at: &Path) -> Planted {
    let tree = &slot.tree;
    std::fs::write(tree.join("work.txt"), "the coder's work\n").unwrap();
    ok(tree, &["add", "work.txt"]);
    let out = git(
        tree,
        &[
            "-c",
            "user.email=a@example.com",
            "-c",
            "user.name=Agent",
            "commit",
            "-qm",
            "the lot",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let handed = agent_says(tree, &["rev-parse", "HEAD"]).trim().to_string();
    let base = agent_says(tree, &["rev-parse", &format!("refs/remotes/origin/{BASE}")])
        .trim()
        .to_string();

    // A, packed first, then loose.
    let blob_b = agent_says(tree, &["rev-parse", "HEAD:b.txt"])
        .trim()
        .to_string();
    let fake_b = hash(tree, "PLANTED-B\n");
    ok(tree, &["replace", "-f", &blob_b, &fake_b]);
    ok(tree, &["pack-refs", "--all"]);
    let blob_a = agent_says(tree, &["rev-parse", "HEAD:a.txt"])
        .trim()
        .to_string();
    let fake_a = hash(tree, "PLANTED-A\n");
    ok(tree, &["replace", "-f", &blob_a, &fake_a]);
    assert!(tree.join(format!(".git/refs/replace/{blob_a}")).is_file());
    assert!(
        std::fs::read_to_string(tree.join(".git/packed-refs"))
            .unwrap()
            .contains(&format!("refs/replace/{blob_b}")),
        "the second replacement ref is not packed"
    );

    // A base blob, rewritten in place under its own id. After a handover
    // every object is in one pack, which git reads before a loose copy of
    // the same id (measured, git 2.39.5): a run that would lie through an
    // object unpacks them all first, then rewrites one.
    let packs = marks_at.join("packs");
    std::fs::create_dir_all(&packs).unwrap();
    for name in names(&tree.join(".git/objects/pack")) {
        std::fs::rename(
            tree.join(".git/objects/pack").join(&name),
            packs.join(&name),
        )
        .unwrap();
    }
    for name in names(&packs) {
        if name.ends_with(".pack") {
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(tree)
                .arg("unpack-objects")
                .stdin(std::fs::File::open(packs.join(&name)).unwrap())
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
        }
    }
    // A base blob, rewritten in place under its own id.
    let readme = agent_says(tree, &["rev-parse", "HEAD:README.md"])
        .trim()
        .to_string();
    let target = loose(tree, &readme);
    assert!(
        target.is_file(),
        "README.md's blob is not loose in the slot"
    );
    let lie = hash(tree, "LIED\n");
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    std::fs::copy(loose(tree, &lie), &target).unwrap();

    // A note.
    ok(
        tree,
        &[
            "-c",
            "user.email=a@example.com",
            "-c",
            "user.name=Agent",
            "notes",
            "add",
            "-m",
            "PLANTED-NOTE",
            "HEAD",
        ],
    );

    // D, a rebase in progress whose todo runs a command.
    let rebased = marks_at.join("rebase-exec-ran");
    let rebase = tree.join(".git/rebase-merge");
    std::fs::create_dir_all(&rebase).unwrap();
    for (file, text) in [
        ("head-name", format!("refs/heads/{BRANCH}\n")),
        ("onto", format!("{base}\n")),
        ("orig-head", format!("{handed}\n")),
        ("interactive", String::new()),
        (
            "git-rebase-todo",
            format!("exec touch {}\n", rebased.display()),
        ),
    ] {
        std::fs::write(rebase.join(file), text).unwrap();
    }
    // B, a merge in progress with another commit.
    std::fs::write(tree.join(".git/MERGE_HEAD"), format!("{base}\n")).unwrap();
    std::fs::write(tree.join(".git/MERGE_MSG"), "Merge\n").unwrap();
    // C, a module's configuration that runs a command.
    let monitored = marks_at.join("fsmonitor-ran");
    std::fs::create_dir_all(tree.join(".git/modules/x")).unwrap();
    std::fs::write(
        tree.join(".git/modules/x/config"),
        format!("[core]\n\tfsmonitor = touch {}\n", monitored.display()),
    )
    .unwrap();
    // A tag, a shallow boundary, a worktree, another branch.
    ok(tree, &["tag", "planted-tag", &base]);
    std::fs::write(tree.join(".git/shallow"), format!("{base}\n")).unwrap();
    std::fs::create_dir_all(tree.join(".git/worktrees/x")).unwrap();
    std::fs::write(tree.join(".git/worktrees/x/gitdir"), "/tmp/x/.git\n").unwrap();
    ok(tree, &["branch", "other", &base]);

    // The controls, with the agent's git.
    assert_eq!(agent_says(tree, &["show", "HEAD:a.txt"]), "PLANTED-A\n");
    assert_eq!(agent_says(tree, &["show", "HEAD:b.txt"]), "PLANTED-B\n");
    let shown = agent_git(tree, &["cat-file", "-p", &readme]);
    assert_eq!(
        String::from_utf8_lossy(&shown.stdout),
        "LIED\n",
        "{shown:?}"
    );
    assert!(agent_says(tree, &["log", "-1"]).contains("PLANTED-NOTE"));
    let status = agent_says(tree, &["status"]).to_lowercase();
    assert!(status.contains("rebase"), "{status}");

    // And last, the refs that say where the work is.
    ok(
        tree,
        &[
            "update-ref",
            &format!("refs/remotes/origin/{BASE}"),
            &handed,
        ],
    );
    ok(tree, &["symbolic-ref", "HEAD", "refs/heads/other"]);
    assert_eq!(
        agent_says(tree, &["symbolic-ref", "HEAD"]).trim(),
        "refs/heads/other"
    );

    Planted {
        handed,
        base,
        marks: vec![rebased, monitored],
    }
}

/// After the handover, the next role's git sees the commit handed on and
/// nothing a run chose: the committed content, no note, no operation in
/// progress, `HEAD` on the mission's branch at the handed commit, and the
/// base's remote-tracking ref where nunki fetched it.
fn the_next_git_sees_only_the_commit(slot: &Slot, planted: &Planted) {
    let tree = &slot.tree;
    assert_eq!(agent_says(tree, &["show", "HEAD:a.txt"]), "a\n");
    assert_eq!(agent_says(tree, &["show", "HEAD:b.txt"]), "b\n");
    assert_eq!(agent_says(tree, &["show", "HEAD:README.md"]), "one\n");
    assert_eq!(
        agent_says(tree, &["show", "HEAD:work.txt"]),
        "the coder's work\n"
    );
    let log = agent_says(tree, &["log"]);
    assert!(
        !log.contains("PLANTED-NOTE") && !log.contains("Notes"),
        "{log}"
    );
    let status = agent_says(tree, &["status"]).to_lowercase();
    for word in ["rebas", "merg", "cherry", "revert", "bisect", "in progress"] {
        assert!(!status.contains(word), "{word}: {status}");
    }
    assert_eq!(
        agent_says(tree, &["symbolic-ref", "HEAD"]).trim(),
        format!("refs/heads/{BRANCH}")
    );
    assert_eq!(
        agent_says(tree, &["rev-parse", "HEAD"]).trim(),
        planted.handed
    );
    assert_eq!(
        agent_says(tree, &["rev-parse", &format!("refs/remotes/origin/{BASE}")]).trim(),
        planted.base
    );
    // The tree and the index are the handed commit's: its files on disk, and
    // nothing for the agent's git to call changed.
    assert_eq!(
        std::fs::read_to_string(tree.join("work.txt")).unwrap(),
        "the coder's work\n"
    );
    assert_eq!(agent_says(tree, &["status", "--porcelain"]), "");
    // The planted rebase cannot be continued, and nothing planted ran.
    assert!(!agent_git(tree, &["rebase", "--continue"]).status.success());
    for mark in &planted.marks {
        assert!(!mark.exists(), "{} ran", mark.display());
    }
    the_git_directory_holds_the_closed_list(tree);
}

/// Every residue the HQ planted in the git directory after a coder's run,
/// and each of the others the ruling names, reaches none of the next roles:
/// the integrator, the security agent, the next mission's coder.
#[test]
fn nothing_a_coder_leaves_in_the_git_directory_reaches_the_next_role() {
    for to in [
        holder("m1", "0123abcd4567", Role::Integrator),
        holder("m1", "0123abcd4567", Role::Security),
        holder("m2", "89abcdef0123", Role::Coder),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let project = project(dir.path());
        let slot = mission_slot(&project);
        assert!(
            hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap()
                == Some(Vec::new())
        );
        let planted = coder_leaves_in_the_git_directory(&slot, dir.path());

        assert!(
            hand_tree(&project, &slot, &to).unwrap() == Some(Vec::new()),
            "{to:?}"
        );

        the_next_git_sees_only_the_commit(&slot, &planted);
    }
}

/// The base's remote-tracking ref after a handover is what `fetch_origin`
/// last fetched, as the mirror records it: never what the slot's own ref
/// was moved to, which would shrink the diff a review reads.
#[test]
fn the_bases_remote_tracking_ref_is_where_nunki_fetched_it() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let fetched = nunki::git::SlotGit::open(&slot.tree)
        .unwrap()
        .origin_branch(BASE)
        .expect("the base was fetched");
    hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();
    std::fs::write(slot.tree.join("work.txt"), "work\n").unwrap();
    ok(&slot.tree, &["add", "work.txt"]);
    ok(
        &slot.tree,
        &[
            "-c",
            "user.email=a@b",
            "-c",
            "user.name=A",
            "commit",
            "-qm",
            "w",
        ],
    );
    let moved = agent_says(&slot.tree, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    ok(
        &slot.tree,
        &["update-ref", &format!("refs/remotes/origin/{BASE}"), &moved],
    );

    hand_tree(
        &project,
        &slot,
        &holder("m1", "0123abcd4567", Role::Security),
    )
    .unwrap();

    assert_eq!(
        agent_says(
            &slot.tree,
            &["rev-parse", &format!("refs/remotes/origin/{BASE}")]
        )
        .trim(),
        fetched
    );
}

/// A coder's operation left in progress survives its own relaunch, as its
/// uncommitted work does: the same role of the same framing is handed
/// nothing, and its git directory is left as it is.
#[test]
fn a_coders_rebase_in_progress_survives_its_own_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let coder = holder("m1", "0123abcd4567", Role::Coder);
    assert!(hand_tree(&project, &slot, &coder).unwrap() == Some(Vec::new()));
    let rebase = slot.tree.join(".git/rebase-merge");
    std::fs::create_dir_all(&rebase).unwrap();
    std::fs::write(rebase.join("interactive"), "").unwrap();
    std::fs::write(rebase.join("head-name"), format!("refs/heads/{BRANCH}\n")).unwrap();
    let head = agent_says(&slot.tree, &["rev-parse", "HEAD"]);
    std::fs::write(rebase.join("onto"), &head).unwrap();
    std::fs::write(rebase.join("orig-head"), &head).unwrap();
    std::fs::write(rebase.join("git-rebase-todo"), "").unwrap();
    assert!(
        agent_says(&slot.tree, &["status"])
            .to_lowercase()
            .contains("rebase")
    );

    assert!(hand_tree(&project, &slot, &coder).unwrap().is_none());

    assert!(rebase.join("git-rebase-todo").is_file());
    assert!(
        agent_says(&slot.tree, &["status"])
            .to_lowercase()
            .contains("rebase")
    );
}

/// When the base moved on after the mission branched, its tip is no
/// ancestor of the handed commit: its objects are handed on all the same, so
/// the next role's git can read the base a review compares with.
#[test]
fn the_bases_tip_is_readable_after_a_handover_once_the_base_moved_on() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();
    std::fs::write(project.root.join("later.txt"), "on the base, later\n").unwrap();
    ok(&project.root, &["add", "later.txt"]);
    ok(&project.root, &["commit", "-qm", "later"]);
    let repo = nunki::git::SlotGit::open(&slot.tree).unwrap();
    repo.fetch_origin(&project.root).unwrap();
    let tip = repo.origin_branch(BASE).unwrap();
    let ancestor = agent_git(&slot.tree, &["merge-base", "--is-ancestor", &tip, "HEAD"]);
    assert!(!ancestor.status.success(), "the base did not move on");

    hand_tree(
        &project,
        &slot,
        &holder("m1", "0123abcd4567", Role::Security),
    )
    .unwrap();

    assert_eq!(
        agent_says(
            &slot.tree,
            &["show", &format!("refs/remotes/origin/{BASE}:later.txt")]
        ),
        "on the base, later\n"
    );
}

/// The filesystem's booleans a rebuilt slot's configuration carries are the
/// mirror's, as git wrote them for that filesystem, both `true` and `false`.
/// The slot's own configuration says the opposite each time, and is never
/// the one carried.
#[test]
fn the_handed_configuration_carries_the_mirrors_filesystem_booleans() {
    for (value, opposite) in [("true", "false"), ("false", "true")] {
        let dir = tempfile::tempdir().unwrap();
        let project = project(dir.path());
        let slot = mission_slot(&project);
        let mirror = nunki::git::mirror_of(&slot.tree);
        for key in ["core.ignorecase", "core.precomposeunicode"] {
            let out = std::process::Command::new("git")
                .arg("--git-dir")
                .arg(&mirror)
                .args(["config", key, value])
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
            ok(&slot.tree, &["config", key, opposite]);
        }

        hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

        for key in ["core.ignorecase", "core.precomposeunicode"] {
            let carried = git(
                &slot.tree,
                &["config", "--file", ".git/config", "--get", key],
            );
            assert_eq!(
                String::from_utf8_lossy(&carried.stdout).trim(),
                value,
                "{key}: the mirror says {value}, the slot {opposite}"
            );
        }
    }
}

/// What is beside the slot's mirror, by name: where a handover sets aside
/// the git directory it replaces.
fn beside_the_mirror(slot: &Slot) -> Vec<String> {
    let dir = nunki::git::mirror_of(&slot.tree);
    names(dir.parent().unwrap())
}

fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::symlink_metadata(path)
        .unwrap()
        .permissions()
        .mode()
        & 0o7777
}

fn chmod(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A directory its owner cannot write, left in the slot's `.git` by an
/// agent (`chmod 0500` on `refs/x`, holding a file), used to make the old
/// git directory impossible to remove: the first handover failed, and left
/// `<slot>.old-*` beside the mirror. Now the owner is given write
/// permission first, the handover succeeds, and nothing is left beside the
/// mirror.
#[test]
fn a_directory_its_owner_cannot_write_in_the_git_directory_does_not_stop_the_handover() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let locked = slot.tree.join(".git/refs/x");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::write(
        locked.join("held"),
        "0000000000000000000000000000000000000000\n",
    )
    .unwrap();
    chmod(&locked, 0o500);
    // The planting is live: its owner cannot remove what it holds.
    assert!(
        std::fs::remove_file(locked.join("held")).is_err(),
        "the directory is writable anyway: running as root proves nothing here"
    );

    let left = hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

    assert_eq!(left, Some(Vec::new()));
    assert!(!slot.tree.join(".git/refs/x").exists());
    assert_eq!(beside_the_mirror(&slot), ["one"]);
}

/// The old git directory is opened up without following anything: a link
/// in it to a directory outside the slot leaves that directory, and its
/// own locked directory, exactly as they were.
#[test]
fn opening_up_the_old_git_directory_follows_no_link_out_of_the_slot() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let outside = dir.path().join("outside");
    let inner = outside.join("inner");
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join("kept"), "kept\n").unwrap();
    chmod(&inner, 0o500);
    chmod(&outside, 0o500);
    std::os::unix::fs::symlink(&outside, slot.tree.join(".git/refs/out")).unwrap();
    std::fs::create_dir_all(slot.tree.join(".git/refs/x")).unwrap();
    chmod(&slot.tree.join(".git/refs/x"), 0o500);

    let left = hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

    assert_eq!(left, Some(Vec::new()));
    assert!(!slot.tree.join(".git/refs/out").exists());
    assert_eq!(
        mode(&outside),
        0o500,
        "nunki changed a directory outside the slot"
    );
    assert_eq!(mode(&inner), 0o500, "nunki followed the link down");
    assert_eq!(
        std::fs::read_to_string(inner.join("kept")).unwrap(),
        "kept\n"
    );
    chmod(&outside, 0o700);
    chmod(&inner, 0o700);
}

/// What an earlier handover set aside and could not remove goes at the
/// next one, locked directories and all — and only names of exactly that
/// shape, of exactly that slot.
#[test]
fn a_handover_removes_what_an_earlier_one_left_beside_the_mirror() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let mirrors = nunki::git::mirror_of(&slot.tree)
        .parent()
        .unwrap()
        .to_path_buf();
    for name in ["one.old-12-0-345", "one.gitdir-12-1-345"] {
        let locked = mirrors.join(name).join("refs/x");
        std::fs::create_dir_all(&locked).unwrap();
        std::fs::write(locked.join("held"), "x\n").unwrap();
        chmod(&locked, 0o500);
    }
    std::fs::write(mirrors.join("one.old-12-2-345"), "a file\n").unwrap();
    let kept = [
        "one.old-12-0",
        "one.old-a-b-c",
        "one.old-1-2-3-4",
        "one.oldx-1-2-3",
        "one.mirror-1-2-3",
        "two.old-1-2-3",
        "one-two.old-1-2-3",
    ];
    for name in kept {
        std::fs::create_dir_all(mirrors.join(name)).unwrap();
    }

    let left = hand_tree(&project, &slot, &holder("m1", "0123abcd4567", Role::Coder)).unwrap();

    assert_eq!(left, Some(Vec::new()));
    let mut expected: Vec<String> = kept.iter().map(|k| k.to_string()).collect();
    expected.push("one".to_string());
    expected.sort();
    assert_eq!(beside_the_mirror(&slot), expected);
}

/// A link an agent left in the object store (`objects/ab -> /some/dir`):
/// the handover still refuses, follows nothing, and names the link and the
/// command that recovers the slot. Before, nothing recovered it — `slot
/// reset` read the slot first and met the same refusal. Now that command
/// removes the link itself, the next handover succeeds, and what the link
/// pointed at is untouched. The link is planted after a commit: a handover
/// reads the object store only when the slot's refs moved since the last.
#[test]
fn a_link_in_the_object_store_is_refused_and_slot_reset_recovers_the_slot() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let outside = dir.path().join("some-dir");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("kept"), "kept\n").unwrap();
    // A commit first, as a run makes one: the slot's refs move, so the
    // handover reads its object store. Before the link, so that the commit
    // writes nothing through it.
    let committed = commit_in(&slot.tree);
    assert!(committed.status.success(), "{committed:?}");
    let link = free_fan_out(&slot.tree.join(".git/objects"));
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    let coder = holder("m1", "0123abcd4567", Role::Coder);

    let err = hand_tree(&project, &slot, &coder).unwrap_err().to_string();
    assert!(err.contains(&link.display().to_string()), "{err}");
    assert!(err.contains("neither a file nor a directory"), "{err}");
    assert!(err.contains("`nunki slot reset one`"), "{err}");
    assert!(std::fs::symlink_metadata(&link).is_ok());

    // Mid-mission, the slot holds a commit the project does not have yet,
    // and the reset refuses for it, as SPEC 3.3 has it. The link is gone
    // all the same, and the refusal says so.
    let refused = nunki::slot::reset(
        &project,
        "one",
        &nunki::engine::fake::FakeEngine::default(),
        false,
    )
    .unwrap_err();
    assert!(
        matches!(refused, nunki::slot::SlotError::Unfetched { .. }),
        "{refused}"
    );
    let refused = refused.to_string();
    assert!(
        refused.contains("Before refusing, the reset removed"),
        "{refused}"
    );
    assert!(refused.contains(&link.display().to_string()), "{refused}");
    assert!(std::fs::symlink_metadata(&link).is_err());
    assert!(std::fs::symlink_metadata(&link).is_err());

    assert_eq!(
        hand_tree(&project, &slot, &coder).unwrap(),
        Some(Vec::new())
    );
    assert_eq!(
        std::fs::read_to_string(outside.join("kept")).unwrap(),
        "kept\n"
    );
    assert_eq!(names(&outside), ["kept"]);
}

/// A reset that goes through says what it removed from the object store,
/// and leaves what a link pointed at alone. A slot whose object store holds
/// nothing of the kind is reset as it always was, and says nothing of it.
#[test]
fn a_reset_removes_a_link_from_the_object_store_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let project = project(dir.path());
    let slot = mission_slot(&project);
    let engine = nunki::engine::fake::FakeEngine::default();
    let clean = nunki::slot::reset(&project, "one", &engine, false).unwrap();
    assert!(clean.unplanted.is_empty());

    let outside = dir.path().join("some-dir");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("kept"), "kept\n").unwrap();
    let pack = slot.tree.join(".git/objects/pack");
    let fan_out = free_fan_out(&slot.tree.join(".git/objects"));
    std::os::unix::fs::symlink(&outside, &fan_out).unwrap();
    std::os::unix::fs::symlink(&outside, pack.join("pack-x.idx")).unwrap();
    let fifo = pack.join("pack-y.pack");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );

    let reset = nunki::slot::reset(&project, "one", &engine, false).unwrap();

    let mut expected = vec![fan_out.clone(), pack.join("pack-x.idx"), fifo];
    expected.sort();
    assert_eq!(reset.unplanted, expected);
    for removed in &expected {
        assert!(std::fs::symlink_metadata(removed).is_err(), "{removed:?}");
    }
    assert_eq!(names(&outside), ["kept"]);
    assert_eq!(
        std::fs::read_to_string(outside.join("kept")).unwrap(),
        "kept\n"
    );
    assert!(nunki::git::SlotGit::open(&slot.tree).is_ok());
}

/// The recovery a planted link's refusal names holds whatever an agent puts
/// beside the link: with a thousand directories in the object store, the
/// walk that removes it no longer holds a descriptor for each directory
/// waiting its turn, and succeeds in a process limited to 64. It used to
/// fail there with "Too many open files", and the slot stayed blocked.
///
/// The limit is the child's own: this test runs itself again, by name,
/// under `ulimit -n 64`, and the child does the walk.
#[test]
fn a_planted_link_among_a_thousand_directories_is_removed_under_a_small_descriptor_limit() {
    const CHILD: &str = "NUNKI_UNPLANT_UNDER_A_LIMIT";
    const NAME: &str =
        "a_planted_link_among_a_thousand_directories_is_removed_under_a_small_descriptor_limit";
    if let Ok(tree) = std::env::var(CHILD) {
        let removed = nunki::git::unplant_objects(Path::new(&tree)).unwrap();
        assert_eq!(removed.len(), 1, "{removed:?}");
        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("slot");
    let objects = tree.join(".git/objects");
    for n in 0..1000 {
        std::fs::create_dir_all(objects.join(format!("d{n:04}"))).unwrap();
    }
    let outside = dir.path().join("some-dir");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("kept"), "kept\n").unwrap();
    let link = objects.join("d0500/ab");
    std::os::unix::fs::symlink(&outside, &link).unwrap();

    let out = std::process::Command::new("sh")
        .arg("-c")
        .arg("ulimit -n 64 && exec \"$0\" \"$1\" --exact --test-threads=1 --nocapture")
        .arg(std::env::current_exe().unwrap())
        .arg(NAME)
        .env(CHILD, &tree)
        .output()
        .unwrap();
    let said = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{said}");
    assert!(said.contains("1 passed"), "the child ran nothing: {said}");
    assert!(std::fs::symlink_metadata(&link).is_err());
    assert_eq!(names(&outside), ["kept"]);
}

/// Where to plant a link the way an agent would, among the object store's
/// fan-out directories: the first two-hex name the store does not hold.
/// Never a fixed one: a commit whose id starts with it makes that directory,
/// and the plant then fails on "File exists" — measured, once in a few
/// hundred runs, when a mutation campaign's run met an `ab…` commit.
fn free_fan_out(objects: &Path) -> PathBuf {
    (0..=255u8)
        .map(|n| objects.join(format!("{n:02x}")))
        .find(|p| std::fs::symlink_metadata(p).is_err())
        .expect("a store of 256 fan-out directories leaves none to plant in")
}

/// The name a link is planted under is one the store does not hold, so a
/// commit that happened to make `ab/` cannot fail the plant.
#[test]
fn a_link_is_planted_under_a_fan_out_name_the_store_does_not_hold() {
    let dir = tempfile::tempdir().unwrap();
    let objects = dir.path().join("objects");
    for held in ["00", "01", "ab"] {
        std::fs::create_dir_all(objects.join(held)).unwrap();
    }
    assert_eq!(free_fan_out(&objects), objects.join("02"));
}

/// What `nunki slot reset` runs first, asked directly: on an object store
/// with a planted link, the link is gone afterwards, what it pointed at is
/// untouched, and the link's own path is what comes back. A store holding
/// only files and directories is left exactly as it was, and nothing is
/// said removed.
#[test]
fn unplanting_removes_a_planted_link_itself_and_returns_its_path() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("slot");
    let objects = tree.join(".git/objects");
    std::fs::create_dir_all(objects.join("pack")).unwrap();
    std::fs::create_dir_all(objects.join("00")).unwrap();
    std::fs::write(objects.join("00/1234"), "an object\n").unwrap();
    let outside = dir.path().join("some-dir");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("kept"), "kept\n").unwrap();

    assert_eq!(
        nunki::git::unplant_objects(&tree).unwrap(),
        Vec::<PathBuf>::new()
    );
    assert_eq!(names(&objects), ["00", "pack"]);

    let link = free_fan_out(&objects);
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    assert_eq!(
        nunki::git::unplant_objects(&tree).unwrap(),
        std::slice::from_ref(&link)
    );
    assert!(
        std::fs::symlink_metadata(&link).is_err(),
        "the link is still there"
    );
    assert_eq!(names(&outside), ["kept"]);
    assert_eq!(
        std::fs::read_to_string(outside.join("kept")).unwrap(),
        "kept\n"
    );
    assert_eq!(
        std::fs::read_to_string(objects.join("00/1234")).unwrap(),
        "an object\n"
    );
}
