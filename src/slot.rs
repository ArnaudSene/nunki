//! Slots: a local clone, its volumes, and one agent container at a time
//! (SPEC 4.2, "slots et branches").
//!
//! A slot is where a mission happens. Three properties make it a slot rather
//! than a copy of the repository:
//!
//! 1. **The clone has no hard links.** A local clone shares its `.git`
//!    objects with the repository it came from, and a raw write in the
//!    container corrupts both (SPEC 3.2).
//! 2. **Its `origin` is a host path that does not exist in the container.**
//!    That is what makes pushing impossible without relying on any harness.
//! 3. **It is created beside the repository**, never on another volume: a
//!    slot on a different filesystem is a slot the engine may not share
//!    (SPEC 4.2 bis).

use std::path::{Path, PathBuf};

use crate::git::{self, GitError};
use crate::project::Project;

/// Where a project's slots live: a sibling of the repository, so the clone
/// stays on the same filesystem.
pub fn slots_dir(project: &Project) -> PathBuf {
    let parent = project
        .root
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    parent.join(format!("{}-slots", project.name()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub name: String,
    pub tree: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum SlotError {
    #[error("slot {0:?} already exists at {1}")]
    Exists(String, PathBuf),
    #[error("no slot {0:?} under {1}")]
    Unknown(String, PathBuf),
    #[error(
        "slot {name:?} carries {count} commit(s) on {branch} that {repository} does not have; \
         `nunki mission fetch` first, or say so explicitly{removed}"
    )]
    Unfetched {
        name: String,
        branch: String,
        count: usize,
        repository: String,
        /// What a reset removed from the object store before it refused
        /// ([`unplanted_said`]): empty when it removed nothing, and for `rm`.
        removed: String,
    },
    #[error("slot {0:?} has uncommitted work; commit it or discard it first")]
    Dirty(String),
    #[error("a slot name may hold letters, digits, - and _ only, and {0:?} does not")]
    BadName(String),
    #[error(
        "slot {name:?} is in use — {what}; resetting it would take its container down under \
         it. Let it end, or stop it, first"
    )]
    Busy { name: String, what: String },
    /// A state the reset could not read: it cannot tell whether a run is in
    /// flight in the slot, so it does not take its containers down.
    #[error(
        "slot {name:?} was not reset, and nothing in it was changed: {why}. nunki cannot tell \
         whether a run of mission {mission} is in flight in this slot, and a reset would take \
         its container down under it. Repair that file; or, if mission {mission} is over, \
         move its state file out of {missions} — it then reads as never started, and \
         `nunki mission archive {mission}` closes it. Only missions not archived are read"
    )]
    StateUnreadable {
        name: String,
        mission: String,
        why: String,
        missions: String,
    },
    /// The state store itself would not open.
    #[error(
        "slot {name:?} was not reset, and nothing in it was changed: the missions' states \
         cannot be read ({why}), so nunki cannot tell whether a run is in flight in this slot"
    )]
    StoreUnreadable { name: String, why: String },
    /// The list of missions would not read: an empty list it is not, and a
    /// run in flight may be among what could not be read.
    #[error(
        "slot {name:?} was not reset, and nothing in it was changed: the list of missions in \
         {dir} cannot be read ({why}), so nunki cannot tell whether a run is in flight in \
         this slot. Make that directory readable again"
    )]
    MissionsUnreadable {
        name: String,
        dir: String,
        why: String,
    },
    #[error("the engine: {0}")]
    Engine(String),
    #[error("the slot's campaign record could not be read: {0}")]
    Unreadable(String),
    #[error(transparent)]
    Git(#[from] GitError),
    #[error("{0}: {1}")]
    Io(PathBuf, std::io::Error),
}

/// Create a slot: a clone of the project, without hard links.
pub fn add(project: &Project, name: &str) -> Result<Slot, SlotError> {
    check_name(name)?;
    let dir = slots_dir(project);
    let tree = dir.join(name);
    if tree.exists() {
        return Err(SlotError::Exists(name.to_string(), tree));
    }
    std::fs::create_dir_all(&dir).map_err(|e| SlotError::Io(dir.clone(), e))?;

    // `--no-hardlinks` is the whole point: without it the clone shares its
    // objects with the repository, and a raw write inside a container
    // corrupts the human's history along with the slot's.
    git::run_anywhere(&[
        "clone",
        "--no-hardlinks",
        &project.root.display().to_string(),
        &tree.display().to_string(),
    ])?;

    Ok(Slot {
        name: name.to_string(),
        tree,
    })
}

