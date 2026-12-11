# Working on nunki

The rules of this place. They apply to every agent and every human working in
this repository, whichever harness is driving — Claude Code, Codex, OpenCode
or another. `CLAUDE.md` is a symlink to this file; there is one set of rules,
not one per tool.

## 1. What this project is

`nunki` is a **mission orchestrator for AI coding agents**. A human frames
a mission, `nunki` runs it in an isolated slot with a coder, an integrator and a
security agent, gates the result, and hands the push back to the human.

It is **not a scaffolder**. It does not create projects, choose stacks, or
generate application code. If a change starts to look like project generation,
it is out of scope — say so rather than build it.

`SPEC.md` at the repository root is the authority on what the system does and
why. It is written in French, by choice, as is `design/`. Read the section
your change touches before changing anything, and cite the section number in
doc comments (`SPEC 4.1 bis`, `SPEC 4.5`). If the code and the spec disagree,
one of the two is wrong and the discrepancy is the finding — do not silently
pick a side.

**`SPEC.md` is being replaced by `design/`.** Until `design/STATE.md`
records gate G12, `design/` is the specification being written, not yet a
reference for a change. Until the code cites `design/`'s identifiers, a
migration that follows gate G12, `SPEC.md` stays the reference for the
code. Until G12, no change alters the behaviour `SPEC.md` describes,
except small fixes and a security fix the owner has approved. `design/`
changes only in a design session the owner leads. After G12, once the code
cites `design/`'s identifiers instead of `SPEC.md`'s sections, `design/` is
the only specification and `SPEC.md` is removed.

## 2. Language

Everything that lands in this repository or on the forge is **English**:
source, comments, doc comments, documentation, commit messages, pull request
titles and descriptions, issue text, review comments.

The exceptions, all deliberate: `SPEC.md`; `design/`, the specification in
the design guide's format (`language: fr` in `design.config.yaml`), whose
identifiers, names meant for code and acceptance criteria (Gherkin) stay in
English; and the HQ files that live outside this repository, under `hq/` in
this project's own home — the one `nunki sessions` names (journal,
dashboard, discussions) — those belong to the project's owner and stay in
French.

## 3. Git

- **Never commit to `dev` or `main`, and never push to them.** Work on a
  branch (`feat/…`, `fix/…`, `docs/…`) and open a pull request **targeting
  `dev`**. One piece of work, one branch, one pull request. A release's
  pull request is the one that targets `main` ("Releases", below).
- **Never commit without being asked.** The owner decides when work is
  committed and when it is pushed. Ask; do not infer approval from silence or
  from a green test run.
  A nunki run is asked: its mission and its run message ask the coder and
  the integrator to commit on the mission's branch, and nothing else.
- **Never force-push a shared branch**, never rewrite published history,
  never `git add -A` without looking at what it swept in.
- Commit messages say **what changed and why it had to**, not what files were
  touched. A subject line under ~72 characters, then a body that a reader six
  months from now can act on. When a decision rests on a measurement rather
  than on reasoning, put the measurement in the message.
- **Never put a harness session link in a pull request.** Whatever
  attribution a harness suggests, a pull request description is read by
  people who cannot open that link and should not have to; it carries the
  change and its reasons, nothing else. Commit messages end with the session
  link on its own line — that is a trailer in the repository's own history,
  not something published on the forge.

### Releases

`main` holds what is released, and nothing else: work lands on `dev`, and
reaches `main` only through a release's pull request. A release is a
`v<version>` tag on the commit that pull request's merge made on `main`,
and **only the owner tags**: no agent creates, moves or pushes a tag.
Pushing the tag is the whole gesture. `.github/workflows/release.yml` checks it, plays `ci.yml`
again on the tagged commit, and publishes the release with the version's
section of `CHANGELOG.md` as its notes. A tag that fails a check publishes
nothing, and the run's log says why.

To cut one:

1. On a branch, raise `version` in `Cargo.toml` (`cargo build` carries it
   into `Cargo.lock`) and the tag in the README's install line. In
   `CHANGELOG.md`, write the new version's section under `## [Unreleased]`,
   headed `## [<version>] - <date>`, from what `[Unreleased]` holds and the
   pull requests merged since the last tag
   (`git log --merges v<last>..origin/dev`). Write it for someone who uses
   `nunki`, not by copying titles. Empty `[Unreleased]` and update the
   links at the bottom. CI reads the changelog, and goes red when the
   version `Cargo.toml` names has no dated section. Open the pull request
   to `dev`.
2. A new version renames the firewall and prober images
   (`nunki/firewall:<version>`), and a launch refuses until
   `nunki slot rebuild` has built them. Say so in the version's section.
3. Once it is merged, cut a branch `release/v<version>` at its merge
   commit, and open a pull request from it to `main`. A branch fixed at
   that commit rather than `dev` itself, so that a pull request merged into
   `dev` meanwhile does not ride into the release:

   ```sh
   git fetch origin
   git push origin "$(gh pr view <number> --json mergeCommit --jq .mergeCommit.oid):refs/heads/release/v<version>"
   gh pr create --base main --head release/v<version> --title "Release <version>" --body "Brings main up to v<version>."
   ```

4. The owner merges it with **a merge commit, never a squash or a
   rebase**: either would give `main` commits `dev` does not have, and the
   next release would conflict with this one. Then the owner tags `main`
   and pushes the tag:

   ```sh
   git fetch origin
   git tag -a v<version> origin/main -m "nunki <version>"
   git push origin v<version>
   ```

## 4. Proof

The doctrine of this project is that **a restriction is worth what its proof
is worth**. Applied to our own work:

- **Prove by executing.** Do not claim a command works, a flag exists, or an
  engine behaves a certain way because it reads that way in documentation.
  Run it, and put the result in the commit message.
- **A test that cannot fail proves nothing.** After writing a test for a
  decision, break the decision line and check the test goes red. Do this by
  hand for every load-bearing line.
- **A probe is worth nothing if it would fail without the guard.** A
  firewall probe "passes" when the address is unreachable anyway. Before
  trusting a negative result, verify the same attempt succeeds in an
  unguarded container.
- **A check that cannot say "I do not know" will lie.** A liveness answer
  squeezed into a `bool` reports an engine that did not answer, a container
  taken down and a machine that slept as one thing: a dead agent. Whenever a
  question can fail for a reason that is not about its subject, that reason
  gets its own answer, or a false defect ends up in a pull request.
- **Report faithfully.** If something is untested, say which part. If a test
  was skipped, say so. Never describe intended behaviour as verified. A
  finding that turns out to be wrong is corrected where it was published, not
  quietly dropped.

## 5. Tests

- Integration tests live in `tests/<area>.rs`, one file per area, and are
  named as sentences: `the_agent_joins_the_firewall_and_waits_for_it`.
- **Golden files** under `tests/fixtures/` freeze generated output.
  Regenerate with `HQ_BLESS=1 cargo test --test compose` and **read the diff**
  — a golden refreshed without reading it is a test deleted.
- **Live tests are `#[ignore]`d** and never run in CI: one needs a human's
  subscription, the others lift real containers. Run them by hand after
  touching what they cover, and say in the commit message that you did:

  ```sh
  cargo test --test claude_code -- --ignored     # a real headless run
  cargo test --test firewall   -- --ignored      # a real fenced pair
  ```

- A test needing a container engine must **skip cleanly** without one, not
  fail: CI runs on macOS where there is none.
- Tests that drive a container engine honour `HQ_COMPOSE`, so the same
  battery can be replayed under another version. The development machine and
  CI are three major versions apart on purpose — that gap is the only
  cross-version coverage this project has:

  ```sh
  HQ_COMPOSE=/path/to/docker-compose-2.38.2 cargo test --test firewall -- --ignored
  ```
- Never weaken a test to make it pass. If a test is wrong, fix the test in
  its own commit and say why it was wrong.

## 6. Rust

