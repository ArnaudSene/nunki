//! `nunki mission fetch` and `nunki push` (SPEC 4.2, verb table; 4.4; 4.5).
//!
//! The only verb that touches the forge in write, and the only place a
//! mission's commits leave their slot. Everything before it can be
//! autonomous **because** this one is not: the push happens on an explicit
//! human argument, and the merge is a human's on the forge.
//!
//! What it refuses, and why it can refuse it. A verdict is worth one commit
//! (SPEC 4.5), and `VERDICT.json` holds one verdict at a time — every role
//! overwrites it — so the file cannot answer "did the integrator pass, and on
//! what?" once the security agent has written. `nunki`'s state can, and that is
//! what is read here.
//!
//! The rule for the coder, since requiring a fresh coder verdict after every
//! commit would ask for something impossible: **the coder's verdict stays
//! valid as long as everything added after it is the integrator's wiring**,
//! judged by the same allowlist its own gate 4 uses. A commit after the
//! coder's that touches business code invalidates it, and the coder goes back
//! out in a volet.
//!
//! The rule for the security agent once its rounds are spent (SPEC 4.5):
//! the rigor caps its rounds, and once the cap is reached it is never
//! launched again, so a verdict on a later `HEAD` can never come. Its last
//! concluded verdict then stands for the commits after it — a `CLEAR` as it
//! is, a `FINDINGS` only once a human lifted it after it was concluded — and
//! those commits are named, in push's answer, as not attacked by the security
//! agent. While a round is left, nothing changes: a verdict on `HEAD`.

use crate::harness::Role;
use crate::mission::Verdict;
use crate::mission::flow::Stage;
use crate::project::{Project, SecurityFindings};
use crate::state::{MissionState, Store, lock::SlotLock};