/// The slots a project has, in name order.
pub fn list(project: &Project) -> Vec<Slot> {
    let dir = slots_dir(project);
    let mut slots: Vec<Slot> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join(".git").exists())
        .map(|e| Slot {
            name: e.file_name().to_string_lossy().into_owned(),
            tree: e.path(),
        })
        .collect();
    slots.sort_by(|a, b| a.name.cmp(&b.name));
    slots
}

pub fn find(project: &Project, name: &str) -> Result<Slot, SlotError> {
    list(project)
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| SlotError::Unknown(name.to_string(), slots_dir(project)))
}

/// Remove a slot — and refuse while it holds work the repository does not
/// have (SPEC 3.3, rule 2). `force` is the human saying it anyway.
/// Put a slot back to a clean state without destroying it.
///
/// What it removes, and what it deliberately does not. The **clone stays**:
/// `nunki slot rm` is the verb that deletes one, and a reset that quietly did
/// the same would be a name lying about a destructive act. What goes is the
/// work in progress — uncommitted changes, untracked files — and the slot's
/// **named volumes**, which is the real reason to reset: a build cache or a
/// harness state directory that has gone bad outlives every rebuild of the
/// image, and nothing else can reach it.
///
/// **The slot's containers are taken down first**, and that alone. An engine
/// refuses to remove a volume a container still mounts, running or stopped,
/// so a reset that went straight to the volumes removed none of them while a
/// profile stood — and said "no named volume to remove", which was false.
/// Containers go through [`crate::engine::Engine::remove`], which never takes
/// a volume with it: the only volumes removed are the slot's own, by name
/// ([`volumes_of`]). A volume that still cannot be removed is said, with the
/// engine's reason ([`Reset::failed`]).
///
/// Refused while a run or a mutation campaign is in flight in the slot:
/// taking its container down would end it under the mission that owns it.
///
/// It refuses on the same grounds as `rm`, and for the same reason: commits
/// the repository does not have are work nobody else holds, and a verb that
/// discarded them because its name sounds mild would be the worst kind of
/// verb (SPEC 3.3).
pub fn reset(
    project: &Project,
    name: &str,
    engine: &dyn crate::engine::Engine,
    force: bool,
) -> Result<Reset, SlotError> {
    let slot = find(project, name)?;
    if let Some(mission) = running_in(project, name)? {
        return Err(SlotError::Busy {
            name: name.to_string(),
            what: format!("mission {mission} has a run in progress"),
        });
    }
    if crate::mutants::read_running(&project.hq_root, name)
        .map_err(|e| SlotError::Unreadable(e.to_string()))?
        .is_some()
    {
        return Err(SlotError::Busy {
            name: name.to_string(),
            what: "a mutation campaign is in flight".to_string(),
        });
    }
    // Before anything reads the slot: a link or a fifo an agent left in its
    // object store refuses every read, this reset's included, so nothing
    // else could ever remove it. Removed itself, never followed.
    let unplanted = git::unplant_objects(&slot.tree)?;
    if !force {
        let missing = git::commits_not_in(&slot.tree, &project.root)?;
        if !missing.is_empty() {
            return Err(SlotError::Unfetched {
                name: name.to_string(),
                branch: git::SlotGit::open(&slot.tree)?.current_branch()?,
                count: missing.len(),
                repository: project.root.display().to_string(),
                removed: unplanted_said(&unplanted),
            });
        }
    }

    // Played from the slot's host mirror, never by a git in the slot
    // (`git::SlotGit`). `-x` in the clean, unlike the refresh of the proof
    // copy: that one keeps the build cache on purpose, and this one exists to
    // throw it away.
    let repo = git::SlotGit::open(&slot.tree)?;
    let discarded = !repo.is_clean()?;
    repo.reset_hard()?;

    let compose = crate::compose::project_name(&project.session(), &slot.name)
        .map_err(|e| SlotError::Engine(e.to_string()))?;
    let containers = engine
        .containers(&compose)
        .map_err(|e| SlotError::Engine(e.to_string()))?;
    let ids: Vec<String> = containers.iter().map(|c| c.id.clone()).collect();
    engine
        .remove(&compose, &ids)
        .map_err(|e| SlotError::Engine(e.to_string()))?;
    let mut taken_down: Vec<String> = containers.into_iter().map(|c| c.service).collect();
    taken_down.sort();
    taken_down.dedup();

    // The slot's own, among every volume its Compose project holds, as the
    // engine names them: the per-mission ones of every mission ever framed
    // here, including those whose folder and state are gone. Then the fixed
    // names, by name, for a volume the listing did not carry.
    let listed = engine
        .project_volumes(&compose)
        .map_err(|e| SlotError::Engine(e.to_string()))?;
    let mut candidates: Vec<String> = listed
        .into_iter()
        .filter(|v| owns(project, &slot, &v.key))
        .map(|v| v.name)
        .collect();
    for name in volumes_of(project, &slot) {
        if !candidates.contains(&name) {
            candidates.push(name);
        }
    }
    let mut volumes = Vec::new();
    let mut failed = Vec::new();
    for volume in candidates {
        match engine.remove_volume(&compose, &volume) {
            Ok(true) => volumes.push(volume),
            // Never created: a slot reset before its first run has none.
            Ok(false) => {}
            Err(e) => failed.push((volume, e.to_string())),
        }
    }
    // Nothing of the slot is left on the engine it was lifted on: its next
    // lift resolves the engine anew. Kept while a volume is left there.
    if failed.is_empty() {
        forget_engines(project, name)?;
    }
    Ok(Reset {
        slot,
        discarded,
        taken_down,
        volumes,
        failed,
        unplanted,
    })
}

