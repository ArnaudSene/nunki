//! `nunki exec <slot> <cmd>` (SPEC 4.2): run a command in a slot's proof
//! container, on the clean copy of `HEAD`, or with `--tree` in its agent's.
//!
//! This is how the HQ **replays a proof** without having the stack on the
//! host — and, later, how gates 6 and 7 run at all (SPEC 4.4).
//!
//! It runs by default on a **clean git copy of `HEAD`**, never on the tree
//! the agent has been living in. The reason is written in SPEC 4.2 and it is
//! not hypothetical: a battery replayed in a tree where an agent left a
//! `Makefile`, a `pytest.ini` or a cargo alias proves what that tree does,
//! not what the commit does. The copy is a fresh checkout of a commit, which
//! is the whole answer: nothing uncommitted can reach it.
//!
//! The copy keeps **its own build cache**, warmed once per mission and kept
//! (SPEC 4.4, gate 7). It lives in a named volume, so it survives the
//! container, and the refresh deliberately does not use `git clean -x`:
//! that would delete `target/` and every campaign would recompile from cold.
//!
//! The copy lives in a container of its own, the **proof container**
//! ([`PROOF_SERVICE`]), the only one that mounts it. An agent's container
//! never does, whatever the role: an agent that could write into the copy,
//! or into its build cache, would have the next gate replay a proof on what
//! it left there, and nothing of it would show in a diff.

use std::sync::Arc;

use crate::compose::{AGENT_SERVICE, PROOF_SERVICE};
use crate::engine::{Engine, EngineError, ExecOutput};
use crate::git;
use crate::project::Project;
use crate::slot::Slot;

/// Where the clean copy of `HEAD` is mounted, in every proof container.
pub const PROOF_AT: &str = "/work/proof";

/// Where the slot's host mirror is mounted, read-only, in every proof
/// container: what the copy is brought from ([`refresh_at`]).
pub const MIRROR_AT: &str = "/nunki/mirror";

/// The volume every `nunki` before the proof container kept the copy in,
/// per slot. It was mounted read-write in every agent's container, so what
/// it holds may be an agent's: no profile mounts it any more, and
/// `nunki slot reset` removes it ([`crate::slot::volumes_of`]). The copy
/// now belongs to one mission ([`crate::run::proof_volume`]).
pub fn legacy_proof_volume(slot: &str) -> String {
    format!("nunki-{slot}-proof")
}

/// Which tree a command runs against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    /// The clean copy of `HEAD` — the default, and the only one a proof
    /// should ever be replayed on.
    Proof,
    /// The working tree the agent inhabits. Never during a run (SPEC 4.2).
    Tree,
}

