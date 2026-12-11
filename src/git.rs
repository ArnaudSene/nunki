//! Just enough git, run as a subprocess.
//!
//! `nunki` never links a git library: what it needs is what the command line
//! does — clone, branch, log — and shelling out keeps the behaviour identical
//! to what a human sees in the same repository.
//!
//! # Two kinds of repository
//!
//! The human's own repository is run as it is, by [`run`]: its configuration
//! is the human's, and so is everything it executes.
//!
//! **A slot is never a repository host git runs in** (SPEC 3.1, 4.1 bis,
//! 4.2). Its `.git` is mounted read-write in an agent's container, and git
//! executes what a repository's configuration names: `core.fsmonitor`, a hook,
//! a filter or diff driver, a pager, `include.path` towards a file in the
//! tree. Overriding those keys one by one is a list git lengthens with every
//! release; what closes the class is that the slot's configuration is never
//! read at all. So every host-side git on a slot goes through [`SlotGit`]:
//!
//! - a **mirror** the host alone writes, beside the slot and outside every
//!   mount ([`mirror_of`]), holds the slot's commits;
//! - they are brought into it by a fetch from a **shim**: a repository
//!   `nunki` makes for the occasion, whose configuration is its own and whose
//!   object store borrows the slot's `objects/` as an alternate. The shim's
//!   refs are the slot's, read by `nunki` from the files themselves. The
//!   fetch's `index-pack` hashes every object it receives, so a loose object
//!   rewritten on disk, or an index that lies about a pack, fails the fetch
//!   rather than entering the mirror. A slot whose object store names an
//!   alternate of its own, or holds anything but plain files and
//!   directories, is refused before the shim borrows it;
//! - every read — `log`, `diff`, `rev-parse`, `cat-file`, ancestry, a `grep`
//!   of the commit — runs in the mirror. The few verbs that need the working
//!   tree ([`WORK_TREE_VERBS`], one closed list) run with the mirror as git
//!   directory, the slot's tree as work tree, and an index `nunki` builds
//!   from `HEAD` itself. Whether the tree is its `HEAD` is `nunki`'s own
//!   comparison of bytes, modes and types ([`SlotGit::status`]): no git
//!   reads a tracked file's content through the tree's attributes;
//! - from a slot, `nunki` takes exactly the refs it names: its branches and
//!   remote-tracking branches, never its tags, and every fetch out of the
//!   mirror names its branch and follows no tag;
//! - the files of a slot's `.git` that `nunki` reads itself are refused
//!   past a size no such git file reaches;
//! - **no git is ever started inside the slot's tree**. A gitlink makes git
//!   descend into a submodule with a git of its own, which would read the
//!   agent's configuration and hooks there. So, two layers: a commit or index
//!   holding a gitlink is refused before any work-tree verb runs
//!   ([`GitError::Gitlink`]), and every work-tree verb runs with submodule
//!   descent switched off, on its command line and in the mirror's own
//!   configuration;
//! - what `nunki` writes back into a slot — a branch, its checkout, the
//!   objects that branch needs — it writes as files, never by running git
//!   there.
//!
//! Every such git runs with the system and global configuration switched
//! off, replace objects and grafts ignored, and no `GIT_*` variable of the
//! caller's: nothing the human configured for their own repositories applies
//! to an agent's tree either, and nothing an agent planted in that tree's
//! `.gitattributes` meets a driver the human's configuration defines.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("git {verb} failed in {at}: {stderr}")]
    Failed {
        verb: String,
        at: String,
        stderr: String,
    },
    #[error("git is not on the path: {0}")]
    Missing(String),
    /// A slot whose `.git` the host cannot read as a plain clone: corrupted,
    /// missing objects, or not shaped like one. Said as such, and never a
    /// reason to run git in it after all.
    #[error(
        "the slot at {tree} cannot be read from the host: {why}. nunki ran no git in that \
         slot and will not; repair or recreate it (`nunki slot rm`, then `nunki slot add`)"
    )]
    Unreadable { tree: String, why: String },
    /// A slot whose refs git kept moving while the host read them: every
    /// read met a ref packed, deleted or written under it. Not a slot
    /// shaped wrong — nothing is known about it either way (SPEC 4.2: the
    /// host reads a slot's `.git` as files, while the agent's git runs).
    #[error(
        "the slot at {tree} kept changing while nunki read its refs: {tries} reads, none on a \
         stable view (the last: {why}). Nothing says the slot is wrong; its git was busy, \
         packing or moving refs. Run the command again once git is done in that slot"
    )]
    Unsettled {
        tree: String,
        tries: u32,
        why: String,
    },
    /// A slot whose commit, or the index `nunki` built of it, holds a gitlink
    /// (mode 160000): a submodule. `nunki` slots do not support them: a git
    /// with the slot's tree as work tree would start another git in the
    /// submodule's directory, whose configuration and hooks are the agent's.
    #[error(
        "the slot at {tree} holds a submodule (a gitlink) at {path:?}: nunki slots do not \
         support submodules, and nunki ran no git in that slot's tree. Remove the gitlink \
         from the commit, or recreate the slot (`nunki slot rm --force`, then \
         `nunki slot add`)"
    )]
    Gitlink { tree: String, path: String },
    /// A slot whose object store holds something that is neither a file nor
    /// a directory — a link, a fifo, a socket — which only an agent puts
    /// there. Refused, and followed by nothing; `nunki slot reset` removes
    /// it ([`unplant_objects`]).
    #[error(
        "the slot at {tree} cannot be read from the host: {path} is neither a file nor a \
         directory, and nunki opens nothing else in a slot's object store, follows nothing, \
         and ran no git in that slot. `nunki slot reset {slot}` removes it, the link itself \
         and never what it points at, before anything else: a reset that then refuses, on \
         commits the project does not have yet, has recovered the slot all the same, and one \
         that goes on also puts the tree back to its HEAD and removes the slot's volumes. The \
         next handover then proceeds"
    )]
    Planted {
        tree: String,
        slot: String,
        path: String,
    },
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
}

/// What a handover set aside and could not remove ([`SlotGit::rebuild_gitdir`]):
/// a warning, never an error, since the new git directory already stands and
/// nothing reads this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leftover {
    pub path: PathBuf,
    pub why: String,
}

impl Leftover {
    /// The line a human reads.
    pub fn said(&self) -> String {
        format!(
            "{} could not be removed ({}): a git directory a handover set aside, which \
             nothing reads; remove it by hand",
            self.path.display(),
            self.why
        )
    }
}

/// Run git in `at` and return its stdout, trimmed.
///
/// **The human's own repository only** — never a slot, whose configuration
/// this would read and execute: a slot goes through [`SlotGit`].
///
/// In the C locale, always. What git says on failure is read by `nunki` — to
/// tell "this is not a repository" from "git could not run at all" — and
/// carried into messages a human reads in English (AGENTS.md § 2). A macOS
/// permission that stops git from reading its own working directory comes
/// back in the user's locale, and a check that reads git's words would take
/// it for an absent repository.
pub fn run(at: &Path, args: &[&str]) -> Result<String, GitError> {
    let mut git = Command::new("git");
    git.env("LC_ALL", "C").arg("-C").arg(at).args(args);
    finish(git, args, &at.display().to_string(), None)
}

/// Run git outside any repository — `clone`, essentially.
pub fn run_anywhere(args: &[&str]) -> Result<String, GitError> {
    let mut git = Command::new("git");
    git.env("LC_ALL", "C").args(args);
    finish(git, args, ".", None)
}