/// What a reset that then refused says of what it had already removed from
/// the slot's object store ([`git::unplant_objects`]): the slot is
/// recovered from it either way, and the human is told so.
fn unplanted_said(unplanted: &[PathBuf]) -> String {
    if unplanted.is_empty() {
        return String::new();
    }
    let paths: Vec<String> = unplanted.iter().map(|p| p.display().to_string()).collect();
    format!(
        ". Before refusing, the reset removed from the slot's object store what no read \
         gets past, each the link or entry itself and never what it points at: {}",
        paths.join(", ")
    )
}

/// The mission whose run is in progress in slot `name`, if one is.
///
/// A state that cannot be read is not a state that says nothing runs: it is
/// refused, naming the file and why, rather than read as "no run" and a
/// live run's container taken down. So is a list of missions that cannot be
/// read: an empty list it is not. And the missions read are those with a
/// folder ([`crate::mission::dir::list_checked`]) **and** those with a state
/// file ([`crate::state::Store::missions`]): a run the store records in this
/// slot blocks the reset whether or not its folder is listed.
///
/// Only the missions not archived are read — archiving moves the folder and
/// the state under `archive/`, out of reach of both — so an old broken file
/// stops blocking once its mission is closed. A mission framed and never
/// started has no state, and nothing in flight.
fn running_in(project: &Project, name: &str) -> Result<Option<String>, SlotError> {
    each_run_in(project, name, |state, _| {
        std::ops::ControlFlow::Break(state.id.clone())
    })
    .map_err(|unread| unread.for_reset(name))
}

/// Why the missions in a slot could not be read: whoever asked cannot tell
/// whether a run is in flight there, and says so in its own words.
#[derive(Debug)]
enum Unread {
    Store(String),
    Missions {
        dir: String,
        why: String,
    },
    State {
        mission: String,
        why: String,
        missions: String,
    },
}

impl Unread {
    fn for_reset(self, name: &str) -> SlotError {
        let name = name.to_string();
        match self {
            Unread::Store(why) => SlotError::StoreUnreadable { name, why },
            Unread::Missions { dir, why } => SlotError::MissionsUnreadable { name, dir, why },
            Unread::State {
                mission,
                why,
                missions,
            } => SlotError::StateUnreadable {
                name,
                mission,
                why,
                missions,
            },
        }
    }
}