#[derive(Debug, thiserror::Error)]
pub enum ExecError {
    #[error(
        "slot {0:?} has no profile up — `nunki mission start` lifts one, or \
         `nunki slot rebuild` if its images are stale"
    )]
    NoProfile(String),
    #[error("the copy of HEAD could not be refreshed:\n{0}")]
    Refresh(String),
    #[error(
        "the slot's host mirror holds no commit {commit} ({rev}): the copy of HEAD is brought \
         from the mirror alone, never from the slot's tree, whose .git the agent writes"
    )]
    NotInMirror { rev: String, commit: String },
    #[error(
        "a mutation campaign has owned slot {slot:?}'s copy of HEAD since {since}: running \
         here would `git reset --hard` the tree it is mutating, and read a mutant back as \
         this project's code. Wait for it, or end it — `nunki mission mutants <id>` says \
         where it is"
    )]
    CampaignInFlight { slot: String, since: String },
    #[error(
        "slot {0:?}'s proof container is set up for campaigns outside missions, whose copy \
         only the base's code may reach: its HEAD, the last mission's tip, is not brought \
         there. The next launch on the slot sets the proof up for its mission again"
    )]
    HeadOutsideMissions(String),
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error(transparent)]
    Git(#[from] git::GitError),
    #[error(transparent)]
    Compose(#[from] crate::compose::ComposeError),
    #[error(transparent)]
    Run(#[from] Box<crate::run::RunError>),
}

impl On {
    /// The service a command on this tree runs in: the copy is the proof
    /// container's alone, and the working tree the agent's (SPEC 4.2).
    pub fn service(self) -> &'static str {
        match self {
            On::Proof => PROOF_SERVICE,
            On::Tree => AGENT_SERVICE,
        }
    }
}

/// Run `argv` in the slot's proof container, on the copy, or in its agent
/// container, on the tree, as `on` says, and give back what it said.
pub fn run(
    project: &Project,
    slot: &Slot,
    engine: Arc<dyn Engine>,
    argv: &[String],
    on: On,
) -> Result<ExecOutput, ExecError> {
    let file = crate::run::profile_path(project, &slot.name);
    if !file.is_file() {
        return Err(ExecError::NoProfile(slot.name.clone()));
    }
    let compose_project = crate::compose::project_name(&project.session(), &slot.name)?;
    lift_if_down(&engine, project, &file, &compose_project, on.service())?;

    let at = match on {
        On::Proof => {
            refuse_under_a_campaign(project, slot)?;
            refuse_head_outside_missions(&file, slot)?;
            before_a_proof(&engine, &file, &compose_project)?;
            let head = git::slot_head(&slot.tree)?;
            refresh_at(
                &engine,
                &file,
                &compose_project,
                &slot.tree,
                &copy_caches(project),
                "HEAD",
                &head,
            )?;
            PROOF_AT.to_string()
        }
        // The working tree is the agent's, and no campaign touches it.
        On::Tree => crate::run::TREE_AT.to_string(),
    };
    // The engine's `exec` has no working directory of its own, and adding
    // one to the trait for this would put a shell's job in the boundary.
    // Arguments travel as arguments — `"$@"` — so nothing is quoted into a
    // script.
    let mut wrapped = vec![
        "sh".to_string(),
        "-c".to_string(),
        "cd \"$0\" && exec \"$@\"".to_string(),
        at,
    ];
    wrapped.extend(argv.iter().cloned());
    Ok(engine.exec(&file, &compose_project, on.service(), &wrapped)?)
}

/// The spawner that launches, reaches and stops a process **detached** in
/// the slot's proof container: a mutation campaign, in a mission or outside
/// one (SPEC 4.4, gate 7). The one place it is built, so that no caller
/// working in the copy names a container of its own choosing — "the caller
/// must remember" was the guard four callers broke.
pub fn proof_spawner(
    project: &Project,
    slot: &str,
    engine: Arc<dyn Engine>,
) -> Result<crate::engine::spawn::ContainerSpawner, ExecError> {
    Ok(crate::engine::spawn::ContainerSpawner::new(
        engine,
        crate::run::profile_path(project, slot),
        &crate::compose::project_name(&project.session(), slot)?,
        PROOF_SERVICE,
    ))
}

/// Run `argv` in the slot's proof container, on the copy **as it stands**,
/// without bringing it to any commit: for what reads a stack's own script
/// there ([`crate::mutants::unnamed`]) between the refresh of a campaign and
/// its launch. Through [`run`], every such read would bring the copy back
/// to the slot's `HEAD`: for a campaign outside missions, after its refresh
/// to the base, that is the last mission's tip, run in the copy only the
/// base's code may reach.
///
/// Everything else [`run`] holds still holds: the profile is lifted if it
/// is down, a campaign in flight is not disturbed, and no process of an
/// agent's run is left beside it ([`before_a_proof`]).
pub fn read_in_proof(
    project: &Project,
    slot: &Slot,
    engine: Arc<dyn Engine>,
    argv: &[String],
) -> Result<ExecOutput, ExecError> {
    let file = crate::run::profile_path(project, &slot.name);
    if !file.is_file() {
        return Err(ExecError::NoProfile(slot.name.clone()));
    }
    let compose_project = crate::compose::project_name(&project.session(), &slot.name)?;
    lift_if_down(&engine, project, &file, &compose_project, PROOF_SERVICE)?;
    refuse_under_a_campaign(project, slot)?;
    before_a_proof(&engine, &file, &compose_project)?;
    let mut wrapped = vec![
        "sh".to_string(),
        "-c".to_string(),
        "cd \"$0\" && exec \"$@\"".to_string(),
        PROOF_AT.to_string(),
    ];
    wrapped.extend(argv.iter().cloned());
    Ok(engine.exec(&file, &compose_project, PROOF_SERVICE, &wrapped)?)
}

/// Refuse to bring the copy to the slot's `HEAD` while the slot's proof
/// container mounts the copy of campaigns outside missions
/// ([`crate::run::proof_off_mission`]): only the base's code, which the
/// human merged, ever reaches that copy, and the slot's `HEAD` is the last
/// mission's tip. The next launch writes the slot's profile for its own
/// mission again.
fn refuse_head_outside_missions(file: &std::path::Path, slot: &Slot) -> Result<(), ExecError> {
    if crate::run::proof_is_off_mission(file, &slot.name).map_err(Box::new)? {
        return Err(ExecError::HeadOutsideMissions(slot.name.clone()));
    }
    Ok(())
}

/// What runs before any proof plays in the copy: no process of an agent's
/// run is left beside it.
///
/// The proof container shares the firewall's network namespace with the
/// agent's (SPEC 4.1 bis), so a process an agent's run left behind — a
/// server started in the background, a `sleep` holding a port — shares the
/// proof's loopback and its abstract unix sockets: it can squat a port a
/// test binds, or answer a test's own loopback server. So the agent's
/// container is **stopped and removed** first. Removing a container ends
/// every process in its PID namespace, whatever process group or session
/// it left for — a `setsid`, a double fork — which ending the run's process
/// group would not reach. The next launch lifts it again; `nunki exec
/// --tree` lifts it again on demand ([`lift_if_down`]).
///
/// Whether an agent's run can be live here: not from `verify`, which plays
/// the gates after a run has ended and launches the next one only once they
/// are played, and starts a campaign only between runs; nor from `nunki
/// mutants run`, which refuses a slot a mission occupies. But `nunki exec`
/// and `nunki mission gates` are typed by a human, at
/// any time: a proof asked for during a run ends that run with its
/// container, the same way, rather than play beside it, and `verify` reads
/// that run back as it reads any run whose container is gone.
fn before_a_proof(
    engine: &Arc<dyn Engine>,
    file: &std::path::Path,
    compose_project: &str,
) -> Result<(), ExecError> {
    engine.stop(file, compose_project, &[AGENT_SERVICE])?;
    Ok(())
}

/// A campaign in flight owns the clean copy of `HEAD`.
///
/// `mutation.sh` runs `cargo mutants --in-place` there, for up to an hour,
/// while [`refresh_at`] below opens with `git reset --hard` and `git clean`.
/// Whoever gets there second wrecks the other: the caller reads a mutant back
/// as the project's code, and the campaign loses the tree under it.
///
/// Here rather than in each caller, because "the caller must remember" was
/// the guard, and four of them did not: the battery, gate 8, `nunki exec` and
/// `nunki mission gates`. This is the one door they all go through (SPEC 4.4,
/// "toute porte qui travaille dans cette copie y arrive par
/// `exec::run(On::Proof)`").
///
/// It does not refuse the campaign's own launch: `mutants::campaign` refreshes
/// and probes **before** it files the record, and never touches the copy
/// after.
fn refuse_under_a_campaign(project: &Project, slot: &Slot) -> Result<(), ExecError> {
    let running = crate::mutants::read_running(&project.hq_root, &slot.name)
        .map_err(|e| ExecError::Refresh(e.to_string()))?;
    match running {
        Some(running) => Err(ExecError::CampaignInFlight {
            slot: slot.name.clone(),
            since: running.started_at,
        }),
        None => Ok(()),
    }
}

/// Bring the slot's copy of `HEAD` up to the commit the slot is on, from its
/// host mirror ([`refresh_at`]), creating it the first time. Public because
/// a caller that launches something **detached** in the copy — a mutation
/// campaign (SPEC 4.4, gate 7) — has to refresh it first and then spawn,
/// rather than go through [`run`], which waits.
pub fn refresh(project: &Project, slot: &Slot, engine: Arc<dyn Engine>) -> Result<(), ExecError> {
    let file = crate::run::profile_path(project, &slot.name);
    if !file.is_file() {
        return Err(ExecError::NoProfile(slot.name.clone()));
    }
    refuse_under_a_campaign(project, slot)?;
    let compose_project = crate::compose::project_name(&project.session(), &slot.name)?;
    lift_if_down(&engine, project, &file, &compose_project, PROOF_SERVICE)?;
    refuse_head_outside_missions(&file, slot)?;
    before_a_proof(&engine, &file, &compose_project)?;
    let head = git::slot_head(&slot.tree)?;
    refresh_at(
        &engine,
        &file,
        &compose_project,
        &slot.tree,
        &copy_caches(project),
        "HEAD",
        &head,
    )
}

/// [`refresh`], to `rev` of the slot's tree rather than its `HEAD`: a ref
/// the host wrote there, such as the base as the human's repository last
/// had it (`refs/remotes/origin/<base>`), checked to be `commit`. The slot's
/// own checkout is not touched; the next [`refresh`] puts the copy back on
/// its `HEAD`. What a campaign outside missions runs on (SPEC 4.4).
pub fn refresh_to(
    project: &Project,
    slot: &Slot,
    engine: Arc<dyn Engine>,
    rev: &str,
    commit: &str,
) -> Result<(), ExecError> {
    let file = crate::run::profile_path(project, &slot.name);
    if !file.is_file() {
        return Err(ExecError::NoProfile(slot.name.clone()));
    }
    refuse_under_a_campaign(project, slot)?;
    let compose_project = crate::compose::project_name(&project.session(), &slot.name)?;
    lift_if_down(&engine, project, &file, &compose_project, PROOF_SERVICE)?;
    before_a_proof(&engine, &file, &compose_project)?;
    refresh_at(
        &engine,
        &file,
        &compose_project,
        &slot.tree,
        &copy_caches(project),
        rev,
        commit,
    )
}

/// Lift the slot's containers when `service`'s is down, and leave them as
/// they are otherwise.
///
/// They may be down: taken down for a refresh of the fragments, or by a
/// restart of the machine. The copy lives in the proof container, so
/// without it every gate played there is unplayed, and no run can change
/// that: the run is only launched once the gates have been played. Lifting
/// the profile the last launch wrote is what a launch would do.
///
/// And it is lifted the way a launch lifts it ([`crate::run::relift`]): only
/// if every service it starts from the project's file is one a human
/// approved, and after what it does not lift is taken down. A profile written
/// before approvals is not started again here, unfenced.
fn lift_if_down(
    engine: &Arc<dyn Engine>,
    project: &Project,
    file: &std::path::Path,
    compose_project: &str,
    service: &str,
) -> Result<(), ExecError> {
    if engine
        .container_of(file, compose_project, service)?
        .is_none()
    {
        crate::run::relift(engine.as_ref(), project, file, compose_project).map_err(Box::new)?;
    }
    Ok(())
}

/// The cache paths the copy keeps across refreshes, relative to it: those
/// every judged stack declares in its `writable.txt` ([`crate::run::writable`])
/// — for Rust `target`; for Python `.venv`, `mutants` and the test and
/// linter caches; for Next.js `node_modules`, `.next` and the reports. The
/// same list that names what an execution must still write when the tree is
/// read-only, and the stack's, never the project's ignore rules.
pub fn copy_caches(project: &Project) -> Vec<String> {
    let mut caches: Vec<String> = Vec::new();
    for path in crate::run::writable(project, &crate::run::stack_of(project)) {
        if !caches.contains(&path) {
            caches.push(path);
        }
    }
    caches
}

/// Of `caches`, those the copy keeps at `commit`, and those it does not:
/// a cache path the commit tracks any file under is cleaned like the rest
/// of the copy. Spared whole, the files a proof planted beside the tracked
/// ones — a `.gitattributes` among them — would be neither cleaned nor
/// reported. Read on the host, in the slot's mirror, which only `nunki`
/// writes ([`git::SlotGit`]).
pub fn caches_kept(
    mirror: &git::SlotGit,
    commit: &str,
    caches: &[String],
) -> Result<(Vec<String>, Vec<String>), ExecError> {
    let mut kept = Vec::new();
    let mut lost = Vec::new();
    for path in caches {
        let tracked = mirror.run(&["ls-tree", "-r", "--name-only", commit, "--", path])?;
        if tracked.is_empty() {
            kept.push(path.clone());
        } else {
            lost.push(path.clone());
        }
    }
    Ok((kept, lost))
}

/// Bring the copy to `commit`, which the slot's host mirror must hold, and
/// check that what it holds afterwards is that commit's tree, byte for
/// byte. `rev` is what the caller asked for, named when it cannot be found.
///
/// **From the mirror, never from the slot's tree.** The mirror is `nunki`'s:
/// the host alone writes it, from the slot's refs, hashing every object it
/// receives ([`git::SlotGit`]). The slot's own `.git` is the agent's, written
/// during its run, and the proof container does not even mount the tree. The
/// commit and its tree are read on the host, in the mirror, before anything
/// runs in the container: a commit the mirror does not hold is refused here.
/// In the container, a mirror that cannot be read fails the refresh, saying
/// so; nothing falls back on anything else.
///
/// **The copy's own `.git` is never obeyed.** Code a proof runs — a test, a
/// `build.rs` — can write into `/work/proof/.git`: a config key git runs
/// (`core.fsmonitor`, `core.hooksPath`), a hook, a `refs/replace` entry, an
/// object rewritten in place, a file under `info/`. Each makes git show
/// other content than the commit (measured by the HQ during mission
/// `harness-config-inert`). So the refresh does not read it: it removes it
/// whole and builds a new one from a closed list — `git init` with no
/// template, then the one commit fetched from the mirror with every object
/// checked (`transfer.fsckObjects`). Every git runs with an empty
/// environment, by absolute path, with no system or global configuration,
/// no hooks and no replace objects, so nothing the proof wrote in the
/// container's home or on its `PATH` reaches it either. Then the content is
/// checked, not only the commit id: `HEAD`'s tree is the one the host read
/// in the mirror, and the work tree differs from it in nothing.
///
/// **The copy is the commit's files and the declared caches, nothing else.**
/// The work tree is cleaned with `-x` before git reads it — so no
/// `.gitattributes` or `.gitignore` a proof planted is read by the checkout
/// — and again after. Each clean spares only the cache paths the stack
/// declares for the copy ([`copy_caches`]), by name, never by the project's
/// ignore rules, which a proof can write. The content is then checked
/// without the stat cache (`update-index --really-refresh`, then `diff`),
/// and an untracked file outside those caches fails the refresh, named.
/// The caches themselves — for Rust, `target/` — keep what the mission's
/// own code left there, the owner's ruling of 2026-12-08.
fn refresh_at(
    engine: &Arc<dyn Engine>,
    file: &std::path::Path,
    compose_project: &str,
    tree: &std::path::Path,
    caches: &[String],
    rev: &str,
    commit: &str,
) -> Result<(), ExecError> {
    let mirror = git::SlotGit::open(tree)?;
    let content = mirror
        .run(&[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}^{{tree}}"),
        ])
        .map_err(|_| ExecError::NotInMirror {
            rev: rev.to_string(),
            commit: commit.to_string(),
        })?;
    let (kept, lost) = caches_kept(&mirror, commit, caches)?;
    // Said once per refresh, where a human reads what `nunki` does: a cache
    // that stops being kept is a slower proof, and should not be a mystery.
    for path in &lost {
        eprintln!(
            "nunki: {} tracks files under {path}, which the stack declares as a cache: it \
             is cleaned like the rest of the copy, not kept",
            &commit[..12.min(commit.len())]
        );
    }
    let out = engine.exec(
        file,
        compose_project,
        PROOF_SERVICE,
        &[
            "/bin/sh".to_string(),
            "-c".to_string(),
            refresh_script(commit, &content, &kept),
        ],
    )?;
    if out.ok() {
        Ok(())
    } else {
        Err(ExecError::Refresh(
            [out.stdout.trim(), out.stderr.trim()]
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
        ))
    }
}