/// Spawn `git`, feed it `input` if any, and return its stdout trimmed, or
/// what it said on stderr.
fn finish(
    mut git: Command,
    args: &[&str],
    at: &str,
    input: Option<&[u8]>,
) -> Result<String, GitError> {
    let out = output(&mut git, input)?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(GitError::Failed {
            verb: args.first().unwrap_or(&"?").to_string(),
            at: at.to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// A file as a commit holds it: its mode, and its bytes as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob {
    /// The git mode: `100644` or `100755` for a regular file, `120000` for a
    /// symbolic link, whose bytes are the path it points at.
    pub mode: String,
    pub bytes: Vec<u8>,
}

impl Blob {
    /// Whether the entry is a regular file, executable or not.
    pub fn is_file(&self) -> bool {
        self.mode == "100644" || self.mode == "100755"
    }
}

/// The first entry of `ls-tree -z` output, as (mode, type, id), or `None`
/// when it lists nothing. The path is given whole and literally
/// (`GIT_LITERAL_PATHSPECS`), so the one entry `ls-tree` can list is the one
/// asked for: a directory is listed as itself, never as its children.
fn tree_entry(listing: &[u8]) -> Option<(String, String, String)> {
    let entry = listing.split(|b| *b == 0).next()?;
    let (meta, _) = std::str::from_utf8(entry).ok()?.split_once('\t')?;
    let mut fields = meta.split(' ');
    Some((
        fields.next()?.to_string(),
        fields.next()?.to_string(),
        fields.next()?.to_string(),
    ))
}

/// The file at `path` in the commit `HEAD` names in the human's repository
/// at `at`, or `None` when that commit holds no blob there. Read from the
/// commit, never from the working tree.
pub fn blob_at_head(at: &Path, path: &str) -> Result<Option<Blob>, GitError> {
    let raw = |args: &[&str]| -> Result<Vec<u8>, GitError> {
        let mut git = Command::new("git");
        git.env("LC_ALL", "C")
            .env("GIT_LITERAL_PATHSPECS", "1")
            .arg("-C")
            .arg(at)
            .args(args);
        raw_output(git, args, &at.display().to_string())
    };
    read_blob(raw, "HEAD", path)
}

/// [`blob_at_head`] for any git that answers with raw bytes, at the commit
/// `rev` names.
fn read_blob(
    git: impl Fn(&[&str]) -> Result<Vec<u8>, GitError>,
    rev: &str,
    path: &str,
) -> Result<Option<Blob>, GitError> {
    let listing = git(&["ls-tree", "-z", rev, "--", path])?;
    let Some((mode, kind, id)) = tree_entry(&listing) else {
        return Ok(None);
    };
    if kind != "blob" {
        return Ok(None);
    }
    let bytes = git(&["cat-file", "blob", &id])?;
    Ok(Some(Blob { mode, bytes }))
}

/// Spawn `git` and return its stdout untouched — a file's bytes are not to
/// be trimmed — or what it said on stderr.
fn raw_output(mut git: Command, args: &[&str], at: &str) -> Result<Vec<u8>, GitError> {
    let out = output(&mut git, None)?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(GitError::Failed {
            verb: args.first().unwrap_or(&"?").to_string(),
            at: at.to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

fn output(git: &mut Command, input: Option<&[u8]>) -> Result<std::process::Output, GitError> {
    let missing = |e: std::io::Error| GitError::Missing(e.to_string());
    let Some(input) = input else {
        return git.stdin(Stdio::null()).output().map_err(missing);
    };
    let mut child = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(missing)?;
    let mut stdin = child.stdin.take().expect("stdin was piped");
    // Written from a thread: git may answer before it has read everything,
    // and a pipe both sides wait on is a deadlock.
    let input = input.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output().map_err(missing)?;
    // A git that stopped reading early closed the pipe; what it said about
    // why is on its stderr, which the caller reads.
    let _ = writer.join();
    Ok(out)
}

pub fn current_branch(at: &Path) -> Result<String, GitError> {
    run(at, &["rev-parse", "--abbrev-ref", "HEAD"])
}

pub fn head(at: &Path) -> Result<String, GitError> {
    run(at, &["rev-parse", "HEAD"])
}

/// Whether the slot at `tree` has anything uncommitted, by `nunki`'s own
/// comparison of its tree with `HEAD` ([`SlotGit::is_clean`]).
pub fn is_clean(tree: &Path) -> Result<bool, GitError> {
    SlotGit::open(tree)?.is_clean()
}

/// The commits reachable from the `HEAD` of the slot at `tree` that the
/// human's repository at `elsewhere` does not have. This is what makes
/// `nunki slot rm` refuse rather than lose work (SPEC 3.3).
pub fn commits_not_in(tree: &Path, elsewhere: &Path) -> Result<Vec<String>, GitError> {
    // Ask the other repository what it knows, then ask the slot's mirror what
    // it has that the other does not. No fetch, no network, no writing in
    // either repository.
    let here = SlotGit::open(tree)?.run(&["rev-list", "HEAD"])?;
    let there: std::collections::BTreeSet<String> = run(elsewhere, &["rev-list", "--all"])
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    Ok(here
        .lines()
        .filter(|c| !there.contains(*c))
        .map(str::to_string)
        .collect())
}

/// Where a named branch is in `at`, whatever `HEAD` is on.
pub fn head_of(at: &Path, branch: &str) -> Result<String, GitError> {
    run(at, &["rev-parse", &format!("{branch}^{{commit}}")])
}

/// How the human's own `<base>` stands against `refs/remotes/origin/<base>`,
/// as their repository last fetched it ([`against_origin`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgainstOrigin {
    /// Both on the same commit.
    Level { at: String },
    /// The remote-tracking ref holds `behind` commits the local branch does
    /// not, and the local branch none of its own.
    Behind {
        local: String,
        remote: String,
        behind: u64,
    },
    /// The local branch holds `ahead` commits the remote-tracking ref does
    /// not, and lacks none of its.
    Ahead {
        local: String,
        remote: String,
        ahead: u64,
    },
    /// Each holds commits the other does not.
    Diverged {
        local: String,
        remote: String,
        ahead: u64,
        behind: u64,
    },
    /// Nothing to compare, or the comparison could not be made: `why` says
    /// which. Not a refusal — a project with no remote is legitimate.
    Uncompared { why: String },
}

/// Compare the human's `<base>` with its remote-tracking ref in the
/// repository at `root`, **as last fetched**: nothing is fetched, and
/// nothing is written in that repository — `nunki` reads its refs and
/// counts commits, no more.
pub fn against_origin(root: &Path, base: &str) -> AgainstOrigin {
    let uncompared = |why: String| AgainstOrigin::Uncompared { why };
    let remotes = match run(root, &["remote"]) {
        Ok(remotes) => remotes,
        Err(e) => return uncompared(format!("git could not list its remotes: {e}")),
    };
    if !remotes.lines().any(|r| r.trim() == "origin") {
        return uncompared("the project has no remote named origin".to_string());
    }
    let local_ref = format!("refs/heads/{base}");
    let remote_ref = format!("refs/remotes/origin/{base}");
    let local = match one_ref(root, &local_ref) {
        Ok(Some(id)) => id,
        Ok(None) => return uncompared(format!("the project has no branch {base}")),
        Err(e) => return uncompared(format!("git could not read {local_ref}: {e}")),
    };
    let remote = match one_ref(root, &remote_ref) {
        Ok(Some(id)) => id,
        Ok(None) => {
            return uncompared(format!(
                "the project has no {remote_ref}: origin/{base} was never fetched"
            ));
        }
        Err(e) => return uncompared(format!("git could not read {remote_ref}: {e}")),
    };
    let range = format!("{local}...{remote}");
    let counted = match run(root, &["rev-list", "--left-right", "--count", &range]) {
        Ok(counted) => counted,
        Err(e) => return uncompared(format!("git could not count {range}: {e}")),
    };
    let mut counts = counted.split_whitespace().map(str::parse::<u64>);
    let (ahead, behind) = match (counts.next(), counts.next(), counts.next()) {
        (Some(Ok(ahead)), Some(Ok(behind)), None) => (ahead, behind),
        _ => return uncompared(format!("git counted {range} as {counted:?}")),
    };
    match (ahead, behind) {
        (0, 0) => AgainstOrigin::Level { at: local },
        (0, behind) => AgainstOrigin::Behind {
            local,
            remote,
            behind,
        },
        (ahead, 0) => AgainstOrigin::Ahead {
            local,
            remote,
            ahead,
        },
        (ahead, behind) => AgainstOrigin::Diverged {
            local,
            remote,
            ahead,
            behind,
        },
    }
}

/// The commit the ref named exactly `name` points at, `None` when there is
/// no such ref. `for-each-ref` rather than `rev-parse`, so that an absent
/// ref is an empty answer and not a failure that would read like one, and
/// filtered on the whole name because its pattern also matches `name/…`.
fn one_ref(root: &Path, name: &str) -> Result<Option<String>, GitError> {
    let listed = run(
        root,
        &["for-each-ref", "--format=%(objectname) %(refname)", name],
    )?;
    let Some(pointed) = listed
        .lines()
        .filter_map(|l| l.split_once(' '))
        .find(|(_, refname)| *refname == name)
        .map(|(id, _)| id.to_string())
    else {
        return Ok(None);
    };
    run(
        root,
        &["rev-parse", "--verify", &format!("{pointed}^{{commit}}")],
    )
    .map(Some)
}

/// Git on the slot at `tree`, from the host: [`SlotGit::run`].
pub fn on_slot(tree: &Path, args: &[&str]) -> Result<String, GitError> {
    SlotGit::open(tree)?.run(args)
}

/// The commit the slot at `tree` is on, read in its mirror.
pub fn slot_head(tree: &Path) -> Result<String, GitError> {
    SlotGit::open(tree)?.head()
}

/// The keys of the slot's `.git/config` that git would execute — or run
/// something on behalf of — in a repository that honoured them: what an
/// agent planted for the host to run, named so a human can be told.
///
/// **A report, never the protection.** The protection is that no git on the
/// host reads a slot's configuration at all ([`SlotGit`]); this list only
/// says what was found, and a key git adds tomorrow is still never run. The
/// file is read as data by `git config --file --no-includes`, outside any
/// repository: an `include.path` is named, never followed.
pub fn executable_keys(tree: &Path) -> Result<Vec<String>, GitError> {
    let file = tree.join(".git").join("config");
    match std::fs::symlink_metadata(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(GitError::Io(file, e)),
        Ok(m) if !m.is_file() => {
            return Err(GitError::Unreadable {
                tree: tree.display().to_string(),
                why: format!(
                    "{} is not a regular file, and nunki follows no link in a slot's .git",
                    file.display()
                ),
            });
        }
        Ok(_) => {}
    }
    let mut git = host_git();
    // No repository: what `--file` names is all git reads.
    git.env("GIT_DIR", mirror_of(tree).join("no-repository"))
        .args(["config", "--no-includes", "--null", "--list", "--file"])
        .arg(file);
    let listed = finish(git, &["config"], &tree.display().to_string(), None)?;
    let mut keys: Vec<String> = listed
        .split('\0')
        .filter_map(|entry| entry.split('\n').next())
        .filter(|key| executes(key))
        .map(str::to_string)
        .collect();
    keys.sort();
    keys.dedup();
    Ok(keys)
}

/// Whether git runs what `key` (as `git config --list` spells it: section and
/// name in lowercase) names, or reads another file because of it.
fn executes(key: &str) -> bool {
    const EXACT: &[&str] = &[
        "core.fsmonitor",
        "core.hookspath",
        "core.pager",
        "core.editor",
        "core.sshcommand",
        "core.askpass",
        "core.gitproxy",
        "core.alternaterefscommand",
        "sequence.editor",
        "diff.external",
        "credential.helper",
        "gpg.program",
        "uploadpack.packobjectshook",
        "include.path",
        "web.browser",
        "protocol.allow",
    ];
    if EXACT.contains(&key) {
        return true;
    }
    let Some((section, rest)) = key.split_once('.') else {
        return false;
    };
    // `section.<subsection>.name`: the subsection may itself hold dots.
    let name = rest.rsplit('.').next().unwrap_or(rest);
    let scoped = rest.contains('.');
    match section {
        "alias" | "pager" => true,
        "includeif" => scoped && name == "path",
        "filter" => scoped && matches!(name, "clean" | "smudge" | "process"),
        "diff" => scoped && matches!(name, "textconv" | "command"),
        "merge" => scoped && name == "driver",
        "credential" => scoped && name == "helper",
        "gpg" => scoped && name == "program",
        "remote" => scoped && matches!(name, "uploadpack" | "receivepack"),
        "difftool" | "mergetool" | "man" | "browser" => scoped && name == "cmd",
        "protocol" => scoped && name == "allow",
        _ => false,
    }
}

/// Where the host keeps the mirror of the slot at `tree`: beside the slot,
/// under `.nunki-git/`.
///
/// Beside and never inside: a slot's tree is what its agent's container
/// mounts, and only the tree (SPEC 4.2), so a sibling is out of every
/// agent's reach. Derived from the tree alone because that is all most
/// callers hold of a slot.
pub fn mirror_of(tree: &Path) -> PathBuf {
    let parent = tree
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = tree
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| "slot".into());
    parent.join(MIRRORS).join(name)
}

/// The directory, beside a project's slots, that holds their mirrors.
pub const MIRRORS: &str = ".nunki-git";

/// The verbs `nunki` runs with a slot's tree as work tree — **the closed
/// list**: every other git about a slot runs in the mirror alone.
///
/// - `ls-files`: which files of the tree are untracked and not ignored (gate
///   1, `is_clean`, `slot rm`) — the files `HEAD` tracks are compared by
///   `nunki` itself, byte for byte ([`SlotGit::status`]);
/// - `read-tree` and `clean`: put the tree back to `HEAD` (`slot reset`), or
///   onto a branch (the launch's checkout);
/// - `update-index`: the stat refresh that checkout's two-way merge needs.
///
/// A verb added here is a decision, and the unit tests pin this list.
pub const WORK_TREE_VERBS: &[&str] = &["ls-files", "read-tree", "update-index", "clean"];

/// The configuration that keeps a git from descending into a submodule:
/// set in every mirror's own configuration, and again on the command line
/// of every work-tree verb, where it holds whatever the mirror says.
const NO_DESCENT: &[(&str, &str)] = &[
    ("diff.ignoreSubmodules", "all"),
    ("submodule.recurse", "false"),
];

/// The untracked files that are not ignored, by path, as gate 1 and
/// `is_clean` read them. The rules are the tree's `.gitignore` files and the
/// mirror's: never the slot's `info/exclude`, nor a global excludes file.
const UNTRACKED: &[&str] = &["ls-files", "--others", "--exclude-standard", "-z"];

/// How many paths one `hash-object` is handed at once: far below any limit
/// on a command line's length.
const HASHED_AT_ONCE: usize = 256;

/// Switch submodule descent off on `git`'s command line ([`NO_DESCENT`]).
fn no_descent(git: &mut Command) {
    for (key, value) in NO_DESCENT {
        git.arg("-c").arg(format!("{key}={value}"));
    }
}

/// The paths of the gitlinks (mode 160000) in what `ls-tree -r -z` or
/// `ls-files --stage -z` printed: `<mode> <…>\t<path>`, entries ended by NUL.
fn gitlinks_in(listed: &str) -> Vec<String> {
    listed
        .split('\0')
        .filter(|entry| entry.starts_with("160000 "))
        .filter_map(|entry| entry.split_once('\t'))
        .map(|(_, path)| path.to_string())
        .collect()
}

/// The ref namespace of the mirror that holds what the human's repository
/// said its branches were, the last time a slot was refreshed from it.
const ORIGIN_NS: &str = "refs/nunki/origin";

/// The file in the mirror that records which refs of the slot it last
/// mirrored. Equal to what the slot holds now, there is nothing to fetch.
const SYNCED: &str = "nunki-synced";

/// What [`SlotGit::bring_branch`] did with a slot's branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Brought {
    /// It did not exist, and now does, at `at`.
    Created { at: String },
    /// Moved forward.
    Moved { from: String, to: String },
    /// Already there.
    Already,
    /// The slot is on it, and it was left alone.
    CheckedOut,
    /// It holds commits the target does not, and was left at `at`.
    Diverged { at: String },
}

/// Git on a slot, from the host — the one way `nunki` runs git on a slot
/// (module documentation).
#[derive(Debug, Clone)]
pub struct SlotGit {
    tree: PathBuf,
    gitdir: PathBuf,
    mirror: PathBuf,
}

/// What a slot's refs say, read from its files: `HEAD`, and every branch,
/// remote-tracking branch and tag with the id it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Refs {
    head: Head,
    refs: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Head {
    Branch(String),
    Detached(String),
}

impl SlotGit {
    /// Open the slot at `tree` and bring its mirror up to what its refs say
    /// now.
    ///
    /// A `.git` that is not a plain directory, refs that are not ids, objects
    /// missing or not what their id says: each is an error that names the
    /// slot, and none falls back to running git in it.
    pub fn open(tree: &Path) -> Result<Self, GitError> {
        let gitdir = tree.join(".git");
        let unreadable = |why: String| GitError::Unreadable {
            tree: tree.display().to_string(),
            why,
        };
        match std::fs::symlink_metadata(&gitdir) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => {
                return Err(unreadable(format!(
                    "{} is not a directory: a slot is a plain clone",
                    gitdir.display()
                )));
            }
            Err(e) => return Err(unreadable(format!("{}: {e}", gitdir.display()))),
        }
        let slot = Self {
            tree: tree.to_path_buf(),
            gitdir,
            mirror: mirror_of(tree),
        };
        slot.sync().map_err(|e| match e {
            GitError::Failed { verb, stderr, .. } => unreadable(format!("git {verb}: {stderr}")),
            other => other,
        })?;
        Ok(slot)
    }

    /// The slot's tree.
    pub fn tree(&self) -> &Path {
        &self.tree
    }

    /// The mirror's git directory.
    pub fn mirror(&self) -> &Path {
        &self.mirror
    }

    /// A git that reads the mirror and nothing of the slot's.
    fn git(&self) -> Command {
        let mut git = host_git();
        git.arg("--git-dir").arg(&self.mirror);
        git
    }

    /// The paths a git command run with `-z` lists, NUL-separated and taken
    /// as they are: never trimmed, never unquoted. Without `-z` git quotes a
    /// name holding a quote or a character outside ASCII (`"src/\303\251.rs"`),
    /// and a trimmed output loses a name's leading space.
    pub fn names(&self, args: &[&str]) -> Result<Vec<String>, GitError> {
        let mut git = self.git();
        git.args(args);
        let raw = raw_output(git, args, &self.at())?;
        Ok(raw
            .split(|b| *b == 0)
            .filter(|name| !name.is_empty())
            .map(|name| String::from_utf8_lossy(name).into_owned())
            .collect())
    }

    /// A git that reads the mirror, with `index` as its index and no work
    /// tree: what builds and reads `nunki`'s index.
    fn git_with_index(&self, index: &Index) -> Command {
        let mut git = self.git();
        git.env("GIT_INDEX_FILE", index.path());
        git
    }

    /// Run a verb of [`WORK_TREE_VERBS`] with the mirror as git directory,
    /// the slot's tree as work tree, and `index` as index — **the one way**
    /// `nunki` runs a git with a slot's tree as work tree.
    ///
    /// Refused, with nothing run, for a verb not on the list, and for an
    /// index that holds a gitlink ([`SlotGit::refuse_gitlinks`]). What runs
    /// runs with submodule descent switched off ([`no_descent`]).
    fn in_tree(&self, index: &Index, args: &[&str]) -> Result<String, GitError> {
        let verb = args.first().copied().unwrap_or_default();
        if !WORK_TREE_VERBS.contains(&verb) {
            return Err(GitError::Failed {
                verb: verb.into(),
                at: self.at(),
                stderr: format!(
                    "nunki runs no {verb:?} with a slot's tree as work tree; only {}",
                    WORK_TREE_VERBS.join(", ")
                ),
            });
        }
        self.refuse_gitlinks(index)?;
        let mut git = self.git_in_tree_unchecked(index);
        git.args(args);
        finish(git, args, &self.at(), None)
    }

    /// The command [`SlotGit::in_tree`] runs, without its structural check:
    /// the second layer alone, kept apart so that it is proved alone.
    fn git_in_tree_unchecked(&self, index: &Index) -> Command {
        let mut git = host_git();
        git.env("GIT_INDEX_FILE", index.path())
            .current_dir(&self.tree)
            .arg("--git-dir")
            .arg(&self.mirror)
            .arg("--work-tree")
            .arg(&self.tree)
            .args(["-c", "core.bare=false"]);
        no_descent(&mut git);
        git
    }

    /// Refuse an index of `nunki`'s that holds a gitlink, naming its path.
    fn refuse_gitlinks(&self, index: &Index) -> Result<(), GitError> {
        let args = ["ls-files", "--stage", "-z"];
        let mut git = self.git_with_index(index);
        git.args(args);
        let listed = finish(git, &args, &self.at(), None)?;
        self.refuse_gitlink_in(&listed)
    }

    /// Refuse the commit `rev` when its tree holds a gitlink, naming its
    /// path.
    fn refuse_gitlinks_at(&self, rev: &str) -> Result<(), GitError> {
        let listed = self.run(&["ls-tree", "-r", "-z", "--full-tree", rev])?;
        self.refuse_gitlink_in(&listed)
    }

    /// The gitlinks of `HEAD`, by path: what `nunki check` names.
    pub fn gitlinks(&self) -> Result<Vec<String>, GitError> {
        let listed = self.run(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"])?;
        Ok(gitlinks_in(&listed))
    }

    fn refuse_gitlink_in(&self, listed: &str) -> Result<(), GitError> {
        match gitlinks_in(listed).into_iter().next() {
            None => Ok(()),
            Some(path) => Err(GitError::Gitlink {
                tree: self.tree.display().to_string(),
                path,
            }),
        }
    }

    fn at(&self) -> String {
        format!("{} (through its host mirror)", self.tree.display())
    }

    /// Run git in the mirror and return its stdout, trimmed. `HEAD`, the
    /// branches, the remote-tracking branches and the tags are the slot's.
    pub fn run(&self, args: &[&str]) -> Result<String, GitError> {
        let mut git = self.git();
        git.args(args);
        finish(git, args, &self.at(), None)
    }

    /// [`SlotGit::run`], with `input` on git's stdin.
    pub fn run_with_input(&self, args: &[&str], input: &[u8]) -> Result<String, GitError> {
        let mut git = self.git();
        git.args(args);
        finish(git, args, &self.at(), Some(input))
    }

    /// The raw output of git in the mirror: its stdout untrimmed when it
    /// succeeded, `None` otherwise.
    pub fn bytes(&self, args: &[&str]) -> Option<Vec<u8>> {
        let mut git = self.git();
        git.args(args);
        let out = output(&mut git, None).ok()?;
        out.status.success().then_some(out.stdout)
    }

    /// The commit `HEAD` names.
    /// The file at `path` in the commit the slot's `HEAD` names, read in the
    /// mirror: what the slot committed, never what its tree holds now.
    pub fn blob_at_head(&self, path: &str) -> Result<Option<Blob>, GitError> {
        self.blob_at("HEAD", path)
    }

    /// The file at `path` in the commit `rev` names, read in the mirror like
    /// [`SlotGit::blob_at_head`]. `rev` is a commit id or a ref the mirror
    /// resolves, never a name the slot could have written.
    pub fn blob_at(&self, rev: &str, path: &str) -> Result<Option<Blob>, GitError> {
        let at = self.at();
        let raw = |args: &[&str]| -> Result<Vec<u8>, GitError> {
            let mut git = self.git();
            git.env("GIT_LITERAL_PATHSPECS", "1").args(args);
            raw_output(git, args, &at)
        };
        read_blob(raw, rev, path)
    }

    pub fn head(&self) -> Result<String, GitError> {
        self.run(&["rev-parse", "--verify", "HEAD^{commit}"])
    }

    /// The branch `HEAD` is on, or `HEAD` when it is detached.
    pub fn current_branch(&self) -> Result<String, GitError> {
        self.run(&["rev-parse", "--abbrev-ref", "HEAD"])
    }

    /// What differs between the slot's tree and its `HEAD`, one line per
    /// path in `git status --porcelain`'s shape: ` M` content or mode, ` T`
    /// type, ` D` gone, `??` untracked and not ignored.
    ///
    /// **`nunki` compares bytes** (SPEC 4.4, gate 1). A tracked file's
    /// content on disk is hashed with no filter, no attribute and no
    /// conversion (`hash-object --no-filters`, in the mirror) and compared
    /// with the id in `HEAD`'s tree; its mode and type too. Nothing in the
    /// tree — a `.gitattributes` naming `ident`, `text`, `eol` or a filter —
    /// changes that comparison, and no git reads a tracked file's content
    /// with the tree as work tree. A path reached through a link, or
    /// through anything but directories, is a change.
    pub fn status(&self) -> Result<String, GitError> {
        let index = self.fresh_index(false)?;
        // The structural refusal first: nothing is read in a tree whose
        // commit holds a gitlink.
        self.refuse_gitlinks(&index)?;
        let mut lines = self.tracked_changes()?;
        let untracked = self.in_tree(&index, UNTRACKED)?;
        lines.extend(
            untracked
                .split('\0')
                .filter(|p| !p.is_empty())
                .map(|p| format!("?? {p}")),
        );
        Ok(lines.join("\n"))
    }

    /// The tracked paths whose bytes, mode or type on disk are not `HEAD`'s.
    fn tracked_changes(&self) -> Result<Vec<String>, GitError> {
        let listed = self.run(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"])?;
        let mut changed = Vec::new();
        let mut to_hash: Vec<(String, String)> = Vec::new();
        let mut dirs: std::collections::BTreeSet<PathBuf> = Default::default();
        for entry in listed.split('\0').filter(|e| !e.is_empty()) {
            let Some((meta, path)) = entry.split_once('\t') else {
                continue;
            };
            let mut fields = meta.split(' ');
            let (Some(mode), Some(_), Some(id)) = (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            let full = self.tree.join(path);
            if let Some(how) = self.not_reached(path, &mut dirs)? {
                changed.push(format!(" {how} {path}"));
                continue;
            }
            let on_disk = match std::fs::symlink_metadata(&full) {
                Ok(m) => m,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    changed.push(format!(" D {path}"));
                    continue;
                }
                Err(e) => return Err(GitError::Io(full, e)),
            };
            match mode {
                "100644" | "100755" if on_disk.is_file() => {
                    use std::os::unix::fs::PermissionsExt as _;
                    let executable = on_disk.permissions().mode() & 0o100 != 0;
                    if executable != (mode == "100755") {
                        changed.push(format!(" M {path}"));
                    } else {
                        to_hash.push((path.to_string(), id.to_string()));
                    }
                }
                "120000" if on_disk.is_symlink() => {
                    use std::os::unix::ffi::OsStrExt as _;
                    let target =
                        std::fs::read_link(&full).map_err(|e| GitError::Io(full.clone(), e))?;
                    let hashed = self.run_with_input(
                        &["hash-object", "--no-filters", "--stdin"],
                        target.as_os_str().as_bytes(),
                    )?;
                    if hashed != id {
                        changed.push(format!(" M {path}"));
                    }
                }
                _ => changed.push(format!(" T {path}")),
            }
        }
        for chunk in to_hash.chunks(HASHED_AT_ONCE) {
            let mut args = vec![
                "hash-object".to_string(),
                "--no-filters".into(),
                "--".into(),
            ];
            args.extend(
                chunk
                    .iter()
                    .map(|(p, _)| self.tree.join(p).display().to_string()),
            );
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let hashed = self.run(&args)?;
            let ids: Vec<&str> = hashed.lines().collect();
            if ids.len() != chunk.len() {
                return Err(GitError::Failed {
                    verb: "hash-object".into(),
                    at: self.at(),
                    stderr: format!("{} ids for {} files", ids.len(), chunk.len()),
                });
            }
            for ((path, id), hashed) in chunk.iter().zip(ids) {
                if hashed != id {
                    changed.push(format!(" M {path}"));
                }
            }
        }
        changed.sort();
        Ok(changed)
    }

    /// How the tracked `path` cannot be reached in the tree through plain
    /// directories: ` D` when a directory on the way is gone, ` T` when it
    /// is a link or anything but a directory. `None` when it can. `dirs`
    /// holds the directories already found plain.
    fn not_reached(
        &self,
        path: &str,
        dirs: &mut std::collections::BTreeSet<PathBuf>,
    ) -> Result<Option<&'static str>, GitError> {
        let mut dir = self.tree.clone();
        let parts: Vec<&str> = path.split('/').collect();
        for part in &parts[..parts.len() - 1] {
            dir.push(part);
            if dirs.contains(&dir) {
                continue;
            }
            match std::fs::symlink_metadata(&dir) {
                Ok(m) if m.is_dir() => {
                    dirs.insert(dir.clone());
                }
                Ok(_) => return Ok(Some("T")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Some("D")),
                Err(e) => return Err(GitError::Io(dir, e)),
            }
        }
        Ok(None)
    }

    /// Whether the slot's tree holds exactly its `HEAD`, untracked files
    /// that are not ignored included.
    pub fn is_clean(&self) -> Result<bool, GitError> {
        Ok(self.status()?.is_empty())
    }

    /// Whether `rev` names an object in the mirror.
    pub fn has(&self, rev: &str) -> bool {
        self.run(&["rev-parse", "--verify", "--quiet", rev]).is_ok()
    }

    /// An index of `HEAD` in a file of its own, built afresh: it carries no
    /// stat information, so git compares the tree's **content** with
    /// `HEAD`'s. Stat information is never kept from one call to the next:
    /// an agent that rewrites a file keeping its size, inode and time, within
    /// the second git compares a change time to, would read as unchanged
    /// against a kept index. `refresh` brings stat information up to the
    /// tree as it is now, for a two-way merge, which refuses an entry it
    /// cannot tell is unchanged.
    fn fresh_index(&self, refresh: bool) -> Result<Index, GitError> {
        let index = Index::new(&self.mirror);
        // Built from `HEAD` in the mirror alone: no work tree is needed to
        // read a commit into an index.
        let args = ["read-tree", "HEAD"];
        let mut git = self.git_with_index(&index);
        git.args(args);
        finish(git, &args, &self.at(), None)?;
        if refresh {
            // `-q` carries on past a modified file, which is an answer and
            // not a failure.
            self.in_tree(&index, &["update-index", "-q", "--refresh"])?;
        }
        Ok(index)
    }

    /// Put the slot's tree back to its `HEAD` and remove everything
    /// untracked, ignored files included: `reset --hard` then `clean -xdff`,
    /// played from the mirror. The slot's index is then rewritten from
    /// `nunki`'s, so that its own git sees what its tree now holds.
    pub fn reset_hard(&self) -> Result<(), GitError> {
        let index = self.fresh_index(false)?;
        for args in [
            &["read-tree", "--reset", "-u", "HEAD"][..],
            &["clean", "-qxdff"][..],
        ] {
            self.in_tree(&index, args)?;
        }
        self.give_index(&index)?;
        Ok(())
    }

    /// Rebuild the slot's git directory from what the mirror holds, which no
    /// run writes: what a handover leaves for the next run's git
    /// ([`crate::run::hand_tree`]).
    ///
    /// The agent's own git, in its container, reads everything the slot's
    /// `.git` holds: hooks, configuration, replacement refs (loose or in
    /// `packed-refs`), notes, an operation left in progress, `modules/`,
    /// `worktrees/`, `shallow`, other branches, tags, a `HEAD` pointing
    /// elsewhere, and object files rewritten in place under their old id.
    /// git checks no object's hash when it reads it. So nothing of the old
    /// directory is kept, and nothing is removed from a list of dangers.
    /// The new one holds a closed list, each entry written by `nunki`:
    ///
    /// - `HEAD`, naming `branch`;
    /// - `config`, from [`handed_config`]: the object format the mirror is
    ///   in, the filesystem's booleans from the mirror's own configuration,
    ///   and `origin` as the caller names it, never as the slot does;
    /// - `objects/pack/`: one pack of every object reachable from the handed
    ///   commit and from the base's tip, written by `pack-objects` from the
    ///   mirror, whose objects were hashed when they were fetched;
    /// - `refs/heads/<branch>`, at the commit the mirror holds for it;
    /// - `refs/remotes/origin/<base>`, at what [`SlotGit::fetch_origin`]
    ///   last fetched, when it fetched one: never what the slot's own
    ///   remote-tracking ref says, which a run can move to shrink the diff a
    ///   review reads;
    /// - empty `refs/tags/`, `objects/info/`;
    /// - the index, which [`SlotGit::reset_hard`] writes afterwards.
    ///
    /// Built beside the mirror, outside the tree, and moved into place: the
    /// old directory is set aside first and removed once the new one stands.
    /// An agent can leave a directory there its owner cannot write
    /// (`chmod 0500`), so the owner is given write permission on every
    /// directory of it first, following no link (`remove_set_aside`). What
    /// still cannot be removed is returned, not raised: the new directory is
    /// in place and nothing reads the old one. Every `<slot>.old-*` and
    /// `<slot>.gitdir-*` an earlier handover left beside the mirror is
    /// removed the same way, first.
    pub fn rebuild_gitdir(
        &self,
        branch: &str,
        base: &str,
        origin: &Path,
    ) -> Result<Vec<Leftover>, GitError> {
        self.rebuild_gitdir_removing(branch, base, origin, remove_set_aside)
    }

    /// [`SlotGit::rebuild_gitdir`], with what removes a set-aside directory
    /// as a seam: a removal that fails is one no test can stage on real
    /// directories without root, and the warning it becomes is the decision.
    fn rebuild_gitdir_removing(
        &self,
        branch: &str,
        base: &str,
        origin: &Path,
        remove: Remover,
    ) -> Result<Vec<Leftover>, GitError> {
        for name in [branch, base] {
            let mut git = host_git();
            git.args(["check-ref-format", "--branch", name]);
            finish(git, &["check-ref-format"], &self.at(), None)?;
        }
        let handed = self.run(&[
            "rev-parse",
            "--verify",
            &format!("refs/heads/{branch}^{{commit}}"),
        ])?;
        self.refuse_gitlinks_at(&handed)?;
        let base_tip = self.origin_branch(base);
        let format = self.run(&["rev-parse", "--show-object-format"])?;
        let boolean = |key: &str| {
            self.run(&["config", "--bool", "--get", key])
                .ok()
                .and_then(|v| match v.as_str() {
                    "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                })
        };
        let config = handed_config(
            &format,
            &Facts {
                filemode: boolean("core.filemode"),
                ignorecase: boolean("core.ignorecase"),
                precomposeunicode: boolean("core.precomposeunicode"),
            },
            origin,
        );

        let beside = |what: &str| {
            let name = self
                .mirror
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "slot".into());
            self.mirror
                .with_file_name(format!("{name}.{what}-{}", unique()))
        };
        // What an earlier handover set aside and could not remove.
        let mut left = self.sweep_set_aside(remove);
        let staged = beside("gitdir");
        let built = self.build_gitdir(&staged, branch, base, &handed, base_tip.as_deref(), &config);
        if let Err(e) = built {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(e);
        }
        let old = beside("old");
        std::fs::rename(&self.gitdir, &old).map_err(|e| GitError::Io(self.gitdir.clone(), e))?;
        if let Err(e) = std::fs::rename(&staged, &self.gitdir) {
            // Put the old one back rather than leave the slot with none.
            let _ = std::fs::rename(&old, &self.gitdir);
            let _ = std::fs::remove_dir_all(&staged);
            return Err(GitError::Io(self.gitdir.clone(), e));
        }
        // The new directory stands: what is left of the old one is a warning,
        // never a reason to stop a launch the slot is ready for.
        if let Err(e) = remove(&old) {
            left.push(Leftover {
                path: old,
                why: e.to_string(),
            });
        }
        self.forget_sync()?;
        self.sync()?;
        Ok(left)
    }

    /// Remove every `<slot>.old-<unique>` and `<slot>.gitdir-<unique>` an
    /// earlier handover left beside the mirror ([`remove_set_aside`]), and
    /// return what still could not be. Only names of exactly that shape:
    /// a slot's name holds no `.`, so no other slot's mirror can match.
    /// A directory that cannot be listed is left for the next handover:
    /// nothing reads what is there.
    fn sweep_set_aside(&self, remove: Remover) -> Vec<Leftover> {
        let mut left = Vec::new();
        let (Some(dir), Some(name)) = (
            self.mirror.parent(),
            self.mirror.file_name().and_then(|n| n.to_str()),
        ) else {
            return left;
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return left;
        };
        let prefix = format!("{name}.");
        for entry in entries.flatten() {
            let file = entry.file_name();
            let Some(rest) = file.to_str().and_then(|f| f.strip_prefix(&prefix)) else {
                continue;
            };
            let Some(id) = rest
                .strip_prefix("old-")
                .or_else(|| rest.strip_prefix("gitdir-"))
            else {
                continue;
            };
            if !is_unique(id) {
                continue;
            }
            let path = entry.path();
            if let Err(e) = remove(&path) {
                left.push(Leftover {
                    path,
                    why: e.to_string(),
                });
            }
        }
        left.sort_by(|a, b| a.path.cmp(&b.path));
        left
    }

    /// The new git directory of [`SlotGit::rebuild_gitdir`], at `dir`.
    fn build_gitdir(
        &self,
        dir: &Path,
        branch: &str,
        base: &str,
        handed: &str,
        base_tip: Option<&str>,
        config: &[(String, String)],
    ) -> Result<(), GitError> {
        let io = |path: &Path| {
            let path = path.to_path_buf();
            move |e| GitError::Io(path, e)
        };
        for sub in ["objects/pack", "objects/info", "refs/heads", "refs/tags"] {
            let path = dir.join(sub);
            std::fs::create_dir_all(&path).map_err(io(&path))?;
        }
        let write = |relative: &str, bytes: &[u8]| -> Result<(), GitError> {
            let path = dir.join(relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(io(parent))?;
            }
            std::fs::write(&path, bytes).map_err(io(&path))
        };
        write("HEAD", format!("ref: refs/heads/{branch}\n").as_bytes())?;
        write(
            &format!("refs/heads/{branch}"),
            format!("{handed}\n").as_bytes(),
        )?;
        let mut tips = format!("{handed}\n");
        if let Some(tip) = base_tip {
            write(
                &format!("refs/remotes/origin/{base}"),
                format!("{tip}\n").as_bytes(),
            )?;
            tips.push_str(&format!("{tip}\n"));
        }
        let file = dir.join("config");
        std::fs::write(&file, b"").map_err(io(&file))?;
        for (key, value) in config {
            let args = ["config", "--file"];
            let mut git = host_git();
            git.args(args)
                .arg(&file)
                .args([key.as_str(), value.as_str()]);
            finish(git, &args, &self.at(), None)?;
        }
        let pack = dir.join("objects/pack/pack").display().to_string();
        self.run_with_input(
            &["pack-objects", "--revs", "--quiet", &pack],
            tips.as_bytes(),
        )?;
        Ok(())
    }

    /// Put the slot on its existing branch `branch`, carrying uncommitted
    /// changes the way `git checkout` does and refusing where it would.
    pub fn checkout(&self, branch: &str) -> Result<(), GitError> {
        let target = self.run(&[
            "rev-parse",
            "--verify",
            &format!("refs/heads/{branch}^{{commit}}"),
        ])?;
        // The commit checked out is refused like the one left: the merge
        // would bring its gitlinks into the tree.
        self.refuse_gitlinks_at(&target)?;
        let index = self.fresh_index(true)?;
        self.in_tree(&index, &["read-tree", "-m", "-u", "HEAD", &target])?;
        self.give_index(&index)?;
        self.write_into_slot("HEAD", format!("ref: refs/heads/{branch}\n").as_bytes())?;
        self.forget_sync()?;
        self.sync()
    }

    /// Create `branch` on `start` in the slot and put the slot on it.
    /// `start` must be in the mirror; what the slot does not have of it is
    /// handed to the slot first.
    pub fn create_branch(&self, branch: &str, start: &str) -> Result<(), GitError> {
        let start = self.run(&["rev-parse", "--verify", &format!("{start}^{{commit}}")])?;
        let name = format!("refs/heads/{branch}");
        let mut git = host_git();
        git.args(["check-ref-format", &name]);
        finish(git, &["check-ref-format"], &self.at(), None)?;
        if self.has(&name) {
            return Err(GitError::Failed {
                verb: "branch".into(),
                at: self.at(),
                stderr: format!("{name} already exists"),
            });
        }
        self.give_objects(&[start.as_str()])?;
        self.write_into_slot(&name, format!("{start}\n").as_bytes())?;
        self.forget_sync()?;
        self.sync()?;
        self.checkout(branch)
    }

    /// Bring the slot's own `branch` to `to`, a commit the mirror holds — the
    /// project's base as [`SlotGit::fetch_origin`] last fetched it.
    ///
    /// Only forward: a branch that holds a commit `to` does not have is left
    /// where it is ([`Brought::Diverged`]), since moving it would drop that
    /// commit from every ref. And never the branch the slot is on: moving it
    /// would change `HEAD` under a tree that was not updated with it.
    pub fn bring_branch(&self, branch: &str, to: &str) -> Result<Brought, GitError> {
        let to = self.run(&["rev-parse", "--verify", &format!("{to}^{{commit}}")])?;
        let name = format!("refs/heads/{branch}");
        if self.current_branch()? == branch {
            return Ok(Brought::CheckedOut);
        }
        let from = if self.has(&name) {
            let from = self.run(&["rev-parse", "--verify", &format!("{name}^{{commit}}")])?;
            if from == to {
                return Ok(Brought::Already);
            }
            let ahead = self.run(&["rev-list", "--count", &format!("{to}..{from}")])?;
            if ahead.trim() != "0" {
                return Ok(Brought::Diverged { at: from });
            }
            Some(from)
        } else {
            None
        };
        self.give_objects(&[to.as_str()])?;
        self.write_into_slot(&name, format!("{to}\n").as_bytes())?;
        self.forget_sync()?;
        self.sync()?;
        Ok(match from {
            Some(from) => Brought::Moved { from, to },
            None => Brought::Created { at: to },
        })
    }

    /// Bring the branches of the human's repository at `origin` into the
    /// mirror, and hand them to the slot as its `origin/*`: what
    /// `git fetch origin` did in the slot, without a git there.
    ///
    /// `origin` is the caller's, never read from the slot's configuration,
    /// where an agent could have pointed it anywhere.
    pub fn fetch_origin(&self, origin: &Path) -> Result<Vec<String>, GitError> {
        let spec = format!("+refs/heads/*:{ORIGIN_NS}/*");
        let origin = origin.display().to_string();
        let args = [
            "fetch",
            "--quiet",
            "--no-tags",
            "--prune",
            "--no-write-fetch-head",
            origin.as_str(),
            spec.as_str(),
        ];
        let mut git = self.git();
        git.args(args);
        finish(git, &args, &self.at(), None)?;
        let listed = self.run(&[
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            ORIGIN_NS,
        ])?;
        let branches: Vec<(String, String)> = listed
            .lines()
            .filter_map(|l| l.split_once(' '))
            .filter_map(|(id, name)| {
                let short = name.strip_prefix(ORIGIN_NS)?.strip_prefix('/')?;
                Some((id.to_string(), short.to_string()))
            })
            .collect();
        let tips: Vec<&str> = branches.iter().map(|(id, _)| id.as_str()).collect();
        self.give_objects(&tips)?;
        for (id, short) in &branches {
            self.write_into_slot(
                &format!("refs/remotes/origin/{short}"),
                format!("{id}\n").as_bytes(),
            )?;
        }
        self.forget_sync()?;
        self.sync()?;
        Ok(branches.into_iter().map(|(_, b)| b).collect())
    }

    /// The commit the human's repository had on `branch` at the last
    /// [`SlotGit::fetch_origin`].
    pub fn origin_branch(&self, branch: &str) -> Option<String> {
        self.run(&[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{ORIGIN_NS}/{branch}^{{commit}}"),
        ])
        .ok()
    }

    /// Write into the slot's object store, as one pack, every object
    /// reachable from `tips` that no ref of the slot already reaches.
    fn give_objects(&self, tips: &[&str]) -> Result<(), GitError> {
        if tips.is_empty() {
            return Ok(());
        }
        let mut revs = tips.join("\n");
        revs.push('\n');
        let mirrored = self.run(&[
            "for-each-ref",
            "--format=%(objectname)",
            "refs/heads",
            "refs/remotes",
        ])?;
        for id in mirrored.lines().filter(|l| !l.is_empty()) {
            revs.push_str(&format!("^{id}\n"));
        }
        // Nothing to hand over is no pack at all, rather than an empty one.
        let wanted = self.run_with_input(&["rev-list", "--objects", "--stdin"], revs.as_bytes())?;
        if wanted.is_empty() {
            return Ok(());
        }
        let staging = self.mirror.join(format!("pack-{}", unique()));
        std::fs::create_dir_all(&staging).map_err(|e| GitError::Io(staging.clone(), e))?;
        let base = staging.join("pack");
        let base = base.display().to_string();
        let given = (|| {
            self.run_with_input(
                &["pack-objects", "--revs", "--quiet", &base],
                revs.as_bytes(),
            )?;
            let files: Vec<PathBuf> = std::fs::read_dir(&staging)
                .map_err(|e| GitError::Io(staging.clone(), e))?
                .flatten()
                .map(|e| e.path())
                .collect();
            for file in in_writing_order(files) {
                let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let bytes = std::fs::read(&file).map_err(|e| GitError::Io(file.clone(), e))?;
                self.write_into_slot(&format!("objects/pack/{name}"), &bytes)?;
            }
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&staging);
        given
    }

    /// Hand the slot `nunki`'s index as its own.
    fn give_index(&self, index: &Index) -> Result<(), GitError> {
        let bytes =
            std::fs::read(index.path()).map_err(|e| GitError::Io(index.path().into(), e))?;
        self.write_into_slot("index", &bytes)
    }

    /// Write `bytes` at `relative` under the slot's `.git`, as a file
    /// renamed into place.
    ///
    /// No directory on the way may be a symbolic link: the agent writes this
    /// `.git`, and a link would carry the host's write wherever it points. A
    /// missing directory is made; a link, or anything that is not a
    /// directory, is an error. The rename replaces a link at the last
    /// component rather than writing through it.
    fn write_into_slot(&self, relative: &str, bytes: &[u8]) -> Result<(), GitError> {
        let unsafe_path = |why: String| GitError::Unreadable {
            tree: self.tree.display().to_string(),
            why,
        };
        let parts: Vec<&str> = relative.split('/').collect();
        if parts
            .iter()
            .any(|p| p.is_empty() || *p == "." || *p == "..")
        {
            return Err(unsafe_path(format!("{relative:?} is no path inside .git")));
        }
        let mut dir = self.gitdir.clone();
        for part in &parts[..parts.len() - 1] {
            dir.push(part);
            match std::fs::symlink_metadata(&dir) {
                Ok(m) if m.is_dir() => {}
                Ok(_) => {
                    return Err(unsafe_path(format!(
                        "{} is not a directory, and nunki writes nothing through it",
                        dir.display()
                    )));
                }
                // Missing, or not even looked at: `mkdir` makes a directory or
                // fails, and never follows a link, so its own error is the one
                // worth reporting.
                Err(_) => {
                    std::fs::create_dir(&dir).map_err(|e| GitError::Io(dir.clone(), e))?;
                }
            }
        }
        let last = parts[parts.len() - 1];
        let file = dir.join(last);
        let staged = dir.join(format!(".{last}.nunki-{}", unique()));
        let written = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)
            .and_then(|mut f| f.write_all(bytes).and_then(|()| f.sync_all()));
        if let Err(e) = written {
            let _ = std::fs::remove_file(&staged);
            return Err(GitError::Io(staged, e));
        }
        std::fs::rename(&staged, &file).map_err(|e| {
            let _ = std::fs::remove_file(&staged);
            GitError::Io(file.clone(), e)
        })
    }

    /// Make the next [`SlotGit::sync`] fetch, whatever the record says.
    fn forget_sync(&self) -> Result<(), GitError> {
        let record = self.mirror.join(SYNCED);
        match std::fs::remove_file(&record) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(GitError::Io(record, e)),
        }
    }

    /// Bring the mirror to what the slot's refs say now.
    fn sync(&self) -> Result<(), GitError> {
        let _lock = MirrorLock::take(&self.mirror)?;
        let refs = read_refs(&self.tree, &self.gitdir)?;
        let said = refs.said();
        let record = self.mirror.join(SYNCED);
        if std::fs::read_to_string(&record).is_ok_and(|r| r == said) {
            return Ok(());
        }
        self.init_mirror(refs.format())?;
        self.forget_sync()?;

        let shim = self.mirror.join(format!("shim-{}", unique()));
        let fetched = self.fetch_through(&shim, &refs);
        let _ = std::fs::remove_dir_all(&shim);
        fetched?;
        self.drop_tags()?;

        match &refs.head {
            Head::Branch(name) => self.run(&["symbolic-ref", "HEAD", name])?,
            Head::Detached(id) => self.run(&["update-ref", "--no-deref", "HEAD", id])?,
        };
        std::fs::write(&record, said).map_err(|e| GitError::Io(record, e))
    }

    /// Delete every tag the mirror holds. None comes from a slot any more;
    /// a mirror made by an earlier nunki may still hold the slot's, and a
    /// fetch out of the mirror must find none to follow.
    fn drop_tags(&self) -> Result<(), GitError> {
        let tags = self.run(&["for-each-ref", "--format=%(refname)", "refs/tags"])?;
        let commands: String = tags
            .lines()
            .filter(|l| !l.is_empty())
            .map(|name| format!("delete {name}\n"))
            .collect();
        if commands.is_empty() {
            return Ok(());
        }
        self.run_with_input(&["update-ref", "--stdin"], commands.as_bytes())
            .map(|_| ())
    }

    /// A mirror whose objects are in `format`: made when there is none, and
    /// made again when the slot's repository is no longer in the format it
    /// was mirrored in. Everything in it is the host's, and all of it comes
    /// back from the slot. Its configuration switches submodule descent off
    /// ([`NO_DESCENT`]), set again on every sync so a mirror made before
    /// carries it too.
    fn init_mirror(&self, format: &str) -> Result<(), GitError> {
        let made = self.mirror.join("HEAD").is_file();
        if made && self.run(&["rev-parse", "--show-object-format"])? != format {
            std::fs::remove_dir_all(&self.mirror)
                .map_err(|e| GitError::Io(self.mirror.clone(), e))?;
        }
        if !self.mirror.join("HEAD").is_file() {
            init_bare(&self.mirror, format)?;
        }
        for (key, value) in NO_DESCENT {
            self.run(&["config", key, value])?;
        }
        Ok(())
    }

    /// Fetch into the mirror, from a shim at `shim` that borrows the slot's
    /// objects and holds `refs`, every ref the slot has.
    fn fetch_through(&self, shim: &Path, refs: &Refs) -> Result<(), GitError> {
        self.make_shim(shim, refs.format())?;

        // `-z`: a ref name is a file name the agent chose, and a newline in
        // it must not become a second command.
        let mut commands = Vec::new();
        for (name, id) in &refs.refs {
            commands.extend_from_slice(format!("create {name}\0{id}\0").as_bytes());
        }
        if let Head::Detached(id) = &refs.head {
            commands.extend_from_slice(format!("create refs/slot-head/HEAD\0{id}\0").as_bytes());
        }
        let mut git = host_git();
        git.arg("--git-dir")
            .arg(shim)
            .args(["update-ref", "-z", "--stdin"]);
        finish(git, &["update-ref"], &self.at(), Some(&commands))?;

        self.fetch_from_shim(
            shim,
            &[
                "--prune",
                "+refs/heads/*:refs/heads/*",
                "+refs/remotes/*:refs/remotes/*",
                "+refs/slot-head/*:refs/slot-head/*",
            ],
        )
    }

    /// Make sure the commit `id` is in the mirror, when the slot holds it
    /// though no ref of the slot reaches it any more: a campaign's `HEAD`
    /// before an amend. Fetched through a shim like everything else, so it
    /// is hashed on the way in, and kept under `refs/nunki/kept/`.
    ///
    /// Nothing for a name that is not a full id: what a name means is what
    /// the mirrored refs say.
    pub fn fetch_commit(&self, id: &str) -> Result<(), GitError> {
        if !is_id(id) || self.has(&format!("{id}^{{commit}}")) {
            return Ok(());
        }
        let _lock = MirrorLock::take(&self.mirror)?;
        let format = if id.len() == 64 { "sha256" } else { "sha1" };
        let shim = self.mirror.join(format!("shim-{}", unique()));
        let fetched = self
            .make_shim(&shim, format)
            .and_then(|()| self.fetch_from_shim(&shim, &[&format!("+{id}:refs/nunki/kept/{id}")]));
        let _ = std::fs::remove_dir_all(&shim);
        fetched
    }

    /// A bare repository at `shim` whose objects are the slot's, borrowed:
    /// its configuration is `nunki`'s, its object store an alternate.
    fn make_shim(&self, shim: &Path, format: &str) -> Result<(), GitError> {
        plain_object_store(&self.gitdir.join("objects")).map_err(|refused| match refused {
            Refusal::Planted(path) => GitError::Planted {
                tree: self.tree.display().to_string(),
                slot: self
                    .tree
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "<slot>".to_string()),
                path: path.display().to_string(),
            },
            Refusal::Shaped(why) => GitError::Unreadable {
                tree: self.tree.display().to_string(),
                why,
            },
        })?;
        init_bare(shim, format)?;
        let objects = std::fs::canonicalize(self.gitdir.join("objects")).map_err(|e| {
            GitError::Unreadable {
                tree: self.tree.display().to_string(),
                why: format!("its object store cannot be read: {e}"),
            }
        })?;
        let alternates = shim.join("objects").join("info").join("alternates");
        let line = objects.to_str().ok_or_else(|| GitError::Unreadable {
            tree: self.tree.display().to_string(),
            why: format!("{} is not a path git can be handed", objects.display()),
        })?;
        std::fs::write(&alternates, format!("{line}\n")).map_err(|e| GitError::Io(alternates, e))
    }

    /// Fetch `refspecs` into the mirror from the shim at `shim`.
    fn fetch_from_shim(&self, shim: &Path, refspecs: &[&str]) -> Result<(), GitError> {
        let mut git = self.git();
        git.args([
            // What borrows the slot's object store reads it as data only: a
            // commit-graph or a multi-pack index there could lie about
            // parents or offsets. `index-pack` would catch the result, and
            // these spare it having to.
            "-c",
            "core.commitGraph=false",
            "-c",
            "core.multiPackIndex=false",
            // The shim advertises the slot's refs, and a commit no ref
            // reaches can only be asked for by its id.
            "-c",
            "uploadpack.allowAnySHA1InWant=true",
            "-c",
            "gc.autoDetach=false",
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            "--update-head-ok",
        ])
        .arg(shim)
        .args(refspecs);
        finish(git, &["fetch"], &self.at(), None).map(|_| ())
    }
}

/// Why [`plain_object_store`] refused a slot's object store.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Refusal {
    /// Something inside `objects/` that is neither a file nor a directory:
    /// what [`unplant_objects`] removes.
    Planted(PathBuf),
    /// Anything else: an alternate, `objects` itself not a directory, or a
    /// path that could not be read. Said as it is.
    Shaped(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::Planted(path) => write!(
                f,
                "{} is neither a file nor a directory, and nunki opens nothing else in a \
                 slot's object store",
                path.display()
            ),
            Refusal::Shaped(why) => f.write_str(why),
        }
    }
}