/// Hand `visit` the state of every mission that records a run in slot
/// `name`, in name order, until it breaks; what it broke with is returned.
/// What it reads, and what it refuses to read as "no run", is said on
/// [`running_in`].
fn each_run_in<T>(
    project: &Project,
    name: &str,
    mut visit: impl FnMut(
        &crate::state::MissionState,
        &crate::harness::RunHandle,
    ) -> std::ops::ControlFlow<T>,
) -> Result<Option<T>, Unread> {
    let store =
        crate::state::Store::open(&project.hq_root).map_err(|e| Unread::Store(e.to_string()))?;
    // A set: a mission with both a folder and a state is read once, in name
    // order.
    let mut ids: std::collections::BTreeSet<String> =
        crate::mission::dir::list_checked(&project.hq_root)
            .map_err(|e| Unread::Missions {
                dir: project.hq_root.join("missions").display().to_string(),
                why: e.to_string(),
            })?
            .into_iter()
            .collect();
    ids.extend(store.missions().map_err(|e| Unread::Store(e.to_string()))?);
    for id in ids {
        match store.load(&id) {
            Ok(state) if state.slot == name => {
                if let Some(handle) = &state.run
                    && let std::ops::ControlFlow::Break(found) = visit(&state, handle)
                {
                    return Ok(Some(found));
                }
            }
            Ok(_) | Err(crate::state::StateError::Missing(_)) => {}
            Err(e) => {
                return Err(Unread::State {
                    mission: id,
                    why: e.to_string(),
                    missions: store.root().join("missions").display().to_string(),
                });
            }
        }
    }
    Ok(None)
}