#[derive(Debug, thiserror::Error)]
pub enum PushError {
    /// What would be published is not the commit the gates and verdicts
    /// judged (security round 3).
    #[error(
        "{at}, the branch {branch} is at {tip}, but the commit the gates and verdicts judged \
         is {judged}: nunki publishes only the judged commit, and {done}"
    )]
    NotJudged {
        branch: String,
        at: &'static str,
        tip: String,
        judged: String,
        done: &'static str,
    },
    /// The project has no forge token (SPEC 4.2, `nunki push`): refused
    /// before the fetch, so nothing leaves the slot and nothing reaches the
    /// forge. The message is [`crate::forge::Absent::refusal`]'s.
    #[error("{0} — nothing was fetched and nothing was pushed")]
    NoToken(String),
    /// The project's token file is there and refused (SPEC 4.2, `nunki
    /// push`): others can read it, or its mode could not be read. Refused
    /// at the same point as [`PushError::NoToken`], with
    /// [`crate::forge::Refused::refusal`]'s message.
    #[error("{0}. Nothing was fetched and nothing was pushed")]
    TokenRefused(String),
    /// The remote is not on GitHub (SPEC 4.2, `nunki push`): the project's
    /// token is a GitHub token, and nothing else may carry the push. Holds
    /// the remote as [`crate::forge::remote::shown`] prints it: without the
    /// userinfo of a URL, which can be the human's credential.
    #[error(
        "the remote `{REMOTE}` is {0}, on a forge nunki has no adapter for: nunki pushes only \
         to the GitHub repository a remote names, over HTTPS, with the project's token — \
         never with your own credentials. Nothing was fetched and nothing was pushed"
    )]
    NotOnGitHub(String),
    #[error(transparent)]
    ForgePush(#[from] crate::forge::git::GitPushError),
    #[error("mission {0} has not started — there is nothing to push")]
    NotStarted(String),
    #[error(
        "mission {mission} is at {stage:?}, not verified — `nunki verify {mission}` says what \
         it is waiting for. There is no flag to push past this"
    )]
    NotVerified { mission: String, stage: Stage },
    #[error(
        "pushing is the one thing that is not autonomous: say so on the command line \
         (`nunki push {0} --yes`) once you have read the pull request"
    )]
    NotAuthorised(String),
    #[error("the {role:?} has not concluded on {head} — it concluded on {on}")]
    VerdictElsewhere {
        role: Role,
        head: String,
        on: String,
    },
    #[error("the {role:?} has not concluded at all, and the mission declares it")]
    NoVerdict { role: Role },
    #[error("the {role:?} concluded {verdict:?}, and nothing red is ever pushed")]
    Red { role: Role, verdict: Verdict },
    #[error(
        "the security agent concluded FINDINGS and nobody lifted it on {0} — \
         `nunki mission accept` records who took the risk, and why; once the rounds are \
         spent, `--fixed-by <commit>` records a fix made after the last round instead"
    )]
    NotLifted(String),
    #[error(
        "the coder's verdict is on {coder}, and {commits} commit(s) after it touch more \
         than the integrator's wiring: {paths}. A commit after the coder's that touches \
         business code invalidates its verdict (SPEC 4.4)"
    )]
    NotOnlyWiring {
        coder: String,
        commits: usize,
        paths: String,
    },
    #[error("the coder's verdict is on {0}, which is not an ancestor of {1}")]
    NotAnAncestor(String, String),
    #[error(
        "the security rounds are spent and the last security verdict is on {on}, which is \
         not an ancestor of {head} — what follows it on another branch is not what came \
         after the last round"
    )]
    SecurityNotAnAncestor { on: String, head: String },
    #[error(
        "the repository is on {0}, which is the branch being fetched — git refuses to \
         fetch into the branch that is checked out. Move off it first"
    )]
    FetchingIntoCurrent(String),
    #[error("the repository has no remote named {0} — `git remote -v` says what it has")]
    NoRemote(String),
    #[error(
        "{count} equivalence proposal(s) await the HQ's ruling: {listed}. A proposal — \
         the coder's, or `nunki`'s from a ruling it matched — is not a ruling, and \
         nothing rests on one that nobody ruled: `nunki mission mutants {mission} --ratify \
         <survivor>` (or `--ratify --all`) makes it the HQ's equivalence, `nunki mission \
         mutants {mission} --refuse <survivor> --because <why>` sends it back to the coder"
    )]
    ProposalsAwait {
        mission: String,
        count: usize,
        listed: String,
    },
    #[error(
        "gate 7's rule no longer holds on the campaign as it stands — {owed}. A survivor \
         reopened after the gates needs a coder run: `nunki mission iterate {mission} \
         --because <why>` sends one"
    )]
    MutantsOwed { mission: String, owed: String },
    #[error(
        "mission {mission} is at `{rigor}` rigor, and {why} — a `{rigor}` mission is \
         pushed only on a measure of the pushed commit that passes: `nunki mission \
         mutants {mission}` runs the recheck"
    )]
    NotAtPushed {
        mission: String,
        rigor: crate::mission::Rigor,
        why: String,
    },
    #[error(
        "mission {mission} is at `{rigor}` rigor and {file} holds no mutation campaign — \
         no campaign, no push: `nunki mission mutants {mission}` runs one, and the same \
         verb, once the campaign has finished, writes it; `nunki push` reads it then"
    )]
    NoCampaign {
        mission: String,
        rigor: crate::mission::Rigor,
        file: &'static str,
    },
    /// A push that must withhold, over a `PR.md` that may still hold the
    /// section a security agent wrote under an older `nunki` (SPEC 4.5): see
    /// `old_security_headings`. Refused before anything leaves; nothing is
    /// cut. `findings` says what was lifted, as `withheld_as` words it.
    #[error(
        "mission {mission} stands on {findings}, and the project \
         withholds those from the pull request, but {pr} holds what reads as a Security \
         heading — {lines} — the section a security agent wrote there under an older nunki. \
         PR.md is sent as written, so nothing was pushed. Either edit {pr} and take that \
         section out or rename its heading (the HQ may edit it), or set `security_findings: \
         publish` in nunki.yaml to publish the findings"
    )]
    SecurityHeadingInPr {
        mission: String,
        pr: String,
        /// The findings the push stands on: accepted and not fixed, or
        /// fixed by a named commit.
        findings: String,
        /// Each line that fired, as `line N: <text>`, joined.
        lines: String,
    },
    /// The body `nunki push` would send is longer than the forge accepts
    /// ([`crate::forge::Forge::body_limit`]): refused before the fetch, so
    /// nothing leaves the slot and the forge is never asked. Without it, the
    /// branch is pushed and the forge then refuses the pull request.
    #[error(
        "mission {mission}: the pull request's body would be {length} bytes, and {forge} \
         accepts at most {limit} — {added} of those bytes are what nunki adds to {pr} (the \
         note on departures from the rigor and the Security section), the rest is {pr} \
         itself. Counted in bytes, not characters, so a body within the limit is never \
         refused for its length. Nothing was fetched and nothing was pushed: shorten {pr} \
         by {over} bytes at least (the HQ may edit it) and push again"
    )]
    BodyTooLong {
        mission: String,
        pr: String,
        forge: &'static str,
        /// The whole body, in bytes.
        length: usize,
        /// The forge's limit, in bytes.
        limit: usize,
        /// What `nunki` adds after `PR.md`'s own text, in bytes.
        added: usize,
        /// By how much `length` exceeds `limit`.
        over: usize,
    },
    #[error(transparent)]
    Mutants(#[from] crate::mutants::MutantsError),
    #[error(transparent)]
    Git(#[from] crate::git::GitError),
    #[error(transparent)]
    State(#[from] crate::state::StateError),
    #[error(transparent)]
    Lock(#[from] crate::state::LockError),
    #[error(transparent)]
    Slot(#[from] crate::slot::SlotError),
    #[error(transparent)]
    Gate(#[from] crate::gate::GateError),
}

/// The remote a mission is pushed to. One name, because a project with two
/// remotes has a decision to make that `nunki` must not make for it.
pub const REMOTE: &str = "origin";

/// Bring a mission's commits from its slot into the main repository.
///
/// This is the only way commits leave a slot (SPEC 4.2, "slots et
/// branches"), and it goes one way: into the repository, never back. The
/// repository is the human's, and `nunki` writes one ref in it and nothing else.
pub fn fetch(project: &Project, id: &str) -> Result<Fetched, PushError> {
    let store = Store::open(&project.hq_root)?;
    let state = store
        .load(id)
        .map_err(|_| PushError::NotStarted(id.to_string()))?;
    let slot = crate::slot::find(project, &state.slot)?;
    let judged = crate::git::slot_head(&slot.tree)?;
    fetch_judged(project, id, &judged)
}

/// [`fetch`], of the commit `judged` and of nothing else: refused, with
/// nothing fetched, when the slot's mission branch is not that commit — a
/// branch moved on past what the gates saw, or a `HEAD` detached from it.
pub fn fetch_judged(project: &Project, id: &str, judged: &str) -> Result<Fetched, PushError> {
    let store = Store::open(&project.hq_root)?;
    let state = store
        .load(id)
        .map_err(|_| PushError::NotStarted(id.to_string()))?;
    let slot = crate::slot::find(project, &state.slot)?;
    let branch = state.flow.header().branch.clone();

    // Git refuses to fetch into the branch that is checked out, and says so
    // in a message about refs. Said here instead, about the repository.
    if crate::git::current_branch(&project.root)? == branch {
        return Err(PushError::FetchingIntoCurrent(branch));
    }

    // Named in full everywhere: a tag of the same name would win over the
    // branch for a short name.
    let full = format!("refs/heads/{branch}");
    let before = crate::git::run(
        &project.root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{full}^{{commit}}"),
        ],
    )
    .ok()
    .filter(|s| !s.is_empty());
    // No `+`: a non-fast-forward is refused rather than forced. What is in
    // the repository was put there by a human or by an earlier fetch, and
    // overwriting it is not this verb's to do.
    // From the slot's host mirror, never from the slot: a fetch from a
    // path runs `upload-pack` there, under that repository's configuration,
    // and the slot's is its agent's (`git::SlotGit`).
    //
    // Exactly the mission's branch crosses, and nothing else: `--no-tags`,
    // or git would follow every tag of the mirror that points into the
    // fetched history, and a tag the agent named `dev` would shadow the
    // human's `dev` (security round 2).
    let mirror = crate::git::SlotGit::open(&slot.tree)?;
    // The branch the mirror holds — what the fetch would bring — is the
    // judged commit, or nothing crosses.
    let tip = mirror
        .run(&["rev-parse", "--verify", &format!("{full}^{{commit}}")])
        .unwrap_or_else(|_| "nothing".into());
    if tip != judged {
        return Err(PushError::NotJudged {
            branch,
            at: "in the slot",
            tip,
            judged: judged.to_string(),
            done: "nothing was fetched",
        });
    }
    crate::git::run(
        &project.root,
        &[
            "fetch",
            "--no-tags",
            &mirror.mirror().display().to_string(),
            &format!("{full}:{full}"),
        ],
    )?;
    let after = crate::git::head_of(&project.root, &full)?;
    Ok(Fetched {
        branch,
        head: after,
        was: before,
    })
}

/// The second check of [`push_to`]: the branch the fetch left in the
/// project is the judged commit, or nothing is pushed. The first, before the
/// fetch, is [`fetch_judged`]'s; this one holds even if that one is wrong.
fn is_judged(fetched: &Fetched, judged: &str) -> Result<(), PushError> {
    if fetched.head == judged {
        return Ok(());
    }
    Err(PushError::NotJudged {
        branch: fetched.branch.clone(),
        at: "in the project, after the fetch",
        tip: fetched.head.clone(),
        judged: judged.to_string(),
        done: "nothing was pushed",
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub branch: String,
    /// Where the branch is in the repository now.
    pub head: String,
    /// Where it was, if it was there at all.
    pub was: Option<String>,
}

/// What a push did, for the caller to print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pushed {
    pub branch: String,
    pub head: String,
    pub remote: String,
    pub pull_request: PullRequestState,
    /// The commits after the last security round, oldest first, as
    /// `<short sha> <subject>`: pushed because the rounds were spent, and
    /// not attacked by the security agent. Empty when its verdict is on
    /// `HEAD`, or when the mission has no security agent.
    pub not_attacked: Vec<String>,
    /// The findings `nunki` lifted itself, every one `LOW` or `INFO`, in the
    /// lift this push stands on, one line each (SPEC 4.5). Empty when the
    /// security verdict was a `CLEAR`, or a human lifted it.
    pub lifted_by_nunki: Vec<String>,
    /// What the Security section `nunki` wrote kept off the forge, when the
    /// security verdict the push stands on is a lifted `FINDINGS` and
    /// `nunki.yaml` withholds it (the default): the report and the findings,
    /// of which the section gives only the count. `None` when nothing was
    /// withheld.
    pub withheld: Option<Withheld>,
}

/// Where the pull request stands once the branch is on the forge.
///
/// Not a `Result`: by the time it is decided the push has **already
/// happened**, and it cannot be undone. A forge that refused the pull request
/// is reported next to a push that succeeded, never in place of it — a
/// `nunki push` that exited red after pushing would be retried, and the second
/// `git push` is a no-op that hides the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullRequestState {
    Opened(crate::forge::Opened),
    /// Left for the human to open, and why — with the exact address when
    /// `nunki` can work one out.
    ByHand {
        compare: Option<String>,
        why: String,
    },
}

/// Where a push goes, and the environment it starts from.
///
/// The binary has one value of it, [`Endpoints::github`]: GitHub's API and
/// GitHub for git, constants both, and the environment nunki was started
/// with — of which the push keeps `PATH` alone ([`crate::forge::git`]). Tests
/// build their own, to point the real clients at servers they control and to
/// hand the push an environment that holds the owner's credentials.
#[derive(Debug, Clone)]
pub struct Endpoints {
    /// The forge's API, for the pull request.
    pub api: String,
    /// The forge's address for git, with its trailing `/`.
    pub git: String,
    /// The environment nunki was started with.
    pub inherited: Vec<(std::ffi::OsString, std::ffi::OsString)>,
}

impl Endpoints {
    /// GitHub itself: the only addresses the token is ever sent to, and never
    /// read from the environment or from a configuration.
    pub fn github() -> Self {
        Self {
            api: crate::forge::github::API.to_string(),
            git: crate::forge::github::GIT.to_string(),
            inherited: std::env::vars_os().collect(),
        }
    }
}

/// Push a verified mission's branch, on an explicit human argument, and open
/// its pull request on the forge's real API.
pub fn push(project: &Project, id: &str, authorised: bool) -> Result<Pushed, PushError> {
    push_to(project, id, authorised, &Endpoints::github())
}

/// [`push`], against given [`Endpoints`] — how the tests point the real
/// clients at servers they control. The binary calls [`push`] only, so the
/// addresses the project's token goes to are never read from anything a
/// process inherits.
pub fn push_to(
    project: &Project,
    id: &str,
    authorised: bool,
    at: &Endpoints,
) -> Result<Pushed, PushError> {
    if !authorised {
        return Err(PushError::NotAuthorised(id.to_string()));
    }
    let store = Store::open(&project.hq_root)?;
    let mut state = store
        .load(id)
        .map_err(|_| PushError::NotStarted(id.to_string()))?;
    let _lock = SlotLock::acquire(&project.hq_root.join("locks"), &state.slot, "push")?;

    if !matches!(state.flow.stage(), Stage::Verified) {
        return Err(PushError::NotVerified {
            mission: id.to_string(),
            stage: state.flow.stage().clone(),
        });
    }

    let slot = crate::slot::find(project, &state.slot)?;
    let head = crate::git::slot_head(&slot.tree)?;
    let header = state.flow.header().clone();
    let Held {
        not_attacked,
        lifted_by_nunki,
        attacked,
    } = verdicts_hold(&slot, &state, &head)?;
    proposals_ruled(project, id)?;
    nothing_owed(project, id, &header, &slot.tree, &head)?;

    // The pull request: `PR.md` as the coder and the integrator wrote it,
    // sent as written, then the note on the rigor, then the Security section
    // `nunki` writes from the verdict the push stands on (SPEC 4.5). Nothing
    // here reads `PR.md` but for its title; the security agent cannot write
    // it, and what it said reaches the forge only through that section.
    let paths = crate::mission::dir::Paths::of(&project.hq_root, id);
    let text = std::fs::read_to_string(&paths.pr).unwrap_or_default();
    let request = crate::forge::PullRequest::from_markdown(&text, &header.branch, &header.base);
    let withhold = project.config.security_findings == SecurityFindings::Withhold;
    let section = attacked
        .as_ref()
        .map(|a| security_section(a, withhold, &not_attacked));
    let withheld = section.as_ref().and_then(|(_, withheld)| withheld.clone());
    // The one transition case: a section a security agent wrote in `PR.md`
    // under an older `nunki`, which a push sending `PR.md` as written would
    // publish. Refused, never cut, and only when the push must withhold.
    if let Some(withheld) = &withheld {
        let found = old_security_headings(&text);
        if !found.is_empty() {
            return Err(PushError::SecurityHeadingInPr {
                mission: id.to_string(),
                pr: paths.pr.display().to_string(),
                findings: withheld_as(withheld),
                lines: found.join("; "),
            });
        }
    }
    // What `PR.md` alone gives the body, so that a refusal for its length can
    // say how much of it `nunki` adds.
    let from_pr = request.as_ref().map_or(0, |r| r.body.len());
    let request = request.map(|r| {
        let body = with_overrides(&r.body, state.flow.overrides());
        crate::forge::PullRequest {
            body: match &section {
                Some((section, _)) => with_section(&body, section),
                None => body,
            },
            ..r
        }
    });

    // The project's own token, and no other, is a prerequisite (SPEC 4.2,
    // `nunki push`): without it nothing reaches the forge, so the refusal
    // comes before the fetch — nothing leaves the slot, nothing is pushed.
    // The machine-wide file a token used to live in is named, never read.
    let token = match crate::forge::credential(&project.home) {
        crate::forge::Credential::Token(token) => token,
        crate::forge::Credential::Absent(absent) => {
            return Err(PushError::NoToken(absent.refusal()));
        }
        // A file others can read, or one nunki cannot judge, is refused the
        // same way and at the same point: before anything leaves the slot.
        crate::forge::Credential::Refused(refused) => {
            return Err(PushError::TokenRefused(refused.refusal()));
        }
    };

    // Where the push goes, also before the fetch: the GitHub repository the
    // remote names, over HTTPS whatever form the remote has — an SSH remote
    // is pushed over HTTPS too, since an SSH key is the owner's personal
    // credential. A remote nunki has no adapter for has nothing the
    // project's token could push to.
    let remote = remote_url(project)?;
    let Some((forge, repo)) = crate::forge::of_remote_at(&remote, &at.api) else {
        return Err(PushError::NotOnGitHub(crate::forge::remote::shown(&remote)));
    };
    let pushed_to = crate::forge::git::url(&at.git, &repo)?;

    // A body the forge would refuse, also before the fetch: the forge
    // refuses the pull request only once the branch is on it, and a branch
    // pushed with no pull request is what a human then mends by hand. The
    // body is known by now; its limit is the forge's, in bytes.
    if let Some(request) = &request {
        let (length, limit) = (request.body.len(), forge.body_limit());
        if length > limit {
            return Err(PushError::BodyTooLong {
                mission: id.to_string(),
                pr: paths.pr.display().to_string(),
                forge: forge.name(),
                length,
                limit,
                added: length - from_pr,
                over: length - limit,
            });
        }
    }

    // Exactly the judged commit, by id: refused before the fetch when the
    // slot's branch is not it, and checked again on the project's side before
    // anything is pushed.
    let fetched = fetch_judged(project, id, &head)?;
    is_judged(&fetched, &head)?;
    // With the project's token and nothing else ([`crate::forge::git`]): the
    // owner's checkout is where the objects come from, and nothing of its
    // configuration is read.
    crate::forge::git::push(&crate::forge::git::Push {
        objects_of: &project.root,
        base: &at.git,
        repo: &repo,
        commit: &head,
        branch: &fetched.branch,
        token: &token,
        inherited: &at.inherited,
    })?;

    state.updated_at = crate::state::now_rfc3339();
    state.pushed = Some(crate::state::PushedAt {
        head: head.clone(),
        date: state.updated_at.clone(),
    });
    store.save(&state)?;

    // After the push, and under the same `--yes`: SPEC names one verb that
    // pushes the branch and opens the pull request, on one argument.
    let pull_request = open_pull_request(
        &token,
        forge.as_ref(),
        &repo,
        &header,
        &fetched.branch,
        &paths.pr,
        request,
    );
    Ok(Pushed {
        branch: fetched.branch.clone(),
        head,
        remote: pushed_to,
        pull_request,
        not_attacked,
        lifted_by_nunki,
        withheld,
    })
}

/// Open the pull request if everything it needs is there, and say which
/// piece is missing otherwise. Every branch but the last is a reason the
/// forge was never asked; the last is the forge's own answer.
///
/// `token` is the project's own, which [`push_to`] required before it
/// fetched anything: it is read once, there, and only handed on here.
///
/// `request` is `PR.md` as [`push_to`] read it, sent as written and followed
/// by the departures from the rigor and the Security section `nunki` writes,
/// or `None` when it says nothing a title could come from. `PR.md` itself is
/// never written.
fn open_pull_request(
    token: &crate::forge::Token,
    forge: &dyn crate::forge::Forge,
    repo: &crate::forge::Repo,
    header: &crate::mission::Header,
    branch: &str,
    pr_file: &std::path::Path,
    request: Option<crate::forge::PullRequest>,
) -> PullRequestState {
    // With no `PR.md`, or one that gives no title, there is no pull request
    // to open: the address a human would open one at is handed over.
    let Some(request) = request else {
        return PullRequestState::ByHand {
            compare: Some(forge.compare(repo, &header.base, branch)),
            why: format!(
                "{} says nothing a pull request could be titled with",
                pr_file.display()
            ),
        };
    };
    match forge.open(token.secret(), repo, &request) {
        Ok(opened) => PullRequestState::Opened(opened),
        Err(e) => PullRequestState::ByHand {
            compare: Some(forge.compare(repo, &header.base, branch)),
            why: e.to_string(),
        },
    }
}

/// Every equivalence proposed on the current campaign — by the coder, or by
/// `nunki` from a ruling it matched — has been ratified or refused by the HQ
/// (SPEC 4.4, gate 7).
///
/// Gate 7 counts a proposal as an outcome so that the mission is not stopped
/// for it; this is where it waits instead. The decision on an equivalence is
/// the HQ's, and a branch whose triage rests on a sentence nobody ruled on is
/// not pushed.
fn proposals_ruled(project: &Project, id: &str) -> Result<(), PushError> {
    let dir = crate::mission::dir::Paths::of(&project.hq_root, id).dir;
    let waiting = crate::mutants::awaiting_ruling(&dir)?;
    if waiting.is_empty() {
        return Ok(());
    }
    Err(PushError::ProposalsAwait {
        mission: id.to_string(),
        count: waiting.len(),
        listed: waiting
            .iter()
            .map(|p| {
                format!(
                    "`{}` ({}: {})",
                    crate::text::name(&p.id),
                    p.source(),
                    crate::text::brief(&p.why, 120)
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    })
}

/// Gate 7's rule still holds on the campaign as it stands
/// ([`crate::mutants::owed`]), with the threshold the gate used: the one
/// frozen in the header, or the project's for a header framed before it.
///
/// Asked again here because `Verified` is not proof of it any more once the
/// HQ has ruled after the gates: a refused proposal reopens its survivor,
/// and a branch carrying a mutant nobody answered is not pushed (security
/// round 1, MEDIUM).
///
/// And it fails closed: a mission whose rigor owes a campaign and whose
/// `MUTANTS.json` is missing or empty is not pushed. Gate 7 never lets such
/// a mission reach `Verified`, so the only way here is a file taken away
/// after the gates — and "nothing on file" must not read as "nothing owed"
/// (HQ review of the pull request, item 3).
///
/// It reads the coder's file as gate 7 does — only the outcomes the coder
/// may give, and every test one names must exist, as a whole word, in the
/// tree of `head`, the commit being pushed — and
/// its refusal names the entries it did not read (HQ review 3): a triage
/// rewritten after the gates is judged as the gate would have judged it.
///
/// At `standard` and `critical` alike, the measure on file must have run on
/// the pushed content (SPEC 4.4: one campaign, then a recheck), and so a
/// `killed` on a survivor it found alive there is no outcome, as at gate 7
/// ([`crate::mutants::refuted`]).
fn nothing_owed(
    project: &Project,
    id: &str,
    header: &crate::mission::Header,
    tree: &std::path::Path,
    head: &str,
) -> Result<(), PushError> {
    let dir = crate::mission::dir::Paths::of(&project.hq_root, id).dir;
    if header.rigor != crate::mission::Rigor::Prototype && crate::mutants::read(&dir)?.is_none() {
        return Err(PushError::NoCampaign {
            mission: id.to_string(),
            rigor: header.rigor,
            file: crate::mutants::FILE,
        });
    }
    if header.rigor != crate::mission::Rigor::Prototype
        && let Some(campaign) = crate::mutants::read(&dir)?
        && let Some(why) = not_at_pushed(tree, header, &campaign)?
    {
        return Err(PushError::NotAtPushed {
            mission: id.to_string(),
            rigor: header.rigor,
            why,
        });
    }
    let threshold = header
        .mutation_threshold
        .unwrap_or(project.config.mutation_threshold);
    // Past the check above, the measure on file ran on the pushed content:
    // a `killed` on a survivor it found alive there is no outcome.
    let here = true;
    let missing = match crate::mutants::read(&dir)? {
        Some(campaign) if header.rigor != crate::mission::Rigor::Prototype => {
            crate::gate::named_test_missing(
                tree,
                Some(head),
                &campaign,
                &crate::mutants::read_triage(&dir)?,
            )
        }
        _ => None,
    };
    // A test that does not exist first: the more precise of the two, and a
    // `killed` naming one is no claim the measure could refute.
    let owed = missing.or(crate::mutants::owed_on_file(
        &dir,
        header.rigor,
        threshold,
        here,
    )?);
    match owed {
        None => Ok(()),
        Some(owed) => Err(PushError::MutantsOwed {
            mission: id.to_string(),
            owed: match crate::mutants::foreign_said(&crate::mutants::foreign(&dir)?) {
                Some(refused) => format!("{owed}; {refused}"),
                None => owed,
            },
        }),
    }
}

/// Why `campaign` is not one a `standard` or `critical` mission is pushed on
/// (SPEC 4.4, 4.5), or `None` when it is: it must have run on the content of
/// `HEAD`, the commit being pushed — the same fingerprint gate 7 asks at the
/// final stage. The recheck, or the campaign when nothing moved since;
/// partial or full, judged on its reconstruction.
fn not_at_pushed(
    tree: &std::path::Path,
    header: &crate::mission::Header,
    campaign: &crate::mutants::Campaign,
) -> Result<Option<String>, PushError> {
    let want = crate::gate::campaign_on(tree, &header.base, &header.hardening)?.fingerprint;
    if campaign.fingerprint != want {
        return Ok(Some(format!(
            "the campaign on file ran on other content than the pushed commit ({} against {})",
            &campaign.fingerprint[..7.min(campaign.fingerprint.len())],
            &want[..7.min(want.len())]
        )));
    }
    Ok(None)
}

/// What the verdicts a push stands on leave to say.
struct Held {
    /// The commits the security agent did not attack because its rounds
    /// were spent — empty whenever its verdict is on `HEAD`.
    not_attacked: Vec<String>,
    /// The findings `nunki` lifted itself in the lift the push stands on.
    lifted_by_nunki: Vec<String>,
    /// The security verdict the push stands on, for the Security section
    /// `nunki` writes. `None` when the mission has no security round.
    attacked: Option<Attacked>,
}

/// The security verdict a push stands on: a `CLEAR`, or a `FINDINGS`
/// lifted rather than fixed.
struct Attacked {
    /// The commit the security agent concluded on.
    on: String,
    /// What its verdict said, as `nunki` kept it when it was concluded;
    /// `None` when it kept nothing (state an older `nunki` wrote).
    said: Option<crate::state::Said>,
    /// Who lifted it, one entry per lift, as the pull request names them,
    /// when it is a `FINDINGS`: its findings are not fixed. `None` on a
    /// `CLEAR`.
    lifted_by: Option<Vec<String>>,
    /// The fix the lift names, when the lift that decides says its findings
    /// were fixed after the last round rather than accepted (#162).
    fixed: Option<Fixed>,
}

/// A fix a human named when lifting the last `FINDINGS`: made after the
/// security agent's last round, never attacked by it, checked by the HQ.
struct Fixed {
    /// The fixing commit, its full id.
    commit: String,
    /// Who checked it, as the pull request names them.
    by: String,
    /// How they checked it: their `--because`.
    why: String,
}

impl Attacked {
    fn of(concluded: &crate::state::Concluded, lifted_by: Option<Vec<String>>) -> Self {
        Attacked {
            on: concluded.head.clone(),
            said: concluded.said.clone(),
            lifted_by,
            fixed: None,
        }
    }

    /// The same, lifted by `lifts`: the latest decides whether its findings
    /// were fixed or accepted. A plain `accept`, then a volet from
    /// `Verified`, then `accept --fixed-by` on the same last report is a
    /// reachable path, and the fix is the later word (#162).
    fn lifted(concluded: &crate::state::Concluded, lifts: &[&crate::state::Accepted]) -> Self {
        let latest = lifts.iter().max_by(|a, b| a.date.cmp(&b.date));
        Attacked {
            fixed: latest.and_then(|lift| {
                lift.fixed_by.as_ref().map(|commit| Fixed {
                    commit: commit.clone(),
                    by: lifted_by(&[lift]).join(" and "),
                    why: crate::text::one_line(&lift.why),
                })
            }),
            ..Attacked::of(concluded, Some(lifted_by(lifts)))
        }
    }
}

/// Who took each of `lifts`, as the pull request's note names them: the HQ,
/// by the name it lifted under, or `nunki` for findings below `MEDIUM`.
fn lifted_by(lifts: &[&crate::state::Accepted]) -> Vec<String> {
    let mut by: Vec<String> = Vec::new();
    for lift in lifts {
        let who = if lift.by_nunki {
            "nunki, every one being LOW or INFO".to_string()
        } else {
            format!("the HQ ({})", crate::text::one_line(&lift.who))
        };
        if !by.contains(&who) {
            by.push(who);
        }
    }
    by
}

/// Every precondition of SPEC 4.4, in the order a human would ask them.
fn verdicts_hold(
    slot: &crate::slot::Slot,
    state: &MissionState,
    head: &str,
) -> Result<Held, PushError> {
    let header = state.flow.header();

    if header.has_integration() {
        let concluded = state
            .concluded(Role::Integrator)
            .ok_or(PushError::NoVerdict {
                role: Role::Integrator,
            })?;
        on_this_commit(Role::Integrator, concluded, head)?;
        green(Role::Integrator, concluded.verdict)?;
    }

    let held = if header.has_security_agent() {
        security_holds(slot, state, head)?
    } else {
        Held {
            not_attacked: Vec::new(),
            lifted_by_nunki: Vec::new(),
            attacked: None,
        }
    };

    // The coder's, and the rule that makes it survive the integrator's
    // commits (SPEC 4.4, "le verdict et le `HEAD`, quand l'intégrateur
    // commite").
    let coder = state
        .concluded(Role::Coder)
        .ok_or(PushError::NoVerdict { role: Role::Coder })?;
    only_wiring_since(slot, &coder.head, head, header)?;
    Ok(held)
}

/// The security agent's precondition (SPEC 4.5).
///
/// While the mission has a round left, a verdict on `HEAD`: a later commit
/// can still be attacked, so it must be. Once the rounds are spent, no
/// verdict on a later commit can ever come, and asking for one would refuse
/// every mission with a volet after its last round. The last verdict then
/// stands for what came after it, and only that way: a `CLEAR` as it is, a
/// `FINDINGS` lifted after it was concluded — never one nobody lifted. What
/// came after is returned, to be named as not attacked.
///
/// A lift `nunki` recorded itself, on a report whose every finding is `LOW`
/// or `INFO`, is read by exactly these rules, and its findings are returned
/// so the push names them.
///
/// A prototype plays no round: there was never a security agent to
/// conclude, and none is asked for, as for `security: gates`. A header
/// framed today cannot carry both ([`crate::mission::Rigor::admits`]), but
/// a state frozen before that refusal can.
fn security_holds(
    slot: &crate::slot::Slot,
    state: &MissionState,
    head: &str,
) -> Result<Held, PushError> {
    let mut held = Held {
        not_attacked: Vec::new(),
        lifted_by_nunki: Vec::new(),
        attacked: None,
    };
    if state.flow.max_security_rounds() == 0 {
        return Ok(held);
    }
    let concluded = state
        .concluded(Role::Security)
        .ok_or(PushError::NoVerdict {
            role: Role::Security,
        })?;
    let spent = state.flow.security_rounds() >= state.flow.max_security_rounds();
    if !spent {
        on_this_commit(Role::Security, concluded, head)?;
        // The one verdict that may be overruled, and only by a lift on this
        // commit, with a reason: a human's through `nunki mission accept`,
        // or `nunki`'s own on a report below MEDIUM.
        if concluded.verdict == Some(Verdict::Findings) {
            let lifts: Vec<&crate::state::Accepted> = state
                .accepted_on(head)
                .into_iter()
                .filter(|a| a.finding.is_none())
                .collect();
            if lifts.is_empty() {
                return Err(PushError::NotLifted(head.to_string()));
            }
            held.lifted_by_nunki = by_nunki(&lifts);
            held.attacked = Some(Attacked::lifted(concluded, &lifts));
        } else {
            green(Role::Security, concluded.verdict)?;
            held.attacked = Some(Attacked::of(concluded, None));
        }
        return Ok(held);
    }

    // "What came after the last round" means something only on its branch.
    if !is_ancestor(&slot.tree, &concluded.head, head) {
        return Err(PushError::SecurityNotAnAncestor {
            on: concluded.head.clone(),
            head: head.to_string(),
        });
    }
    if concluded.verdict == Some(Verdict::Findings) {
        let lifts = lifted_after(&slot.tree, state, concluded, head);
        if lifts.is_empty() {
            return Err(PushError::NotLifted(head.to_string()));
        }
        held.lifted_by_nunki = by_nunki(&lifts);
        held.attacked = Some(Attacked::lifted(concluded, &lifts));
    } else {
        green(Role::Security, concluded.verdict)?;
        held.attacked = Some(Attacked::of(concluded, None));
    }
    held.not_attacked = not_attacked(&slot.tree, &concluded.head, head)?;
    Ok(held)
}

/// The findings `nunki` lifted itself among `lifts`, one line each.
fn by_nunki(lifts: &[&crate::state::Accepted]) -> Vec<String> {
    lifts
        .iter()
        .flat_map(|a| crate::findings::lifted_by_nunki(a))
        .collect()
}

/// The lifts of the verdict as a whole given after `concluded` was
/// concluded — on its commit or a later one of the branch being pushed, and
/// no earlier in time. A lift given on an earlier report is a decision about
/// that report, not about this one.
fn lifted_after<'s>(
    tree: &std::path::Path,
    state: &'s MissionState,
    concluded: &crate::state::Concluded,
    head: &str,
) -> Vec<&'s crate::state::Accepted> {
    state
        .accepted
        .iter()
        .filter(|a| {
            a.finding.is_none()
                && a.date >= concluded.date
                && is_ancestor(tree, &concluded.head, &a.head)
                && is_ancestor(tree, &a.head, head)
        })
        .collect()
}

/// Whether `older` is `newer` or one of its ancestors. Anything git cannot
/// answer — an unknown commit — is a no.
pub(crate) fn is_ancestor(tree: &std::path::Path, older: &str, newer: &str) -> bool {
    crate::git::on_slot(tree, &["merge-base", "--is-ancestor", older, newer]).is_ok()
}

/// The commits after `since` up to `head`, oldest first, each as
/// `<short sha> <subject>`: what the security agent did not attack once its
/// rounds were spent on `since` (SPEC 4.5). `nunki push` and the follow-up
/// note name them the same way.
pub fn not_attacked(
    tree: &std::path::Path,
    since: &str,
    head: &str,
) -> Result<Vec<String>, crate::git::GitError> {
    let out = crate::git::on_slot(
        tree,
        &[
            "log",
            "--reverse",
            "--abbrev=12",
            "--format=%h %s",
            &format!("{since}..{head}"),
        ],
    )?;
    // A subject is its author's text, printed by `push` and written into
    // `FOLLOWUP_HQ.md`: made printable here, once, for both.
    Ok(out.lines().map(crate::text::printable).collect())
}

fn on_this_commit(
    role: Role,
    concluded: &crate::state::Concluded,
    head: &str,
) -> Result<(), PushError> {
    if concluded.head == head {
        Ok(())
    } else {
        Err(PushError::VerdictElsewhere {
            role,
            head: head.to_string(),
            on: concluded.head.clone(),
        })
    }
}

fn green(role: Role, verdict: Option<Verdict>) -> Result<(), PushError> {
    match verdict {
        Some(v) if v.is_green() => Ok(()),
        Some(v) => Err(PushError::Red { role, verdict: v }),
        // Only the coder's is `None`, and it is not asked here.
        None => Err(PushError::NoVerdict { role }),
    }
}

/// Everything added after the coder's commit must be the integrator's wiring,
/// judged by the very allowlist its own gate 4 used.
fn only_wiring_since(
    slot: &crate::slot::Slot,
    coder: &str,
    head: &str,
    header: &crate::mission::Header,
) -> Result<(), PushError> {
    if coder == head {
        return Ok(());
    }
    // An ancestor, or the question means nothing: two commits on different
    // branches have a difference that is not "what was added".
    if crate::git::on_slot(&slot.tree, &["merge-base", "--is-ancestor", coder, head]).is_err() {
        return Err(PushError::NotAnAncestor(
            coder.to_string(),
            head.to_string(),
        ));
    }

    let wiring = match &header.integration {
        crate::mission::Integration::Services { wiring, .. } => wiring.clone(),
        // No integration mission, so nothing had the right to commit after
        // the coder — and something did.
        crate::mission::Integration::None { .. } => Vec::new(),
    };
    // `touched_paths` reads `<base>...HEAD`, and the slot is on `head` — the
    // gates refuse to run at all on a tree that is not (gate 1).
    // A commit, and said so: what the integrator added after the coder's
    // gates were green, never a base by name.
    let touched = crate::gate::touched_paths(&slot.tree, &crate::gate::Rev::commit(coder))?;
    let allowed = crate::gate::compile(&wiring)?;
    let outside: Vec<String> = touched
        .into_iter()
        .filter(|p| !allowed.is_match(p))
        .collect();
    if outside.is_empty() {
        return Ok(());
    }
    let commits = crate::git::on_slot(
        &slot.tree,
        &["rev-list", "--count", &format!("{coder}..{head}")],
    )?
    .trim()
    .parse()
    .unwrap_or(0);
    Err(PushError::NotOnlyWiring {
        coder: coder.to_string(),
        commits,
        paths: outside
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join(", "),
    })
}

/// The remote a mission is pushed to, as git holds it.
///
/// The address a human would open the pull request at is not worked out here
/// any more: it is the forge adapter's ([`crate::forge::Forge::compare`]), so
/// a remote on a forge `nunki` has no adapter for gets no address rather than
/// one shaped like somebody else's.
fn remote_url(project: &Project) -> Result<String, PushError> {
    crate::git::run(&project.root, &["remote", "get-url", REMOTE])
        .map_err(|_| PushError::NoRemote(REMOTE.to_string()))
}

/// Each departure from the rigor in one printable line — its date, what
/// the rigor said, and the HQ's reason — as `mission status` and the pull
/// request's note list them (SPEC 4.5).
pub fn overrides_said(overrides: &[crate::mission::flow::Override]) -> Vec<String> {
    overrides
        .iter()
        .map(|o| {
            crate::text::one_line(&format!(
                "{} — {}; set aside because: {}",
                o.date.split('T').next().unwrap_or_default(),
                o.departure,
                o.because
            ))
        })
        .collect()
}

/// The pull request's body, followed by the note on the rigor when the HQ
/// set it aside: every override, with its reason, so a reviewer on the
/// forge sees how often the rule gave way. `PR.md` is the agent's and is
/// left as it is; the note is added on the way to the forge.
pub fn with_overrides(body: &str, overrides: &[crate::mission::flow::Override]) -> String {
    if overrides.is_empty() {
        return body.to_string();
    }
    let lines: Vec<String> = overrides_said(overrides)
        .into_iter()
        .map(|said| format!("- {said}"))
        .collect();
    let note = format!(
        "## Departures from the rigor\n\nThe HQ set the mission's rigor aside {} time(s):\n\n{}",
        overrides.len(),
        lines.join("\n")
    );
    if body.trim().is_empty() {
        note
    } else {
        format!("{}\n\n{note}", body.trim_end())
    }
}

/// What `nunki push` kept off the forge: the security agent's report and
/// findings, once they are lifted — accepted, or fixed after the last round
/// and checked (`security_findings` in `nunki.yaml`). The Security section
/// `nunki` wrote says how many there are, how they were lifted, and nothing
/// else of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withheld {
    /// How many findings the security verdict lists; `None` when `nunki`
    /// holds no list of them it can read.
    pub findings: Option<usize>,
    /// The fix the lift names, when a human lifted them with `accept
    /// --fixed-by` (#162); `None` when they were accepted and not fixed.
    pub fixed: Option<FixedBy>,
}

/// The findings a push withholds, as a refusal names what the push stands
/// on: a `FINDINGS` accepted and not fixed, or one fixed by a named commit.
///
/// Never both: the latest lift alone decides fixed or accepted
/// (`Attacked::lifted`), and [`Withheld::fixed`] holds that one word.
fn withheld_as(withheld: &Withheld) -> String {
    match &withheld.fixed {
        None => "a FINDINGS accepted and not fixed".to_string(),
        Some(fixed) => format!(
            "a FINDINGS fixed after the security agent's last round, by commit {}, which it \
             did not attack, and checked by {}",
            fixed.commit, fixed.by
        ),
    }
}

/// A fix as the push says it: the commit, as the pull request names it, and
/// who checked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedBy {
    /// The fixing commit, shortened as the Security section names it.
    pub commit: String,
    /// Who checked it, as the Security section names them.
    pub by: String,
}

/// The paragraph that stands for findings withheld, written by `nunki` from
/// the verdict and the lifts: how many findings per severity, that they
/// were accepted and by whom, and that their details are withheld until
/// they are fixed. Nothing of a finding but its severity is read.
///
/// `findings` is the list `nunki` kept when the verdict was concluded, or
/// `None` when it kept none it can read: the note then says the count is
/// unknown rather than guess it. Returns the note and the count.
pub fn withheld_note(
    findings: Option<&crate::mission::FindingList>,
    by: &[String],
) -> (String, Option<usize>) {
    let (counted, count) = counted(findings);
    let note = format!(
        "The security review of this branch reported {counted}. They were accepted, not \
         fixed — by {} — and their details are withheld from this pull request until they \
         are fixed.",
        accepted_by(by)
    );
    (note, count)
}

/// The note for withheld findings that a human lifted as fixed after the last
/// round (#162): the count, the fixing commit, that the security agent did
/// not attack it and who checked it. Not the reason they gave, which can
/// describe the finding as well as the fix — the rule that withholds a
/// finding's words withholds those too — and no promise of publication once
/// fixed: a fix the agent never attacked does not open the report.
fn withheld_fixed_note(
    findings: Option<&crate::mission::FindingList>,
    fixed: &Fixed,
) -> (String, Option<usize>) {
    let (counted, count) = counted(findings);
    let note = format!(
        "The security review of this branch reported {counted}. They were fixed after the \
         security agent's last round, by commit `{}`, which the agent did not attack; {} \
         checked the fix. Their details are withheld from this pull request.",
        short(&fixed.commit),
        fixed.by
    );
    (note, count)
}

/// A commit as the pull request names it.
fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// How many findings per severity, as the notes say it, and how many in all
/// when `nunki` kept a list it can read.
fn counted(findings: Option<&crate::mission::FindingList>) -> (String, Option<usize>) {
    use crate::mission::{FindingList, Severity};
    let listed = match findings {
        Some(FindingList::Listed(findings)) => Some(findings),
        _ => None,
    };
    let counted = match listed {
        Some(findings) => {
            let mut per: Vec<String> = Vec::new();
            for severity in [
                Severity::High,
                Severity::Medium,
                Severity::Low,
                Severity::Info,
            ] {
                let n = findings
                    .iter()
                    .filter(|f| Severity::parse(&f.severity) == Some(severity))
                    .count();
                if n > 0 {
                    per.push(format!("{n} {severity}"));
                }
            }
            let unranked = findings
                .iter()
                .filter(|f| Severity::parse(&f.severity).is_none())
                .count();
            if unranked > 0 {
                per.push(format!("{unranked} unranked"));
            }
            if per.is_empty() {
                format!("{} finding(s)", findings.len())
            } else {
                format!("{} finding(s) — {}", findings.len(), per.join(", "))
            }
        }
        None => "findings whose number nunki could not read from the security agent's \
                 verdict"
            .to_string(),
    };
    (counted, listed.map(Vec::len))
}

/// Who accepted a `FINDINGS`, as the pull request names them.
fn accepted_by(by: &[String]) -> String {
    if by.is_empty() {
        "nobody nunki can name".to_string()
    } else {
        by.join(" and ")
    }
}

/// The pull request's Security section, written by `nunki` from the
/// security verdict the push stands on (SPEC 4.5), and what it withheld.
///
/// - On a `CLEAR`: the commit attacked, then the report as the agent wrote
///   it.
/// - On a lifted `FINDINGS` the project withholds: the note of
///   [`withheld_note`], and no word of the report, of a finding's title or
///   of a reason.
/// - On a lifted `FINDINGS` the project publishes: who accepted it, each
///   finding with its severity, its title and its reason, then the report.
///
/// Every form names the commits after the verdict that the security agent
/// did not attack, when there are some. What `nunki` did not keep when the
/// verdict was concluded is said to be unreadable, never read elsewhere.
///
/// The agent's prose comes last, and quoted ([`quoted`]): whatever it holds
/// renders inside the quote and ends with it, and nothing `nunki` writes
/// comes after it for it to disguise or swallow.
fn security_section(
    attacked: &Attacked,
    withhold: bool,
    not_attacked: &[String],
) -> (String, Option<Withheld>) {
    let mut parts: Vec<String> = Vec::new();
    let mut withheld = None;
    let findings = attacked.said.as_ref().and_then(|s| s.findings.as_ref());
    match (&attacked.lifted_by, &attacked.fixed) {
        (Some(_), Some(fixed)) if withhold => {
            let (note, count) = withheld_fixed_note(findings, fixed);
            parts.push(note);
            withheld = Some(Withheld {
                findings: count,
                fixed: Some(FixedBy {
                    commit: short(&fixed.commit).to_string(),
                    by: fixed.by.clone(),
                }),
            });
        }
        (Some(_), Some(fixed)) => parts.push(format!(
            "The security agent attacked commit `{}` and concluded FINDINGS. They were fixed \
             after its last round, by commit `{}`, which it did not attack; {} checked the \
             fix: {}",
            attacked.on,
            short(&fixed.commit),
            fixed.by,
            fixed.why
        )),
        (Some(by), None) if withhold => {
            let (note, count) = withheld_note(findings, by);
            parts.push(note);
            withheld = Some(Withheld {
                findings: count,
                fixed: None,
            });
        }
        (Some(by), None) => parts.push(format!(
            "The security agent attacked commit `{}` and concluded FINDINGS. They were \
             accepted, not fixed — by {}.",
            attacked.on,
            accepted_by(by)
        )),
        (None, _) => parts.push(format!(
            "The security agent attacked commit `{}` and concluded CLEAR.",
            attacked.on
        )),
    }
    if !not_attacked.is_empty() {
        let commits: Vec<String> = not_attacked.iter().map(|c| format!("- {c}")).collect();
        parts.push(format!(
            "The security agent's rounds were spent, and it did not attack the commits \
             pushed after it:\n\n{}",
            commits.join("\n")
        ));
    }
    if withheld.is_none() {
        if attacked.lifted_by.is_some() {
            parts.push(findings_published(findings));
        }
        parts.push(match &attacked.said {
            Some(said) => format!("Its report, as it wrote it:\n\n{}", quoted(&said.report)),
            None => "Its report could not be read: nunki kept none when the verdict was \
                     concluded."
                .to_string(),
        });
    }
    (format!("## Security\n\n{}", parts.join("\n\n")), withheld)
}

/// The findings of a `FINDINGS` the project publishes, one line each: its
/// severity, its title and its reason, as the agent wrote them, each made
/// one printable line.
fn findings_published(findings: Option<&crate::mission::FindingList>) -> String {
    let Some(crate::mission::FindingList::Listed(findings)) = findings else {
        return "Its findings could not be read: nunki kept no list it can read with the \
                verdict."
            .to_string();
    };
    if findings.is_empty() {
        return "Its findings: none listed.".to_string();
    }
    let lines: Vec<String> = findings
        .iter()
        .map(|f| {
            let line = format!(
                "- {}: {}",
                crate::text::one_line(&f.severity),
                crate::text::one_line(&f.title)
            );
            match &f.why_acceptable {
                Some(why) => format!("{line} — accepted because: {}", crate::text::one_line(why)),
                None => line,
            }
        })
        .collect();
    format!("Its findings:\n\n{}", lines.join("\n"))
}

/// `text` as a Markdown block quote, every line of it inside: printable
/// first ([`crate::text::printable`]), which leaves `\n` as the only line
/// break — a lone `\r`, which the forge reads as one, is shown as its
/// escape — so no line of the text can start outside the quote.
fn quoted(text: &str) -> String {
    crate::text::printable(text)
        .trim_end()
        .lines()
        .map(|line| {
            if line.is_empty() {
                ">".to_string()
            } else {
                format!("> {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The lines of `pr` on which a `#` comes before the first letter, and
/// that letter starts `security`, in any case: `## Security review`,
/// `> ## Security`, `## **Security**`. Each as `line N: <text>`, in order.
/// Line breaks are the forge's: `\n`, `\r\n`, and a lone `\r`.
///
/// **This is not the guard, and it is coarse on purpose** (SPEC 4.5). The
/// guard is that the security agent cannot write `PR.md`: its profile does
/// not mount it. This catches the one thing that guard cannot: a section a
/// cooperative security agent wrote under an older `nunki`, as its role then
/// told it to, in a mission still running. A push that must withhold
/// refuses over such a line, and in doing so reminds the HQ to read
/// `PR.md`. It refuses; it never cuts, and it decides nowhere where a
/// section ends.
///
/// It reads no Markdown, and it is not trying to. A heading in another form
/// — `<h2>Security</h2>`, `Security` underlined with `===`, a heading that
/// begins with another word — passes, and falls under the stated limit:
/// what the coder or the integrator writes in `PR.md` is published as
/// written, a finding they describe included. `nunki` does not read their
/// prose; the HQ reads `PR.md` before a push.
fn old_security_headings(pr: &str) -> Vec<String> {
    pr.replace("\r\n", "\n")
        .split(['\n', '\r'])
        .enumerate()
        .filter_map(|(n, line)| {
            let first = line.find(char::is_alphabetic)?;
            (line[..first].contains('#') && line[first..].to_lowercase().starts_with("security"))
                .then(|| format!("line {}: {}", n + 1, crate::text::one_line(line)))
        })
        .collect()
}

/// `body` followed by `section`, a blank line between them; `section` alone
/// when the body is empty.
fn with_section(body: &str, section: &str) -> String {
    if body.trim().is_empty() {
        section.to_string()
    } else {
        format!("{}\n\n{section}", body.trim_end())
    }
}

/// What `nunki push` prints once the push is done, one line each: the branch
/// and where it went, what the security agent did not see, and where the
/// pull request stands. The binary prints it as it is; it lives here so that
/// what the human reads can be read by a test without pushing to the real
/// forge.
pub fn said(pushed: &Pushed) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push(format!("pushed    {} → {}", pushed.branch, pushed.remote));
    lines.push(format!(
        "head      {}",
        &pushed.head[..12.min(pushed.head.len())]
    ));
    // Pushed on a spent round cap (SPEC 4.5): said before the
    // pull request, so whoever opens it reads what the
    // security agent never saw.
    if !pushed.not_attacked.is_empty() {
        lines.push(String::from(
            "security  the rounds were spent; not attacked by the security agent:",
        ));
        for commit in &pushed.not_attacked {
            lines.push(format!("          {commit}"));
        }
    }
    // A lift nobody typed (SPEC 4.5): said here, so whoever
    // opens the pull request reads what was accepted, and by
    // whom.
    if !pushed.lifted_by_nunki.is_empty() {
        lines.push("security  accepted by nunki (LOW/INFO):".to_string());
        for finding in &pushed.lifted_by_nunki {
            lines.push(format!("          {}", crate::text::one_line(finding)));
        }
    }
    // Lifted findings are not published by default
    // (`security_findings` in nunki.yaml): said here, with how
    // many and how they were lifted — the same words as the
    // Security section nunki wrote, so the console never says
    // "not fixed" of findings the section says were fixed.
    let withheld = pushed.withheld.as_ref();
    if let Some(w) = withheld {
        let findings = match w.findings {
            Some(n) => format!("{n} finding(s)"),
            None => "findings nunki could not count".to_string(),
        };
        lines.push(match &w.fixed {
            Some(fixed) => format!(
                "security  withheld from the pull request: the security agent's \
                 report and its {findings}, fixed after its last round by commit \
                 {}, which it did not attack, and checked by {} — the Security \
                 section nunki wrote says how many, and who checked the fix",
                fixed.commit, fixed.by
            ),
            None => format!(
                "security  withheld from the pull request: the security agent's \
                 report and its {findings}, accepted and not fixed — the Security \
                 section nunki wrote says how many, and who accepted them"
            ),
        });
    }
    match &pushed.pull_request {
        crate::push::PullRequestState::Opened(crate::forge::Opened::Created(url)) => {
            lines.push(format!("opened    {url}"));
        }
        crate::push::PullRequestState::Opened(crate::forge::Opened::AlreadyOpen(url)) => {
            lines.push(format!("updated   {url}"));
            lines.push(String::from(
                "          it was already open; this push is on it now",
            ));
        }
        // The push succeeded; only the pull request is left
        // to the human, and the exit code says the push.
        crate::push::PullRequestState::ByHand { compare, why } => {
            lines.push(format!("pull request not opened by nunki: {why}"));
            if let Some(url) = compare {
                lines.push(format!("          open it yourself at {url}"));
            }
            if withheld.is_some() {
                lines.push(String::from(
                    "          the findings stay withheld: publish nothing of \
                     the security agent's report or of VERDICT.json",
                ));
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project-side tip that is not the judged commit is refused, naming
    /// both, whatever the check before the fetch let through.
    #[test]
    fn a_fetched_tip_that_is_not_the_judged_commit_is_never_pushed() {
        let fetched = |head: &str| Fetched {
            branch: "mission/x".into(),
            head: head.into(),
            was: None,
        };
        assert!(is_judged(&fetched("aaa"), "aaa").is_ok());
        let err = is_judged(&fetched("bbb"), "aaa").unwrap_err().to_string();
        assert!(err.contains("at bbb"), "{err}");
        assert!(err.contains("judged is aaa"), "{err}");
        assert!(err.contains("nothing was pushed"), "{err}");
    }
}