/// Refuse a slot's object store that is not what a clone makes of one, before
/// any git borrows it: why, naming the path, or nothing.
///
/// - an `objects/info/alternates` or `objects/info/http-alternates`: git
///   would follow it, from the shim, into any repository on the host the
///   agent names. A slot is cloned without one, so nothing legitimate has it;
/// - anything in `objects/`, itself included, that is not a plain file or a
///   directory: a FIFO would hang the git that opens it, and a link would
///   lead it out of the slot's `.git`.
///
/// Refused, never filtered: a slot shaped otherwise is not read at all. An
/// entry git removed between the listing that named it and its own look
/// ([`judged`]) is no shape at all, and is passed over.
fn plain_object_store(objects: &Path) -> Result<(), Refusal> {
    // The store itself first: what is wrong with it is said as such, before
    // anything is looked for inside it.
    let mut stack = judged(objects, objects)?;
    for name in ["alternates", "http-alternates"] {
        let path = objects.join("info").join(name);
        if !absent(&std::fs::symlink_metadata(&path)) {
            return Err(Refusal::Shaped(format!(
                "{} exists: a slot borrows no other repository's objects",
                path.display()
            )));
        }
    }
    while let Some(path) = stack.pop() {
        stack.extend(judged(objects, &path)?);
    }
    Ok(())
}