/// Why `nunki slot rebuild --slot` built nothing (SPEC 4.2).
#[derive(Debug, thiserror::Error)]
pub enum RebuildError {
    /// A container of the slot that can write its tree is up: an agent, or
    /// a process one left, can write the tree the rebuild would read the
    /// versions in. `said` is the whole message, with what to do.
    #[error("{said}")]
    Writing {
        slot: String,
        /// The containers up that can write the tree, by id.
        containers: Vec<String>,
        said: String,
    },
    /// The engine could not say which containers are up. Never read as
    /// "none": the rebuild is about to need that engine anyway.
    #[error(
        "nothing was built: nunki could not tell whether a container of slot {slot:?} that \
         can write its tree is up ({why}). One that is up can write that tree while the \
         rebuild reads the versions in it; rebuild once the engine answers"
    )]
    Unknown { slot: String, why: String },
    /// Another verb holds the slot's lock — `nunki verify`, which launches
    /// runs unattended, among them. Between one role's switch and the next
    /// role's lift, the engine would answer "nothing up" for a container
    /// about to come up with the tree writable.
    #[error(
        "nothing was built: {0}. A verb holding the slot can lift a container that writes \
         its tree while the rebuild reads the versions in it; rebuild once it has released \
         the slot"
    )]
    Locked(#[from] crate::state::lock::LockError),
    #[error(transparent)]
    Slot(#[from] SlotError),
}

/// `nunki slot rebuild`: hand `build` the tree whose versions the images
/// are built with (SPEC 4.2), and return what it built.
///
/// Without a slot, the owner's checkout, which no agent writes, and nothing
/// is asked. With one, that slot's tree — but first the slot's lock is
/// taken, and held until the build has read the tree: `nunki verify` and
/// every verb that launches a run hold it, so none of them can lift a
/// role's container meanwhile, and one that holds it refuses the rebuild.
/// `nunki check --slot` takes no lock: a check started after the engine was
/// asked lifts a probe agent with the tree writable that this does not see
/// (it runs `sleep`, and no code from the tree). Then, **before
/// anything in the tree is read**, the engine is asked which containers of
/// the slot's Compose project, and of the one `nunki check --slot` lifts for
/// it, are up, and what each mounts. One with a writable mount landing on
/// the tree's path in the container ([`writes_the_tree`]) refuses the
/// rebuild: a process in it can swap a link in between the resolution of a
/// version source and its read. That is asked of the engine and not of a
/// run's log: a run's container outlives the run until the slot's next
/// launch takes it down, and so does any process it left behind. An engine
/// that cannot answer, or a mount it reports that cannot be placed, refuses
/// too, with its own reason. A container that has exited, or one that
/// mounts the tree only read-only, does not.
///
/// The mission whose run is recorded in the slot, if one is, is named in the
/// refusal so that the owner knows what to stop; it decides nothing.
pub fn rebuild<T>(
    project: &Project,
    slot: Option<&str>,
    engine: std::sync::Arc<dyn crate::engine::Engine>,
    build: impl FnOnce(&Path) -> T,
) -> Result<T, RebuildError> {
    let Some(name) = slot else {
        return Ok(build(&project.root));
    };
    let found = find(project, name)?;
    // Held until the build has read the tree: no verb that launches a run
    // in this slot can take it meanwhile.
    let locks = project.hq_root.join("locks");
    std::fs::create_dir_all(&locks).map_err(|source| crate::state::lock::LockError::Io {
        path: locks.clone(),
        source,
    })?;
    let _lock = crate::state::SlotLock::acquire(&locks, name, "slot rebuild")?;
    // The slot's own project, where its roles run, and the one `nunki check
    // --slot` lifts for it: both mount the tree, and a probe cut short
    // leaves its containers up.
    let projects = [
        crate::compose::project_name(&project.session(), name),
        crate::probe::compose_project(&project.session(), name),
    ];
    // Each with the Compose project it was listed under: that is what says
    // which engine a command stopping it goes to.
    let mut up: Vec<(String, crate::engine::Writer)> = Vec::new();
    for compose in projects {
        let compose = compose.map_err(|e| SlotError::Engine(e.to_string()))?;
        let listed = engine
            .writers(&compose)
            .map_err(|e| RebuildError::Unknown {
                slot: name.to_string(),
                why: e.to_string(),
            })?;
        // Once each, should two projects ever answer for one container.
        for writer in listed {
            if !up.iter().any(|(_, w)| w.id == writer.id) {
                up.push((compose.clone(), writer));
            }
        }
    }
    let writing: Vec<&(String, crate::engine::Writer)> = up
        .iter()
        .filter(|(_, w)| w.mounts.iter().any(writes_the_tree))
        .collect();
    if writing.is_empty() {
        return Ok(build(&found.tree));
    }
    let named: Vec<String> = writing
        .iter()
        .map(|(_, w)| match w.service.as_str() {
            "" => format!("container {}", short(&w.id)),
            service => format!("{service} ({})", short(&w.id)),
        })
        .collect();
    let run = each_run_in(project, name, |state, _| {
        std::ops::ControlFlow::Break(state.id.clone())
    })
    .ok()
    .flatten();
    let wait = match run {
        Some(mission) => format!(
            " Mission {mission} has a run in this slot: wait for it to end, or stop it \
             (`nunki mission stop {mission} --now --because <why>`)."
        ),
        None => String::new(),
    };
    let stops: Vec<String> = writing
        .iter()
        .map(|(compose, w)| format!("`{}`", engine.stopping(compose, &w.id).display()))
        .collect();
    let said = format!(
        "nothing was built: {} of slot {name:?} {} up and can write its tree, so an agent, or \
         a process one left behind, can write it while the rebuild reads the versions in it.\
         {wait} A container its run left up is taken down by the slot's next launch, or by \
         hand: {}. Then rebuild",
        named.join(", "),
        if named.len() == 1 { "is" } else { "are" },
        stops.join(", ")
    );
    Err(RebuildError::Writing {
        slot: name.to_string(),
        containers: writing.iter().map(|(_, w)| w.id.clone()).collect(),
        said,
    })
}

/// Whether a mount lets its container write the slot's tree: writable, and
/// landing where nunki itself mounts the tree in every container it lifts
/// for a slot ([`crate::run::TREE_AT`], for the roles and the probes alike).
///
/// Decided from what nunki defines, never from the host path an engine
/// reports as the mount's source: Docker Desktop names it under prefixes of
/// its own, and a comparison that does not recognise one would read a
/// container writing the tree as one that does not. A named volume landing
/// inside the tree (`/work/tree/target`) is not the tree: what it holds
/// lives in the engine, not in the slot.
fn writes_the_tree(mount: &crate::engine::Mounted) -> bool {
    mount.writable && mount.destination == Path::new(crate::run::TREE_AT)
}

/// A container id as a human reads it: its first twelve characters.
fn short(id: &str) -> &str {
    id.get(..12).unwrap_or(id)
}

/// What a reset threw away, for the caller to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reset {
    pub slot: Slot,
    /// Whether the tree had uncommitted work.
    pub discarded: bool,
    /// The services whose containers were taken down so that their volumes
    /// could go — their containers only, never a volume with them.
    pub taken_down: Vec<String>,
    /// The named volumes that were actually removed.
    pub volumes: Vec<String>,
    /// The named volumes the engine would not remove, and why.
    pub failed: Vec<(String, String)>,
    /// What was removed from the slot's object store before it was read
    /// ([`git::unplant_objects`]): links and other entries that are neither
    /// a file nor a directory, each removed itself, never followed.
    pub unplanted: Vec<PathBuf>,
}