/// The script [`refresh_at`] runs in the proof container: the copy's `.git`
/// rebuilt, `commit` fetched from the mirror into it and checked out, and its
/// tree checked to be `content`. `spared` are the cache paths the copy keeps
/// ([`caches_kept`]). Public so that a test can read what is run without a
/// container.
pub fn refresh_script(commit: &str, content: &str, spared: &[String]) -> String {
    // Each cache path kept, by name and anchored at the copy's root: the only
    // thing a clean spares, and the only untracked thing the final check
    // allows. Never the project's own ignore rules, which a proof can write
    // (`-x`).
    let excluded: String = spared
        .iter()
        .map(|path| format!(" -e {}", quote(&format!("/{path}/"))))
        .collect();
    let allowed: String = spared
        .iter()
        .map(|path| format!(" --exclude={}", quote(&format!("/{path}/"))))
        .collect();
    // And what `find` leaves alone: the copy's `.git` and the same caches.
    let pruned: String = spared
        .iter()
        .map(|path| format!(" -o -path {}", quote(&format!("{PROOF_AT}/{path}"))))
        .collect();
    format!(
        "set -eu\n\
         PATH=/usr/bin:/bin\n\
         export PATH\n\
         mirror={MIRROR_AT}\n\
         copy={PROOF_AT}\n\
         if [ ! -d \"$mirror/objects\" ] || [ ! -r \"$mirror/objects\" ]; then\n\
         \x20 echo \"the slot's mirror cannot be read at $mirror, and the copy of HEAD is \
         brought from it alone\" >&2\n\
         \x20 exit 3\n\
         fi\n\
         g() {{\n\
         \x20 /usr/bin/env -i PATH=/usr/bin:/bin GIT_CONFIG_NOSYSTEM=1 \
         GIT_CONFIG_GLOBAL=/dev/null GIT_NO_REPLACE_OBJECTS=1 GIT_TERMINAL_PROMPT=0 \
         /usr/bin/git -c core.hooksPath=/dev/null -c core.fsmonitor=false \
         -c safe.directory=\"$mirror\" -c safe.directory=\"$copy\" \"$@\"\n\
         }}\n\
         c() {{ g --git-dir=\"$copy/.git\" --work-tree=\"$copy\" \"$@\"; }}\n\
         tidy() {{\n\
         \x20 find \"$copy\" -mindepth 1 \\( -path \"$copy/.git\"{pruned} \\) -prune -o \"$@\"\n\
         }}\n\
         format=$(g --git-dir=\"$mirror\" rev-parse --show-object-format)\n\
         if [ -e \"$copy/.git\" ] || [ -L \"$copy/.git\" ]; then\n\
         \x20 chmod -R u+rwx \"$copy/.git\" 2>/dev/null || true\n\
         \x20 rm -rf \"$copy/.git\"\n\
         fi\n\
         g init --quiet --template= --object-format=\"$format\" \"$copy\"\n\
         chmod u+rwx \"$copy\"\n\
         tidy -type d ! -perm -700 -exec chmod u+rwx {{}} ';' \
         -o ! -type f ! -type d ! -type l -exec rm -f {{}} ';'\n\
         c clean -qffdx{excluded}\n\
         c -c transfer.fsckObjects=true fetch --quiet --no-tags --no-write-fetch-head \
         \"$mirror\" {wanted}\n\
         c checkout --quiet --force --detach {commit}\n\
         c clean -qffdx{excluded}\n\
         test \"$(c rev-parse HEAD)\" = {commit}\n\
         test \"$(c rev-parse 'HEAD^{{tree}}')\" = {content}\n\
         c update-index -q --really-refresh\n\
         c diff --quiet HEAD --\n\
         extra=$(c ls-files --others{allowed})\n\
         if [ -n \"$extra\" ]; then\n\
         \x20 echo \"the copy holds files outside the commit and its declared caches:\" >&2\n\
         \x20 echo \"$extra\" >&2\n\
         \x20 exit 4\n\
         fi\n\
         odd=$(tidy ! -type f ! -type d ! -type l -print)\n\
         if [ -n \"$odd\" ]; then\n\
         \x20 echo \"the copy holds entries that are neither files, directories nor links:\" >&2\n\
         \x20 echo \"$odd\" >&2\n\
         \x20 exit 5\n\
         fi\n",
        wanted = quote(&format!("+{commit}:refs/nunki/proof")),
        commit = quote(commit),
        content = quote(content),
    )
}

/// `text` as one word of a POSIX shell, whatever it holds: single-quoted,
/// with every single quote closed, escaped and reopened.
pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}