/// Judge one entry of the object store at `objects`, `path`, itself
/// included: what it holds to judge next, nothing for a plain file, or why
/// it is refused.
///
/// Git changes a slot's object store while the host reads it: its automatic
/// maintenance takes `objects/maintenance.lock`, packs loose objects, and
/// removes what it packed. An entry a listing named and that is gone when it
/// is looked at, or a directory gone before its own listing, holds nothing
/// left to judge, and is passed over. Only for what is inside the store:
/// the store itself, absent, is a slot with no objects, and said as such.
fn judged(objects: &Path, path: &Path) -> Result<Vec<PathBuf>, Refusal> {
    let shaped = |e: std::io::Error| Refusal::Shaped(format!("{}: {e}", path.display()));
    let meta = match std::fs::symlink_metadata(path) {
        Err(e) if vanished(objects, path, &e) => return Ok(Vec::new()),
        looked => looked.map_err(shaped)?,
    };
    if meta.is_dir() {
        return listed(objects, path);
    }
    if path == objects {
        // The store itself: removing it would leave the slot with no
        // objects at all, which no reset recovers.
        return Err(Refusal::Shaped(if meta.is_file() {
            format!(
                "{} is not a directory: a slot's object store is one",
                path.display()
            )
        } else {
            Refusal::Planted(path.to_path_buf()).to_string()
        }));
    }
    if !meta.is_file() {
        return Err(Refusal::Planted(path.to_path_buf()));
    }
    Ok(Vec::new())
}

/// The entries of the directory `path` of the object store at `objects`:
/// none when git removed it after it was looked at and before it was
/// listed, unless it is the store itself.
fn listed(objects: &Path, path: &Path) -> Result<Vec<PathBuf>, Refusal> {
    let shaped = |e: std::io::Error| Refusal::Shaped(format!("{}: {e}", path.display()));
    let entries = match std::fs::read_dir(path) {
        Err(e) if vanished(objects, path, &e) => return Ok(Vec::new()),
        read => read.map_err(shaped)?,
    };
    entries
        .map(|entry| entry.map(|e| e.path()).map_err(shaped))
        .collect()
}