- Edition 2024, minimum 1.89, licence Apache-2.0. One binary `nunki`, one
  library.
- Before every commit, all six, and they must be silent — each read from
  its own exit code, never through a pipe:

  ```sh
  cargo fmt --all
  cargo clippy --all-targets --all-features -- -D warnings
  cargo test --all-features
  cargo deny check              # licences, bans, sources
  cargo audit --deny warnings   # known vulnerabilities (RustSec)
  RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --document-private-items
  ```

  `cargo audit` is not redundant with `cargo deny`: CI plays both, because
  one can catch an advisory in a dependency the other lets through.
  `cargo doc` catches a doc link that leads nowhere, which nothing else
  reads; private items included, because a dead link is as wrong there.
  An item under one platform's `cfg` is documented on that platform alone,
  so CI plays it on macOS and Linux.

- Module layout follows the spec, not the other way round: `harness/`
  (SPEC 4.3), `mission/` (4.1, 4.5), `state/` (4.2), `compose/` (4.2),
  `perimeter/` (4.1 bis).
- **Boundaries are traits** with a fake implementation for tests: `Harness`
  for the coding agent, `Spawner` for launching processes, `Engine` for the
  container engine and `Forge` for the forge. Nothing harness-specific,
  engine-specific or forge-specific leaks past its boundary.
- No `unwrap()` or `panic!()` on anything a user's environment can cause —
  return an error that names the file, the path or the value. `expect()` is
  acceptable only for an invariant the code itself guarantees, with the
  reason in the message.
- Errors are `thiserror` enums whose messages a human can act on without
  reading the source.

## 7. Dependencies

- **crates.io only.** No git dependencies: a git dependency is one nobody
  reviews. `deny.toml` enforces this, along with the permissive licence list
  and the ban on wildcard versions.
- Adding a dependency is a decision, not a reflex. Prefer the standard
  library; prefer a few lines of our own over a crate we would not read.
- In CI, **only GitHub's own actions** (`checkout`, `cache`). rustup ships
  with the runners and installs the toolchain `rust-toolchain.toml` pins,
  the one every developer and every mission image use. An action nobody
  reads is a dependency nobody
  reviews. Those are referenced by **major tag**, so a patch-level fix
  arrives on its own; the digest a tag could hide protects against a threat
  already inside GitHub's trust boundary, which is the runner's anyway. If a
  third-party action ever earns its place, it is **pinned to a commit
  digest** with the version in a comment — different owner, different rule.

## 8. What `nunki` may never do

These are the product's own restrictions (SPEC 3), and they constrain what we
are allowed to implement:

- `nunki` **never writes into a repository it orchestrates** beyond what
  `nunki init` explicitly deposits, never deletes a file it did not create,
  never keeps a manifest of ownership.
- A target project's stack fragments — Dockerfile, allowlist, battery,
  campaign, launch script — belong to **that project**, and live in its home
  (`~/.nunki/<id>/stacks/`, the session's), never in its repository. They are
  what `nunki init` writes for it; they are not where `nunki` keeps its own
  assets.
- No agent ever pushes, merges, or reaches the forge. `nunki push` does, on an
  explicit human argument, and it is the only verb that touches the forge in
  write.
- An agent container holds **no capability**, runs under the host's uid, and
  its perimeter is enforced by a sidecar it cannot reach — never by a hook,
  which is comfort and not enforcement.
- Guards must hold **without any harness cooperation**: container, git and
  review gates are the enforcement. Anything relying on a specific harness is
  a convenience, and must be described as one.

## 9. Scope and judgement

- Do what was asked, in full. Do not narrow the scope quietly, and do not
  widen it because something nearby looked improvable.
- If part of the work is blocked, finish everything else and say plainly what
  is left and why.
- When a decision genuinely belongs to the owner — an architecture fork, a
  naming convention, anything that changes `SPEC.md` or `design/` — put the
  options and a recommendation in front of the owner and wait. Everything
  else, decide and move.
- Uncertainty is stated once, plainly, and then the work continues under a
  named assumption.