/// The named volumes of a slot whose names are fixed: the clean copy of
/// `HEAD` as it was kept before the proof container, and those every `nunki`
/// before per-mission state named after the
/// slot alone. The per-mission ones are named after a value frozen in each
/// mission's state ([`crate::state::MissionState::framing`]), which a
/// mission whose folder and state are gone no longer says: a reset finds
/// those by asking the engine, and keeps the ones [`owns`] says are the
/// slot's.
///
/// Listed here rather than derived from a profile file: a profile is
/// regenerated at every launch and may not exist at all, and a reset must be
/// able to clean a slot whose last profile is gone.
pub fn volumes_of(project: &Project, slot: &Slot) -> Vec<String> {
    let mut names = vec![
        // The copy as every nunki before the proof container kept it: per
        // slot, and written from an agent's container. Listed so that a reset
        // removes it; nothing mounts it any more.
        crate::exec::legacy_proof_volume(&slot.name),
        // The slot's own harness state, as every nunki before the state was
        // made per mission wrote it. Listed so that a reset still removes it;
        // nothing creates it any more.
        format!("nunki-{}-harness", slot.name),
        // Slots made before caches were a declared fragment carry this one.
        // Listed so a reset still removes it; nothing creates it any more.
        format!("nunki-{}-cargo", slot.name),
    ];
    for stack in project.config.stacks.iter().map(|s| &s.name) {
        // Per slot, as before they were per mission: nothing creates these
        // any more.
        for path in project.stack_writable(stack) {
            names.push(format!("nunki-{}-security-{}", slot.name, legacy(&path)));
        }
        for path in project.stack_caches(stack) {
            names.push(format!("nunki-{}-cache-{}", slot.name, legacy(&path)));
        }
    }
    names.sort();
    names.dedup();
    names
}

/// Whether a volume declared as `key` is one of slot `slot`'s own: a name
/// [`volumes_of`] lists, or a per-mission one, whatever the mission, its
/// framing or the role ([`crate::run::per_mission_prefixes`]). Never a
/// volume of the project's own services, which share the slot's Compose
/// project and are not nunki's to remove.
pub fn owns(project: &Project, slot: &Slot, key: &str) -> bool {
    volumes_of(project, slot).iter().any(|name| name == key)
        || crate::run::per_mission_prefixes(&slot.name)
            .iter()
            .any(|prefix| key.starts_with(prefix.as_str()))
}

/// A path as the per-slot volume names spelled it, before they were per
/// mission: anything a name cannot hold becomes `-`.
fn legacy(path: &str) -> String {
    path.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

pub fn rm(project: &Project, name: &str, force: bool) -> Result<Slot, SlotError> {
    let slot = find(project, name)?;
    if !force {
        if !git::is_clean(&slot.tree)? {
            return Err(SlotError::Dirty(name.to_string()));
        }
        let missing = git::commits_not_in(&slot.tree, &project.root)?;
        if !missing.is_empty() {
            return Err(SlotError::Unfetched {
                name: name.to_string(),
                branch: git::SlotGit::open(&slot.tree)?.current_branch()?,
                count: missing.len(),
                repository: project.root.display().to_string(),
                removed: String::new(),
            });
        }
    }
    std::fs::remove_dir_all(&slot.tree).map_err(|e| SlotError::Io(slot.tree.clone(), e))?;
    // Its mirror goes with it: a slot of the same name made later would
    // otherwise start from a mirror of this one.
    let mirror = git::mirror_of(&slot.tree);
    match std::fs::remove_dir_all(&mirror) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(SlotError::Io(mirror, e)),
    }
    // And where it was lifted: a slot of the same name made later is lifted
    // wherever the machine points then.
    forget_engines(project, name)?;
    Ok(slot)
}

/// A name that survives being a directory, a Compose project and a container
/// name (SPEC 4.2: Compose refuses anything but lowercase letters, digits,
/// `-` and `_`).
fn check_name(name: &str) -> Result<(), SlotError> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric());
    if ok {
        Ok(())
    } else {
        Err(SlotError::BadName(name.to_string()))
    }
}

/// Forget which engine slot `name`'s Compose projects — its own and the one
/// `nunki check` lifts for it — were lifted on
/// ([`crate::engine::routed::forget`]).
fn forget_engines(project: &Project, name: &str) -> Result<(), SlotError> {
    for compose in [
        crate::compose::project_name(&project.session(), name),
        crate::probe::compose_project(&project.session(), name),
    ] {
        let compose = compose.map_err(|e| SlotError::Engine(e.to_string()))?;
        crate::engine::routed::forget(project, &compose)
            .map_err(|e| SlotError::Engine(e.to_string()))?;
    }
    Ok(())
}