/// Whether `failed`, met on `path`, says only that the entry is no longer
/// there: a `NotFound` on anything inside the store at `objects`. On the
/// store itself it says the slot has none.
fn vanished(objects: &Path, path: &Path, failed: &std::io::Error) -> bool {
    path != objects && failed.kind() == std::io::ErrorKind::NotFound
}
/// Remove from the slot at `tree` every entry inside `.git/objects/` that is
/// neither a file nor a directory — what [`GitError::Planted`] refuses — and
/// return them. A link is removed itself, never what it points at.
///
/// What `nunki slot reset` runs before it reads the slot, so that a link an
/// agent left in the object store stops blocking every handover. Git never
/// puts anything but files and directories there, so nothing a clone needs
/// is removed. `objects` itself, when it is not a directory, is left: that
/// slot has no object store to recover, and is said as such when it is read.
///
/// The slot's `.git` may still be mounted in a container while this runs,
/// so no step resolves a path the agent could swap for a link in between:
/// every directory is opened `O_NOFOLLOW | O_DIRECTORY` relative to its
/// parent's descriptor, from the tree down, and every entry is examined
/// (`fstatat`, `AT_SYMLINK_NOFOLLOW`) and removed (`unlinkat`) relative to
/// the descriptor of the directory it was found in. A name is listed by
/// path, which is only a list of candidates: a listing read through a
/// swapped directory names entries that are not in this one, which are
/// skipped.
#[cfg(unix)]
pub fn unplant_objects(tree: &Path) -> Result<Vec<PathBuf>, GitError> {
    use std::os::fd::AsRawFd;
    let io = |path: &Path| {
        let path = path.to_path_buf();
        move |e| GitError::Io(path, e)
    };
    let mut removed = Vec::new();
    let top = at::open_dir(libc::AT_FDCWD, tree).map_err(io(tree))?;
    let gitdir = tree.join(".git");
    let objects = gitdir.join("objects");
    let git_fd = match at::open_dir(top.as_raw_fd(), Path::new(".git")) {
        Ok(fd) => fd,
        Err(_) => return Ok(removed),
    };
    let objects_fd = match at::open_dir(git_fd.as_raw_fd(), Path::new("objects")) {
        Ok(fd) => fd,
        Err(_) => return Ok(removed),
    };
    drop((top, git_fd));
    // Each directory waits by its components under `objects`, never by an
    // open descriptor: an agent can plant directories by the thousand, and
    // a descriptor held for each would fail the walk on the process's
    // limit, the recovery with it. One is reopened when its turn comes,
    // component by component, each parent closed once its child is open,
    // so at most three are open at once: `objects`, one directory, and its
    // child on the way down.
    let mut stack: Vec<Vec<std::ffi::OsString>> = vec![Vec::new()];
    while let Some(components) = stack.pop() {
        let dir = components.iter().fold(objects.clone(), |p, c| p.join(c));
        let fd = at::open_under(&objects_fd, &components).map_err(io(&dir))?;
        let entries = std::fs::read_dir(&dir).map_err(io(&dir))?;
        for entry in entries {
            let name = entry.map_err(io(&dir))?.file_name();
            let path = dir.join(&name);
            match at::kind(fd.as_raw_fd(), Path::new(&name)).map_err(io(&path))? {
                // Not in this directory: the listing came through another.
                None | Some(at::Kind::File) => {}
                Some(at::Kind::Dir) => {
                    let mut below = components.clone();
                    below.push(name);
                    stack.push(below);
                }
                Some(at::Kind::Other) => {
                    at::unlink(fd.as_raw_fd(), Path::new(&name)).map_err(io(&path))?;
                    removed.push(path);
                }
            }
        }
    }
    removed.sort();
    Ok(removed)
}

#[cfg(not(unix))]
pub fn unplant_objects(_tree: &Path) -> Result<Vec<PathBuf>, GitError> {
    Ok(Vec::new())
}

/// The few calls [`unplant_objects`] makes relative to a directory's
/// descriptor rather than by path, so that no link is ever followed.
#[cfg(unix)]
mod at {
    use std::ffi::CString;
    use std::io;
    use std::os::fd::{FromRawFd, OwnedFd, RawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    pub enum Kind {
        Dir,
        File,
        Other,
    }

    fn c(name: &Path) -> io::Result<CString> {
        CString::new(name.as_os_str().as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "a name holding a NUL"))
    }

    /// The directory reached from `from` by `components`, each opened
    /// without following a link and relative to the one before, which is
    /// closed as soon as the next is open. No components: `from` again.
    pub fn open_under(from: &OwnedFd, components: &[std::ffi::OsString]) -> io::Result<OwnedFd> {
        use std::os::fd::AsRawFd;
        let mut here = from.try_clone()?;
        for component in components {
            here = open_dir(here.as_raw_fd(), Path::new(component))?;
        }
        Ok(here)
    }

    /// The directory `name` under `at`, opened without following a link.
    pub fn open_dir(at: RawFd, name: &Path) -> io::Result<OwnedFd> {
        let name = c(name)?;
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        // SAFETY: `name` is a NUL-terminated string that outlives the call,
        // and `at` is `AT_FDCWD` or a descriptor the caller holds open.
        let fd = unsafe { libc::openat(at, name.as_ptr(), flags) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `openat` returned a fresh descriptor nothing else owns.
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }

    /// What `name` under `at` is, the link itself rather than its target;
    /// `None` when there is no such entry.
    pub fn kind(at: RawFd, name: &Path) -> io::Result<Option<Kind>> {
        let name = c(name)?;
        // SAFETY: an all-zero `stat` is a valid value of that plain struct.
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        // SAFETY: `name` outlives the call, `st` is a valid place to write,
        // and `at` is a descriptor the caller holds open.
        let rc = unsafe { libc::fstatat(at, name.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) };
        if rc != 0 {
            let e = io::Error::last_os_error();
            return if e.kind() == io::ErrorKind::NotFound {
                Ok(None)
            } else {
                Err(e)
            };
        }
        Ok(Some(match st.st_mode & libc::S_IFMT {
            libc::S_IFDIR => Kind::Dir,
            libc::S_IFREG => Kind::File,
            _ => Kind::Other,
        }))
    }

    /// Remove the entry `name` under `at` — itself, never a link's target.
    pub fn unlink(at: RawFd, name: &Path) -> io::Result<()> {
        let name = c(name)?;
        // SAFETY: `name` outlives the call, and `at` is a descriptor the
        // caller holds open.
        if unsafe { libc::unlinkat(at, name.as_ptr(), 0) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// The files of a pack in the order they are handed to a slot: the pack
/// before its index. git finds a pack by its index, and must never find one
/// whose pack is not there yet.
fn in_writing_order(mut files: Vec<PathBuf>) -> Vec<PathBuf> {
    files.sort_by_key(|p| p.extension().is_some_and(|x| x == "idx"));
    files
}

/// `git init --bare` with no template: no sample hook, nothing but what git
/// needs.
fn init_bare(dir: &Path, format: &str) -> Result<(), GitError> {
    let mut git = host_git();
    git.args(["init", "--quiet", "--bare", "--template="])
        .arg(format!("--object-format={format}"))
        .arg(dir);
    finish(git, &["init"], &dir.display().to_string(), None).map(|_| ())
}

/// A git that reads no configuration but that of the repository it is
/// handed: not the system's, not the human's global one, none of the
/// caller's `GIT_*` variables, replace objects and grafts off.
fn host_git() -> Command {
    let mut git = Command::new("git");
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            git.env_remove(key);
        }
    }
    git.env("LC_ALL", "C")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", null_device())
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_TERMINAL_PROMPT", "0");
    git
}

/// The file git is pointed at for a global configuration: one that holds
/// nothing, whatever a git version makes of an empty or unopenable path.
fn null_device() -> &'static str {
    if cfg!(windows) { "NUL" } else { "/dev/null" }
}

/// A name no other call of this process, nor another process, picks.
fn unique() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    format!(
        "{}-{}-{nanos}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

/// Whether `id` has the shape [`unique`] gives a name: three runs of digits
/// joined by `-`.
fn is_unique(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// What removes a git directory a handover set aside: [`remove_set_aside`],
/// but for a test of what a failure becomes.
type Remover = fn(&Path) -> std::io::Result<()>;

/// Remove what a handover set aside, whatever modes an agent left on its
/// directories: [`open_up`] first, then `remove_dir_all`, which removes a
/// link itself and never what it points at. Something under a set-aside
/// name that is not a directory is removed as the file or link it is.
fn remove_set_aside(path: &Path) -> std::io::Result<()> {
    if !std::fs::symlink_metadata(path)?.is_dir() {
        return std::fs::remove_file(path);
    }
    open_up(path);
    std::fs::remove_dir_all(path)
}

/// Give the owner read, write and search permission on every directory
/// under `root`, `root` included, following no link: each entry is read
/// with `symlink_metadata`, only a directory is changed or descended, and a
/// link is neither. Best effort: what cannot be changed is left for the
/// removal to report.
///
/// The mode is set by path, between a `symlink_metadata` and a `chmod`
/// that would follow a link put there in between. Nothing can put one: the
/// directory was moved beside the mirror, which no container mounts, and
/// the slot's agent was taken down before the handover began.
#[cfg(unix)]
fn open_up(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(meta) = std::fs::symlink_metadata(&dir) else {
            continue;
        };
        if !meta.is_dir() {
            continue;
        }
        let mode = meta.permissions().mode();
        if mode & 0o700 != 0o700 {
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode | 0o700));
        }
        if let Ok(entries) = std::fs::read_dir(&dir) {
            stack.extend(entries.flatten().map(|e| e.path()));
        }
    }
}

#[cfg(not(unix))]
fn open_up(_root: &Path) {}

/// An index file of one call's own, in the mirror.
struct Index(PathBuf);

impl Index {
    fn new(mirror: &Path) -> Self {
        Self(mirror.join(format!("index-{}", unique())))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Index {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// One sync of a mirror at a time.
struct MirrorLock(PathBuf);

impl MirrorLock {
    /// How long a lock may be held before it is taken for a crashed
    /// process's.
    const STALE: std::time::Duration = std::time::Duration::from_secs(300);
    const WAIT: std::time::Duration = std::time::Duration::from_secs(60);

    fn take(mirror: &Path) -> Result<Self, GitError> {
        Self::take_within(mirror, Self::STALE, Self::WAIT)
    }

    /// [`MirrorLock::take`], with a lock older than `stale` taken for a
    /// crashed process's, and `wait` the longest it waits for a live one.
    fn take_within(
        mirror: &Path,
        stale: std::time::Duration,
        wait: std::time::Duration,
    ) -> Result<Self, GitError> {
        // Beside the mirror rather than in it: a mirror made again is
        // removed whole, under this lock.
        let mut name = mirror.file_name().unwrap_or_default().to_os_string();
        name.push(".lock");
        let file = mirror.with_file_name(name);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| GitError::Io(parent.to_path_buf(), e))?;
        }
        let started = std::time::Instant::now();
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&file)
            {
                Ok(_) => return Ok(Self(file)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::metadata(&file)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|age| beyond(age, stale));
                    if stale {
                        let _ = std::fs::remove_file(&file);
                        continue;
                    }
                    if beyond(started.elapsed(), wait) {
                        return Err(GitError::Io(file, e));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                Err(e) => return Err(GitError::Io(file, e)),
            }
        }
    }
}

/// Whether `spent` has gone past `limit`: a lock exactly `limit` old is not
/// yet stale, and a wait exactly `limit` long is not yet spent.
fn beyond(spent: std::time::Duration, limit: std::time::Duration) -> bool {
    spent > limit
}

impl Drop for MirrorLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

impl Refs {
    /// The object format the ids are in: SHA-256 for 64 digits, SHA-1
    /// otherwise — and for a repository with no ref at all.
    fn format(&self) -> &'static str {
        let digits = match &self.head {
            Head::Detached(id) => Some(id.len()),
            Head::Branch(_) => self.refs.values().next().map(String::len),
        };
        if digits == Some(64) { "sha256" } else { "sha1" }
    }

    /// The record [`SYNCED`] holds: one line per ref, `HEAD` first.
    fn said(&self) -> String {
        let mut out = match &self.head {
            Head::Branch(name) => format!("HEAD ref {name}\n"),
            Head::Detached(id) => format!("HEAD {id}\n"),
        };
        for (name, id) in &self.refs {
            out.push_str(&format!("{id} {name}\n"));
        }
        out
    }
}

/// The namespaces of a slot's refs the mirror holds. `refs/replace/` is not
/// among them, and never will be; nor is `refs/tags/`: a tag the agent
/// named after a branch would shadow it wherever it went, and nunki takes
/// from a slot exactly the refs it names (security round 2).
const MIRRORED: [&str; 2] = ["refs/heads/", "refs/remotes/"];

/// How many times the refs of a slot are read before the read says it never
/// got a stable view ([`GitError::Unsettled`]). Git moves a ref in a few
/// file operations — a lock written and renamed, a `packed-refs` rewritten
/// and a loose file removed — so a read that met one meets it again only
/// under a git that never stops.
const REF_READS: u32 = 8;

/// Read a slot's refs from its files, the way git stores them in a clone:
/// `HEAD`, the loose refs, then `packed-refs`, under the loose ones.
///
/// Git may be moving them meanwhile: `pack-refs` writes a new `packed-refs`
/// then removes the loose files it packed, and a ref deleted and made again
/// leaves `packed-refs` rewritten and a loose file written. The loose refs
/// are read first, as git reads them, so that a ref packed after they were
/// listed is in the `packed-refs` read after. A read is kept only when
/// `packed-refs` is the same file before the loose refs were read and after
/// it was read, and when no loose ref listed was gone at its own look;
/// otherwise it is played again, [`REF_READS`] times at most, and then said
/// for what it is: no stable view, never a slot shaped wrong, and never a
/// part of the refs read as the whole.
fn read_refs(tree: &Path, gitdir: &Path) -> Result<Refs, GitError> {
    read_refs_with(tree, gitdir, &mut || {})
}

/// [`read_refs`], with `between` played in each read after the loose refs
/// are read and before `packed-refs` is: the seam through which a test moves
/// a ref there.
fn read_refs_with(tree: &Path, gitdir: &Path, between: &mut dyn FnMut()) -> Result<Refs, GitError> {
    settled(REF_READS, || read_refs_once(gitdir, between)).map_err(|unread| match unread {
        Unread::Wrong(why) => GitError::Unreadable {
            tree: tree.display().to_string(),
            why,
        },
        Unread::Unsettled { tries, why } => GitError::Unsettled {
            tree: tree.display().to_string(),
            tries,
            why,
        },
    })
}

/// Why one read of a slot's files did not answer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Read {
    /// What was read is not what git makes: the slot is shaped wrong.
    Wrong(String),
    /// Something moved while it was read: no answer either way.
    Moved(String),
}

/// Why a read played again until it settled did not answer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Unread {
    /// One of the reads found the slot shaped wrong.
    Wrong(String),
    /// Every one of `tries` reads met something moving, the last as `why`.
    Unsettled { tries: u32, why: String },
}

/// Play `read` until it answers, `tries` times at most: a read that found
/// something wrong is the answer at once, one that met something moving is
/// played again.
fn settled<T>(tries: u32, mut read: impl FnMut() -> Result<T, Read>) -> Result<T, Unread> {
    let mut why = String::new();
    for _ in 0..tries {
        match read() {
            Ok(answer) => return Ok(answer),
            Err(Read::Wrong(wrong)) => return Err(Unread::Wrong(wrong)),
            Err(Read::Moved(moved)) => why = moved,
        }
    }
    Err(Unread::Unsettled { tries, why })
}

/// One read of a slot's refs ([`read_refs`]).
fn read_refs_once(gitdir: &Path, between: &mut dyn FnMut()) -> Result<Refs, Read> {
    let wrong = |why: String| Read::Wrong(why);
    let head_file = gitdir.join("HEAD");
    // `HEAD` is renamed into place, never removed: absent, it is wrong.
    let head = regular_file(&head_file, REF_FILE_LIMIT).map_err(|r| match r {
        Read::Moved(why) | Read::Wrong(why) => Read::Wrong(why),
    })?;
    let head = head.trim();
    let head = match head.strip_prefix("ref:") {
        Some(name) if name.trim().starts_with("refs/heads/") => {
            Head::Branch(name.trim().to_string())
        }
        Some(name) => {
            return Err(wrong(format!(
                "HEAD points at {:?}, which is not a branch",
                name.trim()
            )));
        }
        None if is_id(head) => Head::Detached(head.to_string()),
        None => {
            return Err(wrong(format!("HEAD holds {head:?}, which is no commit id")));
        }
    };

    let packed = gitdir.join("packed-refs");
    let before = identity(&packed).map_err(wrong)?;
    let mut loose_refs = BTreeMap::new();
    for ns in MIRRORED {
        let ns = ns.trim_end_matches('/');
        for dir in [gitdir.join("refs"), gitdir.join(ns)] {
            if std::fs::symlink_metadata(&dir).is_ok_and(|m| !m.is_dir()) {
                return Err(wrong(format!(
                    "{} is not a directory, and nunki follows no link in a slot's .git",
                    dir.display()
                )));
            }
        }
        loose(gitdir, &gitdir.join(ns), ns, false, &mut loose_refs)?;
    }
    between();

    let mut refs = BTreeMap::new();
    // Absent only when the look says so: any other answer is said, rather
    // than a slot looking packless.
    let text = match regular_file(&packed, PACKED_REFS_LIMIT) {
        Err(Read::Moved(_)) => String::new(),
        read => read?,
    };
    let after = identity(&packed).map_err(wrong)?;
    if before != after {
        return Err(Read::Moved(format!(
            "{} was rewritten while the refs were read",
            packed.display()
        )));
    }
    for line in text.lines() {
        if line.starts_with('#') || line.starts_with('^') || line.trim().is_empty() {
            continue;
        }
        let Some((id, name)) = line.split_once(' ') else {
            return Err(wrong(format!("packed-refs holds {line:?}")));
        };
        if !is_id(id) {
            return Err(wrong(format!("packed-refs holds {line:?}")));
        }
        if MIRRORED.iter().any(|ns| name.starts_with(ns)) {
            refs.insert(name.to_string(), id.to_string());
        }
    }
    refs.extend(loose_refs);

    for name in refs.keys() {
        if name.chars().any(|c| c.is_control() || c == ' ') {
            return Err(wrong(format!("a ref is named {name:?}")));
        }
    }
    let lengths: std::collections::BTreeSet<usize> = refs
        .values()
        .chain(match &head {
            Head::Detached(id) => Some(id),
            Head::Branch(_) => None,
        })
        .map(String::len)
        .collect();
    if lengths.len() > 1 {
        return Err(wrong("its refs mix SHA-1 and SHA-256 ids".to_string()));
    }
    Ok(Refs { head, refs })
}

/// What tells one `packed-refs` from the next: git never writes the file in
/// place, it renames a new one over it, so a rewrite is a new inode — with,
/// in the rare case the number is reused, its own size and times. `None`
/// when there is none.
fn identity(path: &Path) -> Result<Option<Vec<i128>>, String> {
    let meta = match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        looked => looked.map_err(|e| format!("{}: {e}", path.display()))?,
    };
    #[cfg(unix)]
    let said = {
        use std::os::unix::fs::MetadataExt as _;
        vec![
            i128::from(meta.dev()),
            i128::from(meta.ino()),
            i128::from(meta.size()),
            i128::from(meta.mtime()),
            i128::from(meta.mtime_nsec()),
            i128::from(meta.ctime()),
            i128::from(meta.ctime_nsec()),
        ]
    };
    #[cfg(not(unix))]
    let said = vec![
        i128::from(meta.len()),
        meta.modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(-1, |d| d.as_nanos() as i128),
    ];
    Ok(Some(said))
}

/// The loose refs under `dir`, named from `prefix`. `listed` when a listing
/// named `dir`: then it gone is git moving it, where a namespace the slot
/// never had is only empty.
fn loose(
    gitdir: &Path,
    dir: &Path,
    prefix: &str,
    listed: bool,
    refs: &mut BTreeMap<String, String>,
) -> Result<(), Read> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return match listed {
                true => Err(gone(dir)),
                false => Ok(()),
            };
        }
        Err(e) => return Err(Read::Wrong(format!("{}: {e}", dir.display()))),
    };
    for entry in entries {
        let entry = entry.map_err(|e| Read::Wrong(format!("{}: {e}", dir.display())))?;
        let path = entry.path();
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            return Err(Read::Wrong(format!(
                "{} is not a name a ref can have",
                path.display()
            )));
        };
        loose_ref(gitdir, &path, &format!("{prefix}/{name}"), refs)?;
    }
    Ok(())
}

/// The loose ref, or the directory of them, at `path`, named `full`, which
/// a listing named. Gone when it is looked at, it was moved by git — packed
/// or deleted — and the read has no stable view; a lock gone is only git
/// done with it.
fn loose_ref(
    gitdir: &Path,
    path: &Path,
    full: &str,
    refs: &mut BTreeMap<String, String>,
) -> Result<(), Read> {
    let meta = match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return match full.ends_with(".lock") {
                true => Ok(()),
                false => Err(gone(path)),
            };
        }
        looked => looked.map_err(|e| Read::Wrong(format!("{}: {e}", path.display())))?,
    };
    if meta.is_dir() {
        return loose(gitdir, path, full, true, refs);
    }
    if full.ends_with(".lock") {
        return Ok(());
    }
    let text = regular_file(path, REF_FILE_LIMIT)?;
    let text = text.trim();
    if text.starts_with("ref:") {
        // A symbolic ref — `origin/HEAD`, as a clone writes it. What it
        // points at is mirrored under its own name.
        return Ok(());
    }
    if !is_id(text) {
        return Err(Read::Wrong(format!(
            "{} holds {text:?}, which is no object id",
            path.strip_prefix(gitdir).unwrap_or(path).display()
        )));
    }
    refs.insert(full.to_string(), text.to_string());
    Ok(())
}

/// A loose ref, or a directory of them, listed and gone when looked at.
fn gone(path: &Path) -> Read {
    Read::Moved(format!(
        "{} was listed and is gone: git moved it while nunki read it",
        path.display()
    ))
}

/// The most a slot's `HEAD`, or one of its loose refs, may hold: an id or a
/// `ref: <name>` line, with room to spare.
const REF_FILE_LIMIT: u64 = 4096;

/// The most a slot's `packed-refs` may hold: a line of about a hundred bytes
/// per ref, for hundreds of thousands of refs.
const PACKED_REFS_LIMIT: u64 = 64 << 20;

/// The content of `path`, refused when it is anything but a regular file,
/// or when it holds more than `limit` bytes: the agent writes these files,
/// and the host reads them whole. Not there when it is looked at or opened
/// is [`Read::Moved`]: what that means is the caller's to say.
fn regular_file(path: &Path, limit: u64) -> Result<String, Read> {
    use std::io::Read as _;
    let said = |e: std::io::Error| {
        let why = format!("{}: {e}", path.display());
        match e.kind() {
            std::io::ErrorKind::NotFound => Read::Moved(why),
            _ => Read::Wrong(why),
        }
    };
    let meta = std::fs::symlink_metadata(path).map_err(said)?;
    if !meta.is_file() {
        return Err(Read::Wrong(format!(
            "{} is not a regular file, and nunki follows no link in a slot's .git",
            path.display()
        )));
    }
    // Never more than `limit` and one byte read, however large the file is
    // or grows to.
    let mut text = String::new();
    std::fs::File::open(path)
        .map_err(said)?
        .take(limit + 1)
        .read_to_string(&mut text)
        .map_err(|e| Read::Wrong(format!("{}: {e}", path.display())))?;
    if text.len() as u64 > limit {
        return Err(Read::Wrong(format!(
            "{} holds more than {limit} bytes, more than any such file of git's",
            path.display()
        )));
    }
    Ok(text)
}

/// Whether a look at a file of a slot's `.git` found it absent: only a
/// `NotFound` says so. Any other failure is no proof of absence, and the
/// file is read so that the read reports it.
fn absent<T>(looked: &std::io::Result<T>) -> bool {
    matches!(looked, Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// A full object id, as git writes one: SHA-1 or SHA-256.
fn is_id(text: &str) -> bool {
    (text.len() == 40 || text.len() == 64)
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// What the filesystem under a slot is, as git found it when it made the
/// mirror ([`SlotGit::rebuild_gitdir`]): read from the mirror's own
/// configuration, which no run writes, never from the slot's. `None` where
/// git wrote nothing, and then nothing is written either.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Facts {
    pub filemode: Option<bool>,
    pub ignorecase: Option<bool>,
    pub precomposeunicode: Option<bool>,
}

/// The configuration of a rebuilt slot ([`SlotGit::rebuild_gitdir`]): a
/// closed list, each value nunki's.
///
/// - `core.repositoryformatversion`, and `extensions.objectformat` for a
///   sha256 repository: what the mirror's object format requires;
/// - `core.bare` and `core.logallrefupdates`, as a clone sets them;
/// - `core.filemode`, `core.ignorecase` and `core.precomposeunicode`, as
///   booleans, from [`Facts`]: without the last two, git misreads a tree on
///   a case-insensitive or decomposing filesystem;
/// - `remote.origin.url`, the human's repository as the caller names it,
///   which no container holds, with the default refspec.
///
/// Nothing else: no hooks path, alias, filter, driver, include, editor,
/// pager, helper, `fsmonitor` nor `sshCommand` can be in it.
pub fn handed_config(format: &str, facts: &Facts, origin: &Path) -> Vec<(String, String)> {
    let sha256 = format == "sha256";
    let mut kept = vec![(
        "core.repositoryformatversion".to_string(),
        if sha256 { "1" } else { "0" }.to_string(),
    )];
    let flag = |b: bool| if b { "true" } else { "false" }.to_string();
    kept.push((
        "core.filemode".to_string(),
        flag(facts.filemode.unwrap_or(true)),
    ));
    kept.push(("core.bare".to_string(), "false".to_string()));
    kept.push(("core.logallrefupdates".to_string(), "true".to_string()));
    if let Some(b) = facts.ignorecase {
        kept.push(("core.ignorecase".to_string(), flag(b)));
    }
    if let Some(b) = facts.precomposeunicode {
        kept.push(("core.precomposeunicode".to_string(), flag(b)));
    }
    if sha256 {
        kept.push(("extensions.objectformat".to_string(), "sha256".to_string()));
    }
    kept.push((
        "remote.origin.url".to_string(),
        origin.display().to_string(),
    ));
    kept.push((
        "remote.origin.fetch".to_string(),
        "+refs/heads/*:refs/remotes/origin/*".to_string(),
    ));
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn slot_in(dir: &Path) -> SlotGit {
        let tree = dir.join("slot");
        std::fs::create_dir_all(tree.join(".git")).unwrap();
        SlotGit {
            gitdir: tree.join(".git"),
            mirror: mirror_of(&tree),
            tree,
        }
    }

    /// A plain git for building a slot, scrubbed of the caller's `GIT_*`.
    fn plain_git(at: &Path, args: &[&str]) -> String {
        let mut git = host_git();
        git.env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.com")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.com")
            .arg("-C")
            .arg(at)
            .args(args);
        let out = git.output().unwrap();
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A slot whose commit holds a gitlink at `sub`, and whose tree holds at
    /// `sub/.git` a repository that leaves `markers/fsmonitor` when its
    /// `core.fsmonitor` runs, and `markers/hook` when its
    /// `post-index-change` hook does.
    fn slot_with_a_submodule(dir: &Path) -> (PathBuf, PathBuf) {
        let markers = dir.join("markers");
        std::fs::create_dir_all(&markers).unwrap();
        // Through the helper, not `std::fs::write` and not `std::fs::copy`:
        // either leaves a descriptor open for writing that a fork on another
        // thread inherits, and git then fails to run the script (`ETXTBSY`).
        let script = |name: &str, path: PathBuf| {
            crate::testing::write_program(
                &path,
                format!("#!/bin/sh\ntouch '{}'\n", markers.join(name).display()),
            );
            path
        };
        let tree = dir.join("slots").join("one");
        std::fs::create_dir_all(&tree).unwrap();
        plain_git(&tree, &["init", "-q", "-b", "mission/x"]);
        std::fs::write(tree.join("f"), "x\n").unwrap();
        plain_git(&tree, &["add", "f"]);
        plain_git(&tree, &["commit", "-qm", "a"]);
        let sub = tree.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        plain_git(&sub, &["init", "-q"]);
        plain_git(&sub, &["commit", "-q", "--allow-empty", "-m", "s"]);
        plain_git(&tree, &["add", "sub"]);
        plain_git(&tree, &["commit", "-qm", "a gitlink"]);
        let fsmonitor = script("fsmonitor", dir.join("fsmonitor.sh"));
        plain_git(
            &sub,
            &["config", "core.fsmonitor", &fsmonitor.display().to_string()],
        );
        script("hook", sub.join(".git/hooks/post-index-change"));
        (tree, markers)
    }

    fn ran(markers: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(markers)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// The control: a plain `git status` in that slot runs both.
    #[test]
    fn a_submodule_runs_its_own_configuration_for_a_plain_status() {
        let dir = tempfile::tempdir().unwrap();
        let (tree, markers) = slot_with_a_submodule(dir.path());
        plain_git(&tree, &["status", "--porcelain"]);
        assert_eq!(ran(&markers), ["fsmonitor", "hook"]);
    }

    /// The second layer alone: with the structural refusal out of the way,
    /// every work-tree verb `nunki` runs, as it runs it, starts nothing in
    /// the submodule — submodule descent is off. A plain `status`, which
    /// `nunki` no longer runs but which is the verb that does descend (a
    /// plain git in this slot runs both markers), is played too: it is what
    /// shows the configuration holds, should a descending verb ever be added.
    #[test]
    fn with_descent_off_no_work_tree_verb_starts_a_git_in_a_submodule() {
        let dir = tempfile::tempdir().unwrap();
        let (tree, markers) = slot_with_a_submodule(dir.path());
        let slot = SlotGit::open(&tree).unwrap();
        for args in [
            &["status", "--porcelain"][..],
            UNTRACKED,
            &["update-index", "-q", "--refresh"][..],
            &["read-tree", "-m", "-u", "HEAD", "HEAD"][..],
            &["read-tree", "--reset", "-u", "HEAD"][..],
            &["clean", "-qxdff"][..],
        ] {
            let index = slot.fresh_index(false).unwrap();
            let mut git = slot.git_in_tree_unchecked(&index);
            git.args(args);
            let _ = git.output().unwrap();
            assert_eq!(ran(&markers), Vec::<String>::new(), "{args:?}");
        }
    }

    /// The first layer: a commit or an index holding a gitlink is refused,
    /// naming its path, before any work-tree verb runs.
    #[test]
    fn a_gitlink_is_refused_before_any_work_tree_verb() {
        let dir = tempfile::tempdir().unwrap();
        let (tree, markers) = slot_with_a_submodule(dir.path());
        let slot = SlotGit::open(&tree).unwrap();
        let index = slot.fresh_index(false).unwrap();
        for verb in WORK_TREE_VERBS {
            let err = slot.in_tree(&index, &[verb]).unwrap_err();
            assert!(
                matches!(&err, GitError::Gitlink { path, .. } if path == "sub"),
                "{verb}: {err:?}"
            );
        }
        let err = slot.refuse_gitlinks_at("HEAD").unwrap_err();
        assert!(matches!(&err, GitError::Gitlink { path, .. } if path == "sub"));
        assert!(slot.refuse_gitlinks_at("HEAD^").is_ok());
        assert_eq!(slot.gitlinks().unwrap(), ["sub"]);
        assert_eq!(ran(&markers), Vec::<String>::new());
    }

    /// The closed list: what `nunki` may run with a slot's tree as work
    /// tree, and nothing else — a verb off the list is refused unrun.
    #[test]
    fn only_the_listed_verbs_run_with_a_slots_tree_as_work_tree() {
        assert_eq!(
            WORK_TREE_VERBS,
            ["ls-files", "read-tree", "update-index", "clean"]
        );
        let dir = tempfile::tempdir().unwrap();
        let tree = dir.path().join("slots").join("one");
        std::fs::create_dir_all(&tree).unwrap();
        plain_git(&tree, &["init", "-q", "-b", "mission/x"]);
        plain_git(&tree, &["commit", "-q", "--allow-empty", "-m", "a"]);
        let slot = SlotGit::open(&tree).unwrap();
        let index = slot.fresh_index(false).unwrap();
        for verb in [
            "status",
            "grep",
            "checkout",
            "reset",
            "diff",
            "submodule",
            "",
        ] {
            let err = slot.in_tree(&index, &[verb]).unwrap_err();
            assert!(err.to_string().contains("nunki runs no"), "{verb}: {err}");
        }
        assert_eq!(slot.in_tree(&index, UNTRACKED).unwrap(), "");
    }

    /// Descent is off in the mirror's own configuration too, and on every
    /// work-tree command line.
    #[test]
    fn descent_is_off_in_the_mirror_and_on_the_command_line() {
        assert_eq!(
            NO_DESCENT,
            [
                ("diff.ignoreSubmodules", "all"),
                ("submodule.recurse", "false")
            ]
        );
        let dir = tempfile::tempdir().unwrap();
        let (tree, _) = slot_with_a_submodule(dir.path());
        let slot = SlotGit::open(&tree).unwrap();
        for (key, value) in NO_DESCENT {
            assert_eq!(slot.run(&["config", key]).unwrap(), *value);
        }
        let index = Index::new(&slot.mirror);
        let git = slot.git_in_tree_unchecked(&index);
        let args: Vec<String> = git
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        for (key, value) in NO_DESCENT {
            assert!(args.contains(&format!("{key}={value}")), "{args:?}");
        }
    }

    #[test]
    fn gitlinks_are_read_from_a_listing_by_their_mode() {
        // As `ls-tree -r -z` and `ls-files --stage -z` print them.
        let listed = [
            "100644 blob aa\tf",
            "160000 commit bb\tsub",
            "040000 tree cc\td",
            "160000 bb 0\ta b/c",
            "",
        ]
        .join("\0");
        assert_eq!(gitlinks_in(&listed), ["sub", "a b/c"]);
        assert_eq!(gitlinks_in(""), Vec::<String>::new());
    }

    /// An object store the agent shaped otherwise than a clone does is
    /// refused, naming the path: an alternate of its own, a FIFO, a link.
    #[test]
    fn an_object_store_not_shaped_like_a_clones_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let objects = dir.path().join("objects");
        std::fs::create_dir_all(objects.join("info")).unwrap();
        std::fs::create_dir_all(objects.join("pack")).unwrap();
        std::fs::write(objects.join("pack").join("pack-a.pack"), "").unwrap();
        assert_eq!(plain_object_store(&objects), Ok(()));

        for name in ["alternates", "http-alternates"] {
            let path = objects.join("info").join(name);
            std::fs::write(&path, "/elsewhere\n").unwrap();
            let why = plain_object_store(&objects).unwrap_err().to_string();
            assert!(why.contains(&path.display().to_string()), "{why}");
            std::fs::remove_file(&path).unwrap();
        }

        let fifo = objects.join("pack").join("pack-b.idx");
        let made = Command::new("mkfifo").arg(&fifo).status().unwrap();
        assert!(made.success());
        let why = plain_object_store(&objects).unwrap_err().to_string();
        assert!(
            why.contains("pack-b.idx is neither a file nor a directory"),
            "{why}"
        );
        std::fs::remove_file(&fifo).unwrap();

        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(outside, objects.join("ab")).unwrap();
        let why = plain_object_store(&objects).unwrap_err().to_string();
        assert!(
            why.contains("ab is neither a file nor a directory"),
            "{why}"
        );
        std::fs::remove_file(objects.join("ab")).unwrap();

        std::fs::rename(&objects, dir.path().join("moved")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("moved"), &objects).unwrap();
        let why = plain_object_store(&objects).unwrap_err().to_string();
        assert!(
            why.contains("objects is neither a file nor a directory"),
            "{why}"
        );
    }

    /// An entry a listing of the store named and git removed before it was
    /// looked at — a file, or a directory gone before its own listing — is
    /// nothing left to judge: passed over, never a slot shaped wrong.
    #[test]
    fn an_entry_gone_from_the_object_store_when_judged_is_passed_over() {
        let dir = tempfile::tempdir().unwrap();
        let objects = dir.path().join("objects");
        let loose = objects.join("ff");
        std::fs::create_dir_all(&loose).unwrap();
        let lock = objects.join("maintenance.lock");
        std::fs::write(&lock, "").unwrap();
        let object = loose.join("0".repeat(38));
        std::fs::write(&object, "").unwrap();

        let mut names = judged(&objects, &objects).unwrap();
        names.sort();
        assert_eq!(names, [loose.clone(), lock.clone()]);
        assert_eq!(judged(&objects, &loose), Ok(vec![object.clone()]));
        assert_eq!(judged(&objects, &lock), Ok(Vec::new()));

        // Listed, then gone when looked at.
        std::fs::remove_file(&lock).unwrap();
        assert_eq!(judged(&objects, &lock), Ok(Vec::new()));
        // Looked at as a directory, then gone before its own listing.
        std::fs::remove_file(&object).unwrap();
        std::fs::remove_dir(&loose).unwrap();
        assert_eq!(listed(&objects, &loose), Ok(Vec::new()));
        assert_eq!(judged(&objects, &loose), Ok(Vec::new()));
    }

    /// The store itself, absent, is no entry that vanished: a slot with no
    /// objects, refused naming the path, whichever look meets the absence;
    /// and so is a file where the store should be.
    #[test]
    fn an_object_store_that_is_not_there_or_no_directory_is_still_refused() {
        let dir = tempfile::tempdir().unwrap();
        let objects = dir.path().join("objects");
        let named = |refused: Result<Vec<PathBuf>, Refusal>| match refused {
            Err(Refusal::Shaped(why)) => {
                assert!(why.contains(&objects.display().to_string()), "{why}");
                assert!(why.contains("No such file"), "{why}");
            }
            other => panic!("{other:?}"),
        };
        named(judged(&objects, &objects));
        named(listed(&objects, &objects));
        assert!(matches!(
            plain_object_store(&objects),
            Err(Refusal::Shaped(_))
        ));

        // A file where the store should be is no store either.
        std::fs::write(&objects, "").unwrap();
        let refused = Err(Refusal::Shaped(format!(
            "{} is not a directory: a slot's object store is one",
            objects.display()
        )));
        assert_eq!(judged(&objects, &objects), refused);
        assert_eq!(plain_object_store(&objects), refused.map(|_| ()));
    }

    /// Git's maintenance takes and drops `objects/maintenance.lock`, and
    /// removes loose objects' directories once it has packed them, while the
    /// host walks the store: the walk stays a yes, however the two meet.
    /// Supporting evidence, bounded to a second: the deterministic proof is
    /// `an_entry_gone_from_the_object_store_when_judged_is_passed_over`.
    #[test]
    fn a_store_git_churns_while_it_is_walked_is_still_plain() {
        let dir = tempfile::tempdir().unwrap();
        let objects = dir.path().join("objects");
        std::fs::create_dir_all(objects.join("info")).unwrap();
        std::fs::create_dir_all(objects.join("pack")).unwrap();
        for n in 0..64 {
            let loose = objects.join(format!("{n:02x}"));
            std::fs::create_dir_all(&loose).unwrap();
            std::fs::write(loose.join("0".repeat(38)), "").unwrap();
        }

        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let churn = {
            let stop = stop.clone();
            let objects = objects.clone();
            std::thread::spawn(move || {
                let lock = objects.join("maintenance.lock");
                let loose = objects.join("ff");
                let object = loose.join("0".repeat(38));
                while !stop.load(Ordering::Relaxed) {
                    let _ = std::fs::write(&lock, "");
                    let _ = std::fs::create_dir(&loose);
                    let _ = std::fs::write(&object, "");
                    let _ = std::fs::remove_file(&lock);
                    let _ = std::fs::remove_file(&object);
                    let _ = std::fs::remove_dir(&loose);
                }
            })
        };
        let (mut walks, mut refused) = (0u32, Vec::new());
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(1) {
            walks += 1;
            if let Err(why) = plain_object_store(&objects) {
                refused.push(why.to_string());
            }
        }
        stop.store(true, Ordering::Relaxed);
        churn.join().unwrap();
        assert!(
            refused.is_empty(),
            "{} of {walks} walks refused, first: {}",
            refused.len(),
            refused[0]
        );
    }

    /// A `.git` holding `HEAD` on `main`, loose, and `packed` in a
    /// `packed-refs`, as a clone leaves them: what the refs tests read.
    fn refs_gitdir(dir: &Path) -> PathBuf {
        let gitdir = dir.join(".git");
        std::fs::create_dir_all(gitdir.join("refs/heads")).unwrap();
        std::fs::write(gitdir.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(
            gitdir.join("refs/heads/main"),
            format!("{}\n", "a".repeat(40)),
        )
        .unwrap();
        pack(&gitdir, &[("refs/heads/packed", &"b".repeat(40))]);
        gitdir
    }

    /// Write `packed-refs` as git does: whole, into its lock, then renamed.
    fn pack(gitdir: &Path, refs: &[(&str, &str)]) {
        let mut text = "# pack-refs with: peeled fully-peeled sorted \n".to_string();
        for (name, id) in refs {
            text.push_str(&format!("{id} {name}\n"));
        }
        let lock = gitdir.join("packed-refs.lock");
        std::fs::write(&lock, text).unwrap();
        std::fs::rename(&lock, gitdir.join("packed-refs")).unwrap();
    }

    /// Write the loose ref `name` as git does: into its lock, then renamed.
    fn update(gitdir: &Path, name: &str, id: &str) {
        let lock = gitdir.join(format!("{name}.lock"));
        std::fs::write(&lock, format!("{id}\n")).unwrap();
        std::fs::rename(&lock, gitdir.join(name)).unwrap();
    }

    /// A slot with no `packed-refs` — none written yet, or none left — has
    /// only its loose refs, read as the whole.
    #[test]
    fn a_slot_with_no_packed_refs_is_read_from_its_loose_refs() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        std::fs::remove_file(gitdir.join("packed-refs")).unwrap();
        let refs = read_refs(dir.path(), &gitdir).unwrap();
        assert_eq!(
            refs.refs,
            BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))])
        );
        assert_eq!(refs.head, Head::Branch("refs/heads/main".to_string()));
    }

    /// A ref both loose and packed is read at its loose id, as git reads
    /// it: git updates a packed ref by writing it loose, and leaves the
    /// packed line as it was.
    #[test]
    fn a_loose_ref_wins_over_its_packed_line() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        update(&gitdir, "refs/heads/packed", &"e".repeat(40));
        let refs = read_refs(dir.path(), &gitdir).unwrap();
        assert_eq!(refs.refs.get("refs/heads/packed"), Some(&"e".repeat(40)));
    }

    /// `pack-refs` packs a loose ref between the read of the loose refs and
    /// the read of `packed-refs`: the ref is read, at its id, never missing.
    #[test]
    fn a_ref_packed_between_the_two_reads_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        let id = "c".repeat(40);
        update(&gitdir, "refs/heads/churn", &id);
        let mut played = 0;
        let refs = read_refs_with(dir.path(), &gitdir, &mut || {
            played += 1;
            if played == 1 {
                pack(
                    &gitdir,
                    &[
                        ("refs/heads/churn", &id),
                        ("refs/heads/packed", &"b".repeat(40)),
                    ],
                );
                std::fs::remove_file(gitdir.join("refs/heads/churn")).unwrap();
            }
        })
        .unwrap();
        assert_eq!(refs.refs.get("refs/heads/churn"), Some(&id));
        assert_eq!(refs.refs.get("refs/heads/packed"), Some(&"b".repeat(40)));
        assert_eq!(refs.refs.get("refs/heads/main"), Some(&"a".repeat(40)));
    }

    /// A packed ref deleted and made again — `packed-refs` rewritten without
    /// it, then a loose file — between the two reads is read at its new id:
    /// `packed-refs` changed under the read, which is played again.
    #[test]
    fn a_ref_deleted_and_made_again_between_the_two_reads_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        let (old, new) = ("c".repeat(40), "d".repeat(40));
        let packed = "b".repeat(40);
        pack(
            &gitdir,
            &[("refs/heads/churn", &old), ("refs/heads/packed", &packed)],
        );
        let mut played = 0;
        let refs = read_refs_with(dir.path(), &gitdir, &mut || {
            played += 1;
            if played == 1 {
                pack(&gitdir, &[("refs/heads/packed", &packed)]);
                update(&gitdir, "refs/heads/churn", &new);
            }
        })
        .unwrap();
        assert_eq!(played, 2);
        assert_eq!(refs.refs.get("refs/heads/churn"), Some(&new));
        assert_eq!(refs.refs.get("refs/heads/packed"), Some(&packed));
    }

    /// A loose ref, or a directory of them, that a listing named and that is
    /// gone when looked at was moved by git: no stable view, never a slot
    /// shaped wrong and never a ref quietly left out. A lock gone is git done
    /// with it, and a namespace the slot never had is only empty.
    #[test]
    fn a_loose_ref_listed_and_gone_leaves_no_stable_view() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        let heads = gitdir.join("refs/heads");
        let mut refs = BTreeMap::new();

        let ref_gone = loose_ref(&gitdir, &heads.join("x"), "refs/heads/x", &mut refs);
        assert_eq!(
            ref_gone,
            Err(Read::Moved(format!(
                "{} was listed and is gone: git moved it while nunki read it",
                heads.join("x").display()
            )))
        );
        let lock = heads.join("x.lock");
        assert_eq!(
            loose_ref(&gitdir, &lock, "refs/heads/x.lock", &mut refs),
            Ok(())
        );
        std::fs::write(&lock, "not an id\n").unwrap();
        assert_eq!(
            loose_ref(&gitdir, &lock, "refs/heads/x.lock", &mut refs),
            Ok(())
        );

        let dir_gone = heads.join("mission");
        assert!(matches!(
            loose(&gitdir, &dir_gone, "refs/heads/mission", true, &mut refs),
            Err(Read::Moved(why)) if why.contains("mission was listed and is gone")
        ));
        assert_eq!(
            loose(&gitdir, &dir_gone, "refs/heads/mission", false, &mut refs),
            Ok(())
        );
        assert_eq!(refs, BTreeMap::new());

        loose_ref(&gitdir, &heads.join("main"), "refs/heads/main", &mut refs).unwrap();
        assert_eq!(refs.get("refs/heads/main"), Some(&"a".repeat(40)));

        // `HEAD` is never removed by git: absent, the slot is wrong.
        std::fs::remove_file(gitdir.join("HEAD")).unwrap();
        assert!(matches!(
            read_refs(dir.path(), &gitdir),
            Err(GitError::Unreadable { why, .. }) if why.contains("HEAD: No such file")
        ));
    }

    /// A read played again answers as soon as one does, stops at once on a
    /// slot shaped wrong, and after its tries says it never had a stable
    /// view, with the last thing it met moving.
    #[test]
    fn a_read_that_never_settles_says_so_after_its_tries() {
        let mut played = 0;
        let answer = settled(3, || {
            played += 1;
            match played {
                1 => Err(Read::Moved("first".to_string())),
                _ => Ok(played),
            }
        });
        assert_eq!((answer, played), (Ok(2), 2));

        played = 0;
        let answer: Result<(), _> = settled(3, || {
            played += 1;
            Err(Read::Wrong("wrong".to_string()))
        });
        assert_eq!(
            (answer, played),
            (Err(Unread::Wrong("wrong".to_string())), 1)
        );

        played = 0;
        let answer: Result<(), _> = settled(3, || {
            played += 1;
            Err(Read::Moved(format!("move {played}")))
        });
        let unsettled = Unread::Unsettled {
            tries: 3,
            why: "move 3".to_string(),
        };
        assert_eq!((answer, played), (Err(unsettled), 3));
    }

    /// A git that rewrites `packed-refs` under every read leaves the host
    /// with no stable view, said as such after [`REF_READS`] reads, naming
    /// the slot — never a slot shaped wrong, never a part of the refs.
    #[test]
    fn refs_git_never_stops_moving_are_said_unsettled() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        let mut played = 0u32;
        let read = read_refs_with(dir.path(), &gitdir, &mut || {
            played += 1;
            let id = format!("{played:040x}");
            pack(&gitdir, &[("refs/heads/packed", &id)]);
        });
        assert_eq!(played, REF_READS);
        let Err(e @ GitError::Unsettled { .. }) = read else {
            panic!("{read:?}")
        };
        let said = e.to_string();
        assert!(said.contains(&dir.path().display().to_string()), "{said}");
        assert!(
            said.contains(&format!("{REF_READS} reads, none on a stable view")),
            "{said}"
        );
        assert!(
            said.contains("packed-refs was rewritten while the refs were read"),
            "{said}"
        );
    }

    /// Git moves a ref between loose and packed while the host reads the
    /// refs — `update-ref` writes it loose, `pack-refs` packs it and removes
    /// the loose file — and every read that answers holds it, at one of the
    /// ids it had; one that does not answer says it had no stable view, and
    /// most do answer. Supporting evidence, bounded to a second: the
    /// deterministic proof is `a_ref_packed_between_the_two_reads_is_read`.
    #[test]
    fn a_ref_git_packs_while_the_refs_are_read_is_never_missing() {
        let dir = tempfile::tempdir().unwrap();
        let gitdir = refs_gitdir(dir.path());
        let (one, two) = ("c".repeat(40), "d".repeat(40));
        let packed = "b".repeat(40);
        pack(
            &gitdir,
            &[("refs/heads/churn", &one), ("refs/heads/packed", &packed)],
        );
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let churn = {
            let (stop, gitdir) = (stop.clone(), gitdir.clone());
            let (one, two, packed) = (one.clone(), two.clone(), packed.clone());
            std::thread::spawn(move || {
                let mut ids = [&one, &two].into_iter().cycle();
                while !stop.load(Ordering::Relaxed) {
                    let id = ids.next().unwrap();
                    update(&gitdir, "refs/heads/churn", id);
                    pack(
                        &gitdir,
                        &[("refs/heads/churn", id), ("refs/heads/packed", &packed)],
                    );
                    std::fs::remove_file(gitdir.join("refs/heads/churn")).unwrap();
                }
            })
        };
        let (mut reads, mut unsettled, mut wrong) = (0u32, 0u32, Vec::new());
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(1) {
            reads += 1;
            match read_refs(dir.path(), &gitdir) {
                Ok(refs) => {
                    let churned = refs.refs.get("refs/heads/churn");
                    if !churned.is_some_and(|id| *id == one || *id == two)
                        || refs.refs.get("refs/heads/packed") != Some(&packed)
                        || refs.refs.get("refs/heads/main") != Some(&"a".repeat(40))
                    {
                        wrong.push(format!("{:?}", refs.refs));
                    }
                }
                Err(GitError::Unsettled { .. }) => unsettled += 1,
                Err(e) => wrong.push(e.to_string()),
            }
        }
        stop.store(true, Ordering::Relaxed);
        churn.join().unwrap();
        assert!(
            unsettled < reads / 2,
            "{unsettled} of {reads} reads had no stable view"
        );
        assert!(
            wrong.is_empty(),
            "{} of {reads} reads wrong, first: {}",
            wrong.len(),
            wrong[0]
        );
    }

    /// A file of a slot's `.git` is read up to its limit and refused beyond
    /// it, naming the file — exactly at the limit is read whole.
    #[test]
    fn a_file_of_a_slots_git_is_refused_beyond_its_limit() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("HEAD");
        std::fs::write(&file, "x".repeat(16)).unwrap();
        assert_eq!(regular_file(&file, 16).unwrap(), "x".repeat(16));
        let Err(Read::Wrong(why)) = regular_file(&file, 15) else {
            panic!("a file beyond its limit is wrong")
        };
        assert!(why.contains(&file.display().to_string()), "{why}");
        assert!(why.contains("more than 15 bytes"), "{why}");
    }

    /// A link on the way to where `nunki` writes in a slot's `.git` is
    /// refused, and nothing lands where it points.
    #[test]
    fn a_write_into_a_slot_never_goes_through_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let slot = slot_in(dir.path());
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, slot.gitdir.join("objects")).unwrap();
        let err = slot.write_into_slot("objects/pack/x", b"x").unwrap_err();
        assert!(
            err.to_string().contains("nunki writes nothing through it"),
            "{err}"
        );
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    }

    /// A path that leaves `.git`, or names nothing, is refused before
    /// anything is written: an empty component, `.` and `..` each.
    #[test]
    fn a_write_into_a_slot_refuses_a_path_that_is_not_one() {
        let dir = tempfile::tempdir().unwrap();
        let slot = slot_in(dir.path());
        for bad in ["refs//x", "./x", "refs/./x", "../x", "refs/../../x", ""] {
            let err = slot.write_into_slot(bad, b"x").unwrap_err();
            assert!(
                err.to_string().contains("is no path inside .git"),
                "{bad}: {err}"
            );
        }
        assert!(!dir.path().join("x").exists());
        slot.write_into_slot("refs/heads/ok", b"x").unwrap();
        assert_eq!(
            std::fs::read(slot.gitdir.join("refs/heads/ok")).unwrap(),
            b"x"
        );
    }

    #[test]
    fn a_pack_is_handed_over_before_its_index() {
        let order = in_writing_order(vec![
            PathBuf::from("pack-a.idx"),
            PathBuf::from("pack-a.pack"),
        ]);
        assert_eq!(
            order,
            [PathBuf::from("pack-a.pack"), PathBuf::from("pack-a.idx")]
        );
        let order = in_writing_order(vec![
            PathBuf::from("pack-a.pack"),
            PathBuf::from("pack-a.idx"),
        ]);
        assert_eq!(
            order,
            [PathBuf::from("pack-a.pack"), PathBuf::from("pack-a.idx")]
        );
    }

    /// Every host git reads its global configuration from the null device,
    /// and no system configuration: not an empty path whose meaning is git's
    /// to choose, nor a file somewhere a slot could write.
    #[test]
    fn the_host_git_reads_the_null_device_as_its_global_configuration() {
        let git = host_git();
        let env: Vec<_> = git.get_envs().collect();
        let device = if cfg!(windows) { "NUL" } else { "/dev/null" };
        assert!(
            env.contains(&(
                std::ffi::OsStr::new("GIT_CONFIG_GLOBAL"),
                Some(std::ffi::OsStr::new(device))
            )),
            "{env:?}"
        );
        assert!(
            env.contains(&(
                std::ffi::OsStr::new("GIT_CONFIG_NOSYSTEM"),
                Some(std::ffi::OsStr::new("1"))
            )),
            "{env:?}"
        );
    }

    /// Only `NotFound` makes a file of a slot's `.git` absent; any other
    /// failure to look at it is read, and reported, rather than taken for a
    /// file the slot does not have.
    #[test]
    fn only_not_found_makes_a_file_absent() {
        use std::io::{Error, ErrorKind};
        assert!(absent::<()>(&Err(Error::from(ErrorKind::NotFound))));
        assert!(!absent::<()>(&Err(Error::from(
            ErrorKind::PermissionDenied
        ))));
        assert!(!absent::<()>(&Err(Error::from(ErrorKind::InvalidInput))));
        assert!(!absent(&Ok(())));
    }

    /// A lock exactly as old as the limit is still its holder's, and a wait
    /// exactly as long as the limit is not yet given up: only beyond it.
    #[test]
    fn a_limit_is_reached_only_beyond_it() {
        let limit = Duration::from_secs(300);
        assert!(!beyond(limit, limit));
        assert!(!beyond(limit - Duration::from_nanos(1), limit));
        assert!(beyond(limit + Duration::from_nanos(1), limit));
    }

    fn lock_file(mirror: &Path) -> PathBuf {
        mirror.with_file_name(format!(
            "{}.lock",
            mirror.file_name().unwrap().to_string_lossy()
        ))
    }

    /// A lock somebody holds is waited for, and taken once it is released:
    /// neither stolen while fresh nor refused at once.
    #[test]
    fn a_held_mirror_lock_is_waited_for() {
        let dir = tempfile::tempdir().unwrap();
        let mirror = dir.path().join(MIRRORS).join("one");
        std::fs::create_dir_all(mirror.parent().unwrap()).unwrap();
        let file = lock_file(&mirror);
        std::fs::write(&file, "").unwrap();
        let released = file.clone();
        let other = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            std::fs::remove_file(released).unwrap();
        });
        let started = Instant::now();
        let lock =
            MirrorLock::take_within(&mirror, Duration::from_secs(300), Duration::from_secs(20));
        other.join().unwrap();
        assert!(lock.is_ok(), "{:?}", lock.err());
        assert!(
            started.elapsed() >= Duration::from_millis(250),
            "a fresh lock was taken without waiting for its holder"
        );
        drop(lock);
        assert!(!file.exists(), "the lock is released when dropped");
    }

    /// A lock older than `stale` is a crashed process's, and taken at once.
    #[test]
    fn a_stale_mirror_lock_is_taken_over() {
        let dir = tempfile::tempdir().unwrap();
        let mirror = dir.path().join(MIRRORS).join("one");
        std::fs::create_dir_all(mirror.parent().unwrap()).unwrap();
        let file = lock_file(&mirror);
        std::fs::write(&file, "").unwrap();
        let hour_ago = std::time::SystemTime::now() - Duration::from_secs(3600);
        std::fs::File::options()
            .write(true)
            .open(file)
            .unwrap()
            .set_modified(hour_ago)
            .unwrap();
        // In a thread of its own, so that a lock never taken over fails this
        // test rather than hanging it.
        let (sent, answer) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let lock =
                MirrorLock::take_within(&mirror, Duration::from_secs(300), Duration::from_secs(10));
            let _ = sent.send(lock.map(drop).map_err(|e| e.to_string()));
        });
        let taken = answer
            .recv_timeout(Duration::from_secs(5))
            .expect("a stale lock was waited for rather than taken over");
        assert_eq!(taken, Ok(()));
    }

    /// A lock nobody releases is an error once `wait` is spent — not a
    /// wait without end.
    #[test]
    fn a_mirror_lock_never_released_is_an_error_after_the_wait() {
        let dir = tempfile::tempdir().unwrap();
        let mirror = dir.path().join(MIRRORS).join("one");
        std::fs::create_dir_all(mirror.parent().unwrap()).unwrap();
        std::fs::write(lock_file(&mirror), "").unwrap();
        // In a thread of its own, so that a wait without end fails this test
        // rather than hanging it.
        let (sent, answer) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let started = Instant::now();
            let lock = MirrorLock::take_within(
                &mirror,
                Duration::from_secs(300),
                Duration::from_millis(200),
            );
            let _ = sent.send((lock.is_err(), started.elapsed()));
        });
        let (refused, spent) = answer
            .recv_timeout(Duration::from_secs(5))
            .expect("a lock never released is waited for without end");
        assert!(refused);
        assert!(spent >= Duration::from_millis(200), "{spent:?}");
    }

    /// A lock that cannot be created for another reason than its being
    /// held is an error at once, not a wait.
    #[test]
    fn a_mirror_lock_that_cannot_be_written_is_an_error_at_once() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let mirrors = dir.path().join(MIRRORS);
        std::fs::create_dir_all(&mirrors).unwrap();
        std::fs::set_permissions(&mirrors, std::fs::Permissions::from_mode(0o555)).unwrap();
        let started = Instant::now();
        let lock = MirrorLock::take_within(
            &mirrors.join("one"),
            Duration::from_secs(300),
            Duration::from_secs(10),
        );
        std::fs::set_permissions(&mirrors, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(lock.is_err());
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    /// A clone of a one-commit repository at `<dir>/slots/one`, opened.
    fn a_cloned_slot(dir: &Path) -> SlotGit {
        let origin = dir.join("origin");
        std::fs::create_dir_all(&origin).unwrap();
        plain_git(&origin, &["init", "-q", "-b", "main"]);
        plain_git(&origin, &["commit", "-q", "--allow-empty", "-m", "first"]);
        let slots = dir.join("slots");
        std::fs::create_dir_all(&slots).unwrap();
        plain_git(&slots, &["clone", "-q", origin.to_str().unwrap(), "one"]);
        SlotGit::open(&slots.join("one")).unwrap()
    }

    fn refused(_: &Path) -> std::io::Result<()> {
        Err(std::io::Error::other("refused here"))
    }

    /// Once the new git directory stands, an old one that cannot be removed
    /// is a warning naming its path, not an error: the slot is handed over
    /// all the same. The next handover removes it, and what it left beside
    /// the mirror with it.
    #[test]
    fn an_old_git_directory_that_cannot_be_removed_is_a_warning_that_names_it() {
        let dir = tempfile::tempdir().unwrap();
        let slot = a_cloned_slot(dir.path());
        let origin = dir.path().join("origin");

        let left = slot
            .rebuild_gitdir_removing("main", "main", &origin, refused)
            .unwrap();

        assert_eq!(left.len(), 1, "{left:?}");
        let old = &left[0].path;
        assert!(old.is_dir(), "{old:?}");
        let name = old.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("one.old-"), "{name}");
        assert!(is_unique(name.strip_prefix("one.old-").unwrap()), "{name}");
        assert_eq!(old.parent(), slot.mirror().parent());
        let said = left[0].said();
        assert!(said.contains(&old.display().to_string()), "{said}");
        assert!(said.contains("refused here"), "{said}");
        // The new one stands.
        assert_eq!(
            std::fs::read_to_string(slot.gitdir.join("HEAD")).unwrap(),
            "ref: refs/heads/main\n"
        );
        assert!(slot.gitdir.join("objects/pack").is_dir());

        // An earlier leftover that cannot be removed either is said too.
        let again = slot
            .rebuild_gitdir_removing("main", "main", &origin, refused)
            .unwrap();
        let mut paths: Vec<&Path> = again.iter().map(|l| l.path.as_path()).collect();
        paths.retain(|p| p == old);
        assert_eq!(paths.len(), 1, "{again:?}");
        assert_eq!(again.len(), 2, "{again:?}");

        let last = slot.rebuild_gitdir("main", "main", &origin).unwrap();
        assert_eq!(last, Vec::new());
        assert!(!old.exists());
        assert_eq!(
            std::fs::read_dir(slot.mirror().parent().unwrap())
                .unwrap()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            ["one"]
        );
    }

    /// The names a handover gives what it sets aside, and only those.
    #[test]
    fn a_set_aside_name_has_the_shape_unique_gives() {
        assert!(is_unique(&unique()));
        assert!(is_unique("1-0-2"));
        for not in ["", "1-2", "1-2-3-4", "1--3", "a-2-3", "1-2-3 ", "-1-2"] {
            assert!(!is_unique(not), "{not:?}");
        }
    }

    /// What `slot reset` can remove is told apart from what it cannot: a
    /// link inside the store is planted; the store itself a link, or an
    /// alternate, is a slot shaped otherwise, and no reset touches it.
    #[test]
    fn only_what_is_inside_the_object_store_is_planted() {
        let dir = tempfile::tempdir().unwrap();
        let objects = dir.path().join("objects");
        std::fs::create_dir_all(objects.join("info")).unwrap();
        let link = objects.join("ab");
        std::os::unix::fs::symlink(dir.path(), &link).unwrap();
        assert_eq!(
            plain_object_store(&objects),
            Err(Refusal::Planted(link.clone()))
        );

        std::fs::remove_file(&link).unwrap();
        std::fs::write(objects.join("info/alternates"), "/elsewhere\n").unwrap();
        assert!(matches!(
            plain_object_store(&objects),
            Err(Refusal::Shaped(_))
        ));
        std::fs::remove_file(objects.join("info/alternates")).unwrap();

        std::fs::rename(&objects, dir.path().join("moved")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("moved"), &objects).unwrap();
        assert!(matches!(
            plain_object_store(&objects),
            Err(Refusal::Shaped(_))
        ));
    }

    /// What `unplant_objects` opens, it opens as a directory and as itself:
    /// a link is refused rather than followed (`O_NOFOLLOW`), a file is
    /// refused rather than read (`O_DIRECTORY`), and the descriptor is never
    /// handed to a process nunki starts (`O_CLOEXEC`).
    #[test]
    fn a_directory_is_opened_only_as_itself_and_never_handed_to_a_child() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real");
        std::fs::create_dir_all(&real).unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let file = dir.path().join("file");
        std::fs::write(&file, "x").unwrap();

        let opened = at::open_dir(libc::AT_FDCWD, &real).unwrap();
        use std::os::fd::AsRawFd;
        // SAFETY: `opened` is a descriptor this test holds open.
        let flags = unsafe { libc::fcntl(opened.as_raw_fd(), libc::F_GETFD) };
        assert!(flags >= 0);
        assert_ne!(flags & libc::FD_CLOEXEC, 0, "inherited by a child");

        // Refused, not followed: ELOOP, or ENOTDIR where the kernel reads
        // `O_DIRECTORY` on the link itself first (Linux). Followed, it
        // would open `real`.
        let err = at::open_dir(libc::AT_FDCWD, &link).unwrap_err();
        assert!(
            [Some(libc::ELOOP), Some(libc::ENOTDIR)].contains(&err.raw_os_error()),
            "{err}"
        );
        let err = at::open_dir(libc::AT_FDCWD, &file).unwrap_err();
        assert_eq!(err.raw_os_error(), Some(libc::ENOTDIR), "{err}");
    }

    /// An entry that is not there is no entry, not an error: the walk reads
    /// names by path, and a name a swapped directory listed is skipped. And
    /// a link is said to be a link, never what it points at.
    #[test]
    fn an_entry_that_is_not_there_is_none_and_a_link_is_a_link() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("file"), "x").unwrap();
        std::os::unix::fs::symlink(dir.path().join("sub"), dir.path().join("link")).unwrap();
        let fd = at::open_dir(libc::AT_FDCWD, dir.path()).unwrap();
        use std::os::fd::AsRawFd;
        let kind = |name: &str| at::kind(fd.as_raw_fd(), Path::new(name)).unwrap();

        assert!(kind("missing").is_none());
        assert!(matches!(kind("sub"), Some(at::Kind::Dir)));
        assert!(matches!(kind("file"), Some(at::Kind::File)));
        assert!(matches!(kind("link"), Some(at::Kind::Other)));
    }
}
