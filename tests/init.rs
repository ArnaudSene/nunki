//! `nunki init` (SPEC 4.2, 3.3): creates what is absent, never overwrites what
//! a human edits, keeps no manifest, and can be run again.

use std::path::Path;

use nunki::init::{Action, InitError, KNOWN_STACKS, init};

fn created(actions: &[Action], name: &str) -> bool {
    actions
        .iter()
        .any(|a| matches!(a, Action::Created(p) if p.ends_with(name)))
}

fn kept(actions: &[Action], name: &str) -> Option<String> {
    actions.iter().find_map(|a| match a {
        Action::LeftAlone(p, why) if p.ends_with(name) => Some(why.clone()),
        _ => None,
    })
}

fn fresh() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let nunki = dir.path().join("nunki");
    std::fs::create_dir_all(&root).unwrap();
    (dir, root, nunki)
}

/// A shell to run a stack's script in, with no campaign variable inherited.
///
/// The battery runs inside a campaign too: cargo-mutants runs the test suite
/// against every mutant, with the campaign's `NUNKI_BASE` set. A template
/// spawned here inherited it, took the campaign's base for its own, and three
/// tests failed under the campaign and passed outside it, so the unmutated
/// baseline failed and the campaign measured nothing (security round 1 on
/// this mission). `NUNKI_MUTATION_JOBS` is removed for the same reason: a
/// template test asserting the command a campaign runs without it would see the
/// enclosing campaign's. So is every other variable a campaign is handed
/// ([`nunki::mutants::CAMPAIGN_ENV`]): the budget's, added after this, were
/// not, and run with an inherited `NUNKI_MUTATION_BUDGET` eighteen tests
/// failed, here and in `tests/mutants.rs`. A test that wants one of them sets
/// it after this.
fn sh() -> std::process::Command {
    let mut command = std::process::Command::new("sh");
    for variable in nunki::mutants::CAMPAIGN_ENV {
        command.env_remove(variable);
    }
    command
}

/// The home every test here gives `init`: beside the repository, and never
/// the real `~/.nunki`.
fn home(root: &Path) -> std::path::PathBuf {
    root.with_file_name("nunki")
}

#[test]
fn a_fresh_repository_gets_everything_it_needs() {
    let (_d, root, nunki) = fresh();
    let actions = init(&root, &nunki, &["rust".to_string()]).unwrap();

    for name in ["AGENTS.md", "CLAUDE.md", ".gitattributes"] {
        assert!(created(&actions, name), "{name} missing from {actions:?}");
        assert!(root.join(name).exists());
    }
    // And nothing else: the configuration and the fragments are tooling, and
    // tooling is not the project's to carry in its history.
    let mut in_tree: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    in_tree.sort();
    assert_eq!(in_tree, [".gitattributes", "AGENTS.md", "CLAUDE.md"]);

    assert!(created(&actions, "nunki.yaml"), "{actions:?}");
    assert!(nunki.join("nunki.yaml").is_file());
    // The HQ, outside the tree, is where everything nunki owns lives.
    for dir in ["state", "locks", "missions"] {
        assert!(nunki.join("hq").join(dir).is_dir(), "{dir} missing");
    }
    // A stack fragment that says something rather than an empty directory.
    let allow = std::fs::read_to_string(home(&root).join("stacks/rust/allow.txt")).unwrap();
    assert!(allow.contains("index.crates.io"), "{allow}");
    assert!(
        !allow.contains("github.com"),
        "a fragment must not carry a forge domain: {allow}"
    );
    assert!(home(&root).join("stacks/rust/prepush.sh").exists());
    // The import alone: a Claude Code that reads AGENTS.md by itself never
    // reads it twice, and one that does not reads it through this.
    assert_eq!(
        std::fs::read_to_string(root.join("CLAUDE.md")).unwrap(),
        "@AGENTS.md\n"
    );
}

/// The AGENTS.md `init` writes is a starting point for the project's own
/// rules, and carries nothing of `nunki`'s. What the gates require reaches
/// every agent in its role prompt, at every run (SPEC 4.1), so a project
/// that keeps an AGENTS.md of its own loses none of it — and a copy here
/// only drifted from the prompt: the last one sent agents to `nunki.yaml`,
/// which no container mounts.
#[test]
fn the_rules_it_writes_are_the_projects_and_leave_nunkis_to_the_role_prompt() {
    use nunki::harness::Role;
    use nunki::project::ProtectedPaths;

    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let rules = std::fs::read_to_string(root.join("AGENTS.md")).unwrap();
    let coder = nunki::role::prompt(
        Role::Coder,
        &nunki::role::Protected {
            branches: &[],
            paths: &ProtectedPaths::default(),
            services_file: None,
        },
    );

    // What the gates require, each said in the prompt and nowhere here.
    for contract in [
        "ÉTAT DE REPRISE",
        "Lot: <lot>",
        "PR.md",
        "VERDICT.json",
        "MUTANTS.triage.json",
        "no database, no queue",
        "Co-Authored-By",
    ] {
        assert!(
            !rules.contains(contract),
            "{contract:?} is the role prompt's, not the project's: {rules}"
        );
        assert!(
            coder.contains(contract),
            "{contract:?} left the template, so the prompt has to carry it: {coder}"
        );
    }
    assert!(
        !rules.contains("nunki.yaml"),
        "no agent can read it: {rules}"
    );

    let flat = rules.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("it reaches each of them in its role prompt, at every run"),
        "the human editing it is told where nunki's rules went: {rules}"
    );
    assert!(
        flat.contains("An agent `nunki` runs has nobody to ask"),
        "a project rule that says to ask first stops an agent: {rules}"
    );
}

/// A kept AGENTS.md is the project's, and the summary says why nothing of
/// nunki's is missing from it — the question a human asks on reading
/// "kept".
#[test]
fn a_kept_agents_md_is_said_to_be_the_projects() {
    let (_d, root, nunki) = fresh();
    std::fs::write(root.join("AGENTS.md"), "# ours\n").unwrap();
    let actions = init(&root, &nunki, &[]).unwrap();

    let why = kept(&actions, "AGENTS.md").expect("AGENTS.md should be reported");
    assert!(why.contains("it is the project's"), "{why}");
    assert!(why.contains("role prompt"), "{why}");
    // nunki.yaml keeps the plain reason.
    let why = kept(&init(&root, &nunki, &[]).unwrap(), "nunki.yaml").unwrap();
    assert!(
        why.contains("never overwrites a file a human edits"),
        "{why}"
    );
}

/// The image a project builds carries the security updates published since
/// its base tag was cut.
///
/// A scan goes red on packages such as `libpcre2-8-0`, carrying HIGH CVEs
/// with a fix already published. Such a package arrives with `debian:bookworm-slim` and
/// is installed by no line of this Dockerfile, so nothing but an `upgrade`
/// moves it; pulling the base tag again does nothing while the tag itself
/// has not been rebuilt.
#[test]
fn the_image_it_writes_applies_the_security_updates_of_its_base() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let dockerfile = std::fs::read_to_string(home(&root).join("stacks/rust/Dockerfile")).unwrap();

    assert!(
        dockerfile.contains("apt-get -qq -y upgrade"),
        "a freshly built image would keep the vulnerable packages its base \
         tag was cut with: {dockerfile}"
    );

    // The order carries as much as the presence: an upgrade run against a
    // stale package list upgrades nothing while looking right, and one run
    // after the install leaves the just-installed packages behind.
    let update = dockerfile
        .find("apt-get -qq update")
        .expect("the image updates its package list");
    let upgrade = dockerfile.find("apt-get -qq -y upgrade").unwrap();
    let install = dockerfile
        .find("apt-get -qq install")
        .expect("the image installs the toolchain");
    assert!(
        update < upgrade && upgrade < install,
        "update, then upgrade, then install — in that order: {dockerfile}"
    );
}

#[test]
fn the_battery_is_executable_or_nothing_can_run_it() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    #[cfg(unix)]
    for script in ["prepush.sh", nunki::gate::SYSTEM_BATTERY] {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(home(&root).join("stacks/rust").join(script))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "{script}: {mode:o}");
    }
}

/// The integrator's gate 6 runs the stack's `system.sh`, and a stack that
/// ships none holds that gate red for a reason no agent is told.
///
/// What it runs matters as much as its presence. A system test needs the
/// services, and neither the coder's battery nor CI has them: the script
/// runs those tests and only those, and the coder's battery never does.
#[test]
fn the_integrators_battery_runs_the_system_tests_and_only_those() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let stack = home(&root).join("stacks/rust");

    let script = std::fs::read_to_string(stack.join(nunki::gate::SYSTEM_BATTERY)).unwrap();
    let line = script
        .lines()
        .find(|l| l.trim_start().starts_with("cargo test"))
        .expect("the system battery calls cargo test");
    assert!(line.contains("-- --ignored"), "{line}");
    assert!(
        line.contains("--tests"),
        "doc-tests stay out: `--ignored` would compile an `ignore` block: {line}"
    );
    // The convention it relies on is written where the integrator reads it.
    assert!(
        script.contains(r#"#[ignore = "system test: needs the services"]"#),
        "{script}"
    );

    let prepush = std::fs::read_to_string(stack.join("prepush.sh")).unwrap();
    assert!(
        !prepush.contains("ignored"),
        "the coder's battery would run tests that need services it cannot reach:\n{prepush}"
    );
}

#[test]
fn running_it_again_changes_nothing() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let before = snapshot(&root);

    let home_before = snapshot(&nunki);

    let second = init(&root, &nunki, &["rust".to_string()]).unwrap();
    assert_eq!(snapshot(&root), before, "the second run rewrote something");
    assert_eq!(
        snapshot(&nunki),
        home_before,
        "the second run rewrote something in the home"
    );
    assert!(
        second.iter().all(|a| !matches!(a, Action::Created(_))),
        "{second:?}"
    );
    assert!(kept(&second, "nunki.yaml").is_some());
}

#[test]
fn a_file_a_human_edits_is_never_overwritten() {
    let (_d, root, nunki) = fresh();
    std::fs::write(root.join("AGENTS.md"), "mine, and better\n").unwrap();
    std::fs::create_dir_all(&nunki).unwrap();
    std::fs::write(nunki.join("nunki.yaml"), "harness: claude-code\n").unwrap();

    init(&root, &nunki, &[]).unwrap();
    assert_eq!(
        std::fs::read_to_string(root.join("AGENTS.md")).unwrap(),
        "mine, and better\n"
    );
    assert_eq!(
        std::fs::read_to_string(nunki.join("nunki.yaml")).unwrap(),
        "harness: claude-code\n"
    );
}

#[test]
fn an_existing_claude_md_is_kept_and_the_missing_import_is_named() {
    let (_d, root, nunki) = fresh();
    std::fs::write(root.join("CLAUDE.md"), "# my own instructions\n").unwrap();
    let actions = init(&root, &nunki, &[]).unwrap();

    assert_eq!(
        std::fs::read_to_string(root.join("CLAUDE.md")).unwrap(),
        "# my own instructions\n",
        "nunki must not rewrite it"
    );
    let why = kept(&actions, "CLAUDE.md").expect("CLAUDE.md should be reported");
    assert!(why.contains("@AGENTS.md"), "{why}");
    // And that nunki's agents never read it: they start outside the tree
    // and read AGENTS.md alone, so what only this file says is lost to them.
    assert!(
        why.contains("nunki's agents never read it"),
        "the human is told no agent reads it: {why}"
    );
    assert!(!why.contains("red"), "check is no longer red for it: {why}");

    // And one that already imports is simply fine.
    std::fs::write(root.join("CLAUDE.md"), "@AGENTS.md\nplus my own\n").unwrap();
    let actions = init(&root, &nunki, &[]).unwrap();
    let why = kept(&actions, "CLAUDE.md").unwrap();
    assert!(why.contains("already imports"), "{why}");
}

#[test]
fn a_gitattributes_that_does_not_pin_lf_gets_a_suggestion_beside_it() {
    let (_d, root, nunki) = fresh();
    std::fs::write(root.join(".gitattributes"), "*.png binary\n").unwrap();
    let actions = init(&root, &nunki, &[]).unwrap();

    assert_eq!(
        std::fs::read_to_string(root.join(".gitattributes")).unwrap(),
        "*.png binary\n",
        "nunki does not decide a project's git configuration"
    );
    let suggestion = root.join(".gitattributes.nunki");
    assert!(suggestion.exists(), "{actions:?}");
    assert!(
        std::fs::read_to_string(&suggestion)
            .unwrap()
            .contains("eol=lf"),
        "the suggestion is the thing it could not write"
    );
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, Action::DepositedBeside { .. })),
        "{actions:?}"
    );
}

#[test]
fn an_unknown_stack_is_refused_rather_than_left_as_an_empty_directory() {
    let (_d, root, nunki) = fresh();
    let err = init(&root, &nunki, &["cobol".to_string()]).unwrap_err();
    assert!(matches!(err, InitError::UnknownStack(..)), "{err}");
    assert!(err.to_string().contains(KNOWN_STACKS[0]), "{err}");
    assert!(
        !nunki.join("stacks").exists(),
        "nothing should have been written"
    );
}

#[test]
fn the_generated_config_is_readable_by_the_reader() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    // What init writes, `Project::open` must accept — otherwise the first
    // verb after `init` fails on the file `init` just produced.
    let project = nunki::project::Project::open_at(root.clone(), nunki.clone()).unwrap();
    assert_eq!(project.config.root, Some(root));
    assert_eq!(project.config.harness, "claude-code");
    assert_eq!(project.config.stacks, vec!["rust".to_string()]);
    assert!(project.config.forge.is_empty(), "the human fills that in");
    assert!(
        project
            .config
            .protected_branches
            .contains(&"main".to_string())
    );
}

fn snapshot(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    fn walk(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, root, out);
            } else {
                out.push((
                    path.strip_prefix(root).unwrap().display().to_string(),
                    std::fs::read_to_string(&path).unwrap_or_default(),
                ));
            }
        }
    }
    walk(root, root, &mut out);
    out.sort();
    out
}

/// The two verbs in the order a human runs them, through the binary: an
/// ordinary repository becomes one `nunki check` passes, once the machine and
/// the repository have what `init` cannot give them — the stack's advisory
/// database, the toolchain the repository pins, and the project's forge token.
#[test]
fn init_then_check_is_green_on_a_repository_that_had_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("demo");
    let home = dir.path().join("home");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .arg(&root)
            .status()
            .unwrap()
            .success()
    );

    let nunki = env!("CARGO_BIN_EXE_nunki");
    let init = std::process::Command::new(nunki)
        .env("HOME", &home)
        .args(["-C"])
        .arg(&root)
        .args(["init", "--stack", "rust"])
        .output()
        .unwrap();
    assert!(
        init.status.success(),
        "{:?}",
        String::from_utf8_lossy(&init.stderr)
    );

    let check = || {
        std::process::Command::new(nunki)
            .env("HOME", &home)
            .args(["-C"])
            .arg(&root)
            .arg("check")
            .output()
            .unwrap()
    };
    // Three things are left, and none is `init`'s to give. The machine's:
    // the stack's advisory database, which no `init` fills (#165). Red, with
    // the stack's command, rather than green until gate 8 finds it missing
    // after a whole run. The repository's: the toolchain it is built with,
    // which nobody chose yet (SPEC 4.2) — red, naming the file to add. And the
    // human's: the project's forge token, a prerequisite of every push (SPEC
    // 4.2, `nunki push`) — red, naming where it goes.
    let first = check();
    let text = String::from_utf8_lossy(&first.stdout);
    assert_eq!(first.status.code(), Some(1), "{text}");
    assert!(text.contains("3 restriction(s) not held"), "{text}");
    assert!(text.contains("RED the project's forge token"), "{text}");
    assert!(
        text.contains("RED the rust advisory database is on this machine"),
        "{text}"
    );
    assert!(text.contains("`cargo deny check advisories`"), "{text}");
    assert!(
        text.contains("RED the rust image follows the versions the repository pins"),
        "{text}"
    );
    assert!(
        text.contains("pin an exact version in one of rust-toolchain.toml"),
        "{text}"
    );

    std::fs::create_dir_all(home.join(".cargo/advisory-db")).unwrap();
    std::fs::write(
        root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.91.0\"\n",
    )
    .unwrap();
    // A made-up token, in the project's home that `init` made. The
    // repository has no remote, so no forge is asked with it.
    let project_home = std::fs::read_dir(home.join(".nunki"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.join(nunki::project::HQ_DIR).is_dir())
        .expect("init made the project's home");
    let token = project_home.join(nunki::forge::TOKEN_FILE);
    std::fs::write(&token, "tok-made-up\n").unwrap();
    // Readable by its owner only: the one mode a token is used with.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let check = check();
    let text = String::from_utf8_lossy(&check.stdout);
    assert_eq!(check.status.code(), Some(0), "{text}");
    assert!(
        text.contains("the rules of the place reach the harness"),
        "{text}"
    );
    // And it still says what it could not establish.
    assert!(text.contains("could not be checked"), "{text}");
}

#[test]
fn a_claude_md_that_is_a_link_to_agents_md_is_recognised() {
    // The other documented shape (SPEC 4.1). Reading through the link would
    // ask whether AGENTS.md mentions its own name, which is not the question
    // — and `init` got this wrong on nunki itself before this test.
    let (_d, root, nunki) = fresh();
    std::fs::write(root.join("AGENTS.md"), "# rules with no self-reference\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("AGENTS.md", root.join("CLAUDE.md")).unwrap();

    let actions = init(&root, &nunki, &[]).unwrap();
    let why = kept(&actions, "CLAUDE.md").expect("CLAUDE.md should be reported");
    assert!(why.contains("link to AGENTS.md"), "{why}");
    assert!(!why.contains("red"), "nothing is wrong here: {why}");
    assert!(root.join("CLAUDE.md").is_symlink(), "the link survived");
}

/// The three things that judge and fence an agent — the battery gate 6
/// replays, the allowlist the firewall is built from, and the image it runs
/// in — live in the project's home, and none of them in the tree the agent
/// writes. Nothing has to be refused for them: they are out of reach.
#[test]
fn a_new_project_keeps_what_gates_and_fences_its_agents_out_of_the_tree() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    init(&repo, &home(&repo), &["rust".to_string()]).unwrap();

    for name in ["prepush.sh", "allow.txt", "Dockerfile"] {
        assert!(
            home(&repo).join("stacks/rust").join(name).is_file(),
            "{name}"
        );
    }
    assert!(
        !repo.join(".nunki").exists(),
        "a fragment landed in the tree"
    );

    let text = std::fs::read_to_string(home(&repo).join("nunki.yaml")).unwrap();
    let config: nunki::project::Config = nunki::yaml::from_str(&text).unwrap();
    assert!(
        config.protected_paths.refuse.is_empty(),
        "nothing of nunki's is left in the tree to refuse: {text}"
    );
}

/// What `nunki init` writes and what `nunki` reads back must agree.
///
/// `permission_mode` ships **uncommented**, unlike `model`: it is the one
/// line in the template whose value every run of a new project depends on
/// from the first minute. A template that said `auto` while the field parsed
/// as something else would be invisible until an agent behaved oddly in a
/// container nobody is watching.
#[test]
fn the_nunki_yaml_it_writes_parses_back_with_the_permission_mode_it_declares() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    init(&repo, &home(&repo), &["rust".to_string()]).unwrap();

    let text = std::fs::read_to_string(home(&repo).join("nunki.yaml")).unwrap();
    let config: nunki::project::Config = nunki::yaml::from_str(&text).unwrap();
    assert_eq!(config.permission_mode, "auto", "{text}");
    // And it names the repository it belongs to.
    assert_eq!(config.root, Some(repo), "{text}");
    // The model ships commented out, so a new project keeps the harness's
    // own default until somebody declares one.
    assert_eq!(config.model, None, "{text}");
}

/// The template names `rigor` and `mutation_threshold`, commented out with
/// the defaults they would have: uncommenting them changes nothing, and
/// leaving them commented reads as the same thing.
#[test]
fn the_nunki_yaml_it_writes_names_the_rigor_and_the_threshold_with_their_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    init(&repo, &home(&repo), &["rust".to_string()]).unwrap();

    let text = std::fs::read_to_string(home(&repo).join("nunki.yaml")).unwrap();
    assert!(text.contains("\n# rigor: critical\n"), "{text}");
    assert!(text.contains("\n# mutation_threshold: 80\n"), "{text}");
    assert!(text.contains("\n# mutation_jobs: 1\n"), "{text}");
    let commented: nunki::project::Config = nunki::yaml::from_str(&text).unwrap();
    let uncommented: nunki::project::Config = nunki::yaml::from_str(
        &text
            .replace("\n# rigor:", "\nrigor:")
            .replace("\n# mutation_threshold:", "\nmutation_threshold:")
            .replace("\n# mutation_jobs:", "\nmutation_jobs:"),
    )
    .unwrap();
    assert_eq!(commented.rigor, None);
    assert_eq!(uncommented.rigor, Some(nunki::mission::Rigor::Critical));
    assert_eq!(commented.mutation_threshold, 80);
    assert_eq!(uncommented.mutation_threshold, 80);
    assert_eq!(commented.mutation_jobs, None);
    assert_eq!(commented.jobs(), 1);
    assert_eq!(uncommented.mutation_jobs, Some(1));
    assert_eq!(uncommented.jobs(), 1);
}

/// The prose `nunki init` deposits must read as prose.
///
/// The cause: `cargo fmt` joins a `\`-continued
/// string literal onto one line and keeps the continuation's indentation as
/// **real spaces**. A template written to read nicely in the source arrives
/// on disk with nine-space indents, and Markdown renders those as a code
/// block. `FOLLOWUP_HQ.md` — the file an agent is told to read first — is
/// exactly the kind of file that would ship that way unnoticed.
///
/// Markdown and YAML only, on purpose: the Dockerfile and the shell scripts
/// indent continuation lines because that is how those languages read, and
/// they are raw strings in the source, which `cargo fmt` does not touch. It
/// is the prose that is at risk, and it is the prose this guards.
#[test]
fn the_prose_init_writes_reads_as_prose() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();

    let mut seen = 0;
    let mut stack: Vec<std::path::PathBuf> = vec![root.clone(), home(&root)];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let prose = path
                .extension()
                .is_some_and(|e| e == "md" || e == "yaml" || e == "yml" || e == "txt");
            if !prose {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            seen += 1;
            for (n, line) in text.lines().enumerate() {
                // A `\` continuation carries the source's own indentation,
                // which in this crate is eight spaces or more.
                assert!(
                    !line.contains("     "),
                    "{}:{}: a run of spaces inside a line — a `\\`-continued \
                     literal joined by cargo fmt?\n{line:?}",
                    path.display(),
                    n + 1
                );
                // And Markdown's own reading of four: a code block, whatever
                // the sentence in it says. Markdown only — YAML nests four
                // spaces deep because that is what YAML is.
                let markdown = path.extension().is_some_and(|e| e == "md");
                assert!(
                    !(markdown && line.starts_with("    ") && !line.trim().is_empty()),
                    "{}:{}: this renders as a code block\n{line:?}",
                    path.display(),
                    n + 1
                );
            }
        }
    }
    assert!(seen >= 4, "only {seen} prose files were read back");
}

/// The stack fragment ships the campaign gate 7 plays, and the image that can
/// run it. `mutation.sh` calls `cargo mutants`, and if nothing installs it
/// every campaign dies on a command that
/// is not there, in a log written by a detached process nobody was reading.
#[test]
fn the_rust_image_carries_what_the_mutation_campaign_calls() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();

    let script = std::fs::read_to_string(home(&root).join("stacks/rust/mutation.sh")).unwrap();
    assert!(script.contains("cargo mutants"), "{script}");
    let dockerfile = std::fs::read_to_string(home(&root).join("stacks/rust/Dockerfile")).unwrap();
    assert!(
        dockerfile.contains("cargo install cargo-mutants"),
        "the campaign calls a command the image does not carry:\n{dockerfile}"
    );
    // As the agent, after `USER agent`: installed as root it would land where
    // the only user that runs it cannot read (SPEC 4.2 bis).
    let user = dockerfile
        .rfind("USER ")
        .expect("the image drops to a user");
    let install = dockerfile
        .find("cargo install cargo-mutants")
        .expect("checked above");
    assert!(user < install, "{dockerfile}");
}

/// Every cargo in a Rust image builds with its debug info kept out of the
/// linked binaries, whether Rust is the project's stack or an add-on to
/// another.
///
/// Measured on a crate of 170,000 lines with 17 test targets: with the debug
/// info inside, concurrent links reached 13.6 GB and the kernel killed them;
/// an incremental `cargo test --no-run` took 51 s against 18 s without, and a
/// mutation campaign pays that per mutant. In the image's environment and not
/// in the repository's `Cargo.toml`, which is the project's.
#[test]
fn a_rust_image_links_without_copying_debug_info_into_every_binary() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(
        &root,
        &dir.path().join("nunki"),
        &["next".to_string(), "rust=backend".to_string()],
    )
    .unwrap();
    let setting = "ENV CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=unpacked";
    for file in ["stacks/rust/Dockerfile", "stacks/rust/Dockerfile.addon"] {
        let text = std::fs::read_to_string(home(&root).join(file)).unwrap();
        assert!(text.contains(setting), "{file} lacks it:\n{text}");
    }
}

/// The campaign does not hand the coder a survivor nobody could answer.
///
/// cargo-mutants replaces a whole function body with `Default::default()`
/// whenever the return type allows it, and `fn main() -> ExitCode` always
/// allows it. No unit test calls `main`, so that mutant cannot be killed by
/// any test the coder is able to write, and gate 7 asks for every survivor to
/// be killed or frozen as a bug. A coder can spend a whole run extracting
/// `main`'s body into a testable function, only for the mutant to reappear
/// on the thin wrapper that is left.
///
/// Measured on a crate with a binary and a library: 19 mutants
/// without the exclusion, 18 with it — it removes `src/main.rs`'s whole body
/// and keeps `src/lib.rs`'s `replace run -> ExitCode`, the same shape in the
/// function `main` delegates to, which a test can and must kill.
/// The image carries what the **battery** calls, not only what the campaign
/// does.
///
/// `prepush.sh` runs `cargo deny check`. An image that does not install
/// `cargo-deny` fails gate 6 with `no such command: deny` — and no agent can
/// repair it, because the image is built from a Dockerfile no agent can
/// reach. A coder that diagnoses the hole correctly on all three attempts,
/// and says each time that it is outside its permission, still gets its
/// mission handed over with every lot built and committed: three runs to be
/// told what the generator could have said once.
#[test]
fn the_rust_image_carries_what_the_battery_calls() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();

    let battery = std::fs::read_to_string(home(&root).join("stacks/rust/prepush.sh")).unwrap();
    assert!(battery.contains("cargo deny check"), "{battery}");
    let dockerfile = std::fs::read_to_string(home(&root).join("stacks/rust/Dockerfile")).unwrap();
    assert!(
        dockerfile.contains("cargo install cargo-deny"),
        "the battery calls a command the image does not carry:\n{dockerfile}"
    );
    // As the agent, after `USER agent`: installed as root it would land where
    // the only user that runs it cannot read (SPEC 4.2 bis).
    let user = dockerfile
        .rfind("USER ")
        .expect("the image drops to a user");
    let install = dockerfile
        .find("cargo install cargo-deny")
        .expect("checked above");
    assert!(user < install, "{dockerfile}");
}

/// nunki's own tools in the Rust image are pinned (SPEC 4.2, "ce que chaque
/// stack lit"): a `cargo install` without `--version` takes whatever
/// crates.io serves on the day of the build, and an image built two weeks
/// apart carries another cargo-deny. Every install in the shipped Dockerfile
/// and its add-on takes a `--version`, from a build argument whose default is
/// an exact version — 27.1.0 and 0.20.2, the ones the images carried.
#[test]
fn every_tool_the_rust_image_installs_takes_an_exact_version() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(
        &root,
        &dir.path().join("nunki"),
        &["next".to_string(), "rust=backend".to_string()],
    )
    .unwrap();
    for file in ["stacks/rust/Dockerfile", "stacks/rust/Dockerfile.addon"] {
        let text = std::fs::read_to_string(home(&root).join(file)).unwrap();
        let mut installed = Vec::new();
        for (at, _) in text.match_indices("cargo install ") {
            // One command: up to the next `&&`, or the end of its line.
            let rest = &text[at..];
            let end = [rest.find("&&"), rest.find(" \\\n"), rest.find('\n')]
                .into_iter()
                .flatten()
                .min()
                .unwrap_or(rest.len());
            let words: Vec<&str> = rest[..end].split_whitespace().collect();
            let tool = words[2];
            let version = words
                .iter()
                .position(|w| *w == "--version")
                .and_then(|i| words.get(i + 1))
                .unwrap_or_else(|| panic!("{file}: {tool} takes no --version: {:?}", words));
            let arg = version
                .trim_matches('"')
                .strip_prefix("${")
                .and_then(|v| v.strip_suffix('}'))
                .unwrap_or_else(|| panic!("{file}: {tool} takes {version}, not an ARG"));
            let default = text
                .lines()
                .find_map(|l| l.trim().strip_prefix(&format!("ARG {arg}=")))
                .unwrap_or_else(|| panic!("{file}: no default for {arg}"));
            installed.push((tool.to_string(), arg.to_string(), default.to_string()));
        }
        assert_eq!(
            installed,
            [
                (
                    "cargo-mutants".into(),
                    "CARGO_MUTANTS".into(),
                    "27.1.0".into()
                ),
                ("cargo-deny".into(), "CARGO_DENY".into(), "0.20.2".into()),
            ],
            "{file}"
        );
    }
}

/// The `osv-scanner` the Python and Next.js images build is pinned (SPEC 4.2,
/// "ce que chaque stack lit"): `go install …@v${OSV_SCANNER}` takes the tag
/// the build argument names, and a default that is not an exact version —
/// `latest`, a bare major, nothing — would build whatever the module proxy
/// serves that day. Every stage that builds it, in each stack's own
/// Dockerfile and in the stages its add-on brings, installs exactly that
/// argument, whose default is 2.7.1: the first tag whose go.mod carries
/// golang.org/x/net v0.62.0, the fix for CVE-2026-78661.
#[test]
fn the_osv_scanner_the_python_and_next_images_build_takes_an_exact_version() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    // Next.js first, Python as an add-on to it, and the other way round, so
    // every file that can carry the stage is written.
    nunki::init::init(
        &root,
        &dir.path().join("nunki"),
        &["next".to_string(), "python=py".to_string()],
    )
    .unwrap();
    let other = dir.path().join("other").join("repo");
    std::fs::create_dir_all(&other).unwrap();
    nunki::init::init(
        &other,
        &other.with_file_name("nunki"),
        &["python".to_string(), "next=web".to_string()],
    )
    .unwrap();
    let module = "github.com/google/osv-scanner/v2/cmd/osv-scanner@";
    let mut read = 0;
    for root in [&root, &other] {
        for stack in ["python", "next"] {
            for file in [
                "Dockerfile",
                nunki::project::ADDON_FILE,
                nunki::project::ADDON_STAGES_FILE,
            ] {
                let path = home(root).join("stacks").join(stack).join(file);
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for (at, _) in text.match_indices(module) {
                    read += 1;
                    let tag = text[at + module.len()..]
                        .split_whitespace()
                        .next()
                        .unwrap_or_default();
                    let arg = tag
                        .strip_prefix("v${")
                        .and_then(|v| v.strip_suffix('}'))
                        .unwrap_or_else(|| panic!("{}: builds {tag}, not an ARG", path.display()));
                    assert_eq!(arg, "OSV_SCANNER", "{}", path.display());
                    // The default the stage itself declares, above the install.
                    let default = text[..at]
                        .lines()
                        .rev()
                        .find_map(|l| l.trim().strip_prefix("ARG OSV_SCANNER"))
                        .unwrap_or_else(|| panic!("{}: no ARG OSV_SCANNER", path.display()));
                    let version = default.strip_prefix('=').unwrap_or_else(|| {
                        panic!("{}: OSV_SCANNER has no default", path.display())
                    });
                    let exact = version.split('.').count() == 3
                        && version
                            .split('.')
                            .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
                    assert!(exact, "{}: OSV_SCANNER={version}", path.display());
                    assert_eq!(version, "2.7.1", "{}", path.display());
                }
            }
        }
    }
    // Python and Next.js each in its own image and in its add-on's stages,
    // in both projects: a reading that finds nothing has proved nothing.
    assert_eq!(read, 8, "osv-scanner builds found");
}

/// The battery asks only for what the coder's container can reach.
///
/// `cargo deny check` runs four stages, and `advisories` fetches its database
/// from github.com. The coder's allowlist names no forge (SPEC 4.1 bis, rule
/// 6), so the bare command fails here.
///
/// Not because the audit is impossible in a container — gate 8 runs it,
/// `--offline`, against the database the host filled and `nunki` mounts
/// (measured). It is a division of labour: the advisories question
/// needs the mounted database, the unfiltered view and the comparison against
/// the base, and gate 8 has all three.
///
/// Measured in the image this generator writes: with `cargo-deny`
/// installed the battery still comes back non-zero on
/// `failed to fetch advisory database … Could not resolve host: github.com`,
/// while `bans licenses sources` alone passes with `bans ok, licenses ok,
/// sources ok`. Asking for the whole thing holds gate 6 red for a reason no
/// agent can repair — the same shape as the missing command it replaced.
#[test]
fn the_battery_asks_only_for_what_the_container_can_reach() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();

    let battery = std::fs::read_to_string(home(&root).join("stacks/rust/prepush.sh")).unwrap();
    assert!(
        battery.contains("cargo deny check bans licenses sources"),
        "{battery}"
    );
    // Never the bare form: it drags the forge-bound stage in. The check is on
    // the line, not the substring — the corrected form contains the bare one.
    assert!(
        !battery.lines().any(|l| l.trim() == "cargo deny check"),
        "the battery asks for a stage the container cannot reach:\n{battery}"
    );

    // And this holds only because the allowlist keeps the forge out: if a
    // forge domain were ever added, both this test and `nunki check` would
    // have something to say.
    let allow = std::fs::read_to_string(home(&root).join("stacks/rust/allow.txt")).unwrap();
    assert!(!allow.contains("github.com"), "{allow}");
}

/// A campaign that could not run reports nothing, rather than the answer of
/// the campaign before it.
///
/// Run, with a stub in place of `cargo`: the script swallows the tool's status
/// with `|| true` — right, because a campaign with survivors exits 2 and that
/// is a result — so what it does with a run that produced no answer at all is
/// the whole question, and reading the source would only prove it says what it
/// says.
///
/// Measured on cargo-mutants 27.1.0. A campaign that reaches the
/// mutants rotates `mutants.out` to `mutants.out.old` and writes a fresh one,
/// so a second campaign that kills everything correctly leaves `missed.txt`
/// empty. A campaign that **cannot run** — a crate that does not parse —
/// fails before creating anything, and `mutants.out` is still the previous
/// campaign's: survivors from a campaign that never happened, on code that has
/// changed. A replay of the same fingerprint reuses the same path, so it is
/// reachable.
#[test]
#[cfg(unix)]
fn a_campaign_that_could_not_run_does_not_report_the_last_ones_survivors() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);

    // A `cargo` that fails the way a crate that does not parse makes it fail:
    // no output directory, no answer, a non-zero status.
    let stubs = root.join("stubs");
    std::fs::create_dir_all(&stubs).unwrap();
    std::fs::write(
        stubs.join("cargo"),
        "#!/bin/sh\necho 'error: expected `!`' >&2\nexit 1\n",
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(stubs.join("cargo"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
    }

    // What the campaign before it left, at the path a replay of the same
    // fingerprint comes back to.
    let tree = root.join("tree");
    let stale = tree.join("target/mutants-abc123/mutants.out");
    std::fs::create_dir_all(&stale).unwrap();
    std::fs::write(
        stale.join("missed.txt"),
        "src/lib.rs:2:7: replace > with >= in keep\n",
    )
    .unwrap();
    std::fs::write(
        stale.join("outcomes.json"),
        r#"{"outcomes":[{"scenario":{"Mutant":{"name":"src/lib.rs:2:7: replace > with >= in keep","file":"src/lib.rs","span":{"start":{"line":2,"column":7},"end":{"line":2,"column":8}}}},"summary":"MissedMutant"}],"total_mutants":1,"missed":1,"caught":0,"timeout":0,"unviable":0}"#,
    )
    .unwrap();

    let path = format!(
        "{}:{}",
        stubs.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .current_dir(&tree)
        .output()
        .expect("sh is on the path");

    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        !said.contains("replace > with >="),
        "it reported a campaign that never ran: {said}"
    );
    assert_ne!(out.status.code(), Some(0), "it passed on nothing: {out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("left no"),
        "nothing said why: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // And it never says it finished, which is the line `nunki` reads: without
    // it a stopped campaign and one that found nothing are the same log, and
    // gate 7 goes green on a measurement nobody made.
    assert!(
        !nunki::mutants::completed(&said),
        "it said it had finished: {said}"
    );
}

/// And a campaign that does reach the end says so, on its last line.
///
/// Run, with a stub `cargo` that leaves the file a real campaign leaves: what
/// matters is that the script's own last act is the line `nunki` requires, and
/// that it comes after the survivors rather than instead of them.
#[test]
#[cfg(unix)]
fn a_campaign_that_reached_the_end_says_so_on_its_last_line() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);

    // `--output DIR` writes into `DIR/mutants.out/`; the script reads
    // `outcomes.json` there. One survivor, so the two lines can be told apart.
    let path = stub_cargo(
        &root,
        "#!/bin/sh
out=\"\"
while [ $# -gt 0 ]; do
  if [ \"$1\" = --output ]; then out=$2; fi
  shift
done
echo 'MissedMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with >= in keep' \\
  | mutants-out \"$out/mutants.out\"
",
    );

    let tree = root.join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .current_dir(&tree)
        .output()
        .expect("sh is on the path");

    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        nunki::mutants::completed(&said),
        "it never said it finished: {said}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(nunki::mutants::parse(&said).len(), 1, "{said}");
    // Last, so that a log truncated anywhere loses it.
    assert!(
        said.trim_end()
            .lines()
            .next_back()
            .unwrap()
            .contains("done"),
        "the line that says it finished is not the last one: {said}"
    );
}

#[test]
fn the_campaign_does_not_mutate_a_binarys_entry_point() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    nunki::init::init(&root, &dir.path().join("nunki"), &["rust".to_string()]).unwrap();

    let script = std::fs::read_to_string(home(&root).join("stacks/rust/mutation.sh")).unwrap();
    let line = script
        .lines()
        .find(|l| l.trim_start().starts_with("cargo mutants"))
        .expect("the campaign calls cargo mutants");
    assert!(
        line.contains(r#"--exclude-re "replace main -> ""#),
        "the campaign it writes still mutates an entry point no test can \
         reach: {line}"
    );

    // On the mutation, and never on the file. A `main.rs` carrying real code
    // — this project's own is 79K — still owes every mutant in it, so an
    // exclusion aimed at the file would buy the gate's silence by dropping
    // coverage that is genuinely the coder's to answer.
    assert!(
        !line.contains("--exclude src/main.rs") && !line.contains("--exclude-glob"),
        "the file is excluded, not the mutation: {line}"
    );
    assert!(
        !script.contains("exclude_globs"),
        "a mutants.toml excluding the file would do the same damage:\n{script}"
    );
}

/// A release that adds a fragment file must reach the projects that already
/// exist. `init` never overwrites, but it does create what is missing — so
/// re-running it is the migration path.
///
/// It was undiscoverable: `--stack` has no default, so a bare `nunki init`
/// skipped the fragment loop entirely and said nothing about it: a project
/// missing a fragment file a release had added got only "kept" lines and no
/// hint that its fragments were never examined. The remedy existed and
/// nobody could guess it.
#[test]
fn a_second_init_tops_up_the_stacks_the_project_already_declares() {
    let (_dir, root, nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();

    // A release adds a file to the fragment: the project is missing it.
    let missing = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::project::CACHES_FILE);
    std::fs::remove_file(&missing).unwrap();

    // Re-run the way a human does, without remembering the stack's name.
    let actions = init(&root, &home, &[]).unwrap();

    assert!(missing.is_file(), "the missing fragment was not put back");
    assert!(
        created(&actions, nunki::project::CACHES_FILE),
        "{actions:?}"
    );
    // And what was there is untouched, as always.
    assert!(kept(&actions, "prepush.sh").is_some(), "{actions:?}");
    let _ = nunki;
}

/// The declared stacks come from the project's own configuration, so a
/// project that declares none still gets none — `init` does not guess a stack
/// for a repository that never named one.
#[test]
fn a_first_init_without_a_stack_writes_no_fragment() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);

    let actions = init(&root, &home, &[]).unwrap();

    assert!(
        !home.join(nunki::project::STACKS_DIR).join("rust").exists(),
        "{actions:?}"
    );
}

/// A configuration may name a stack this release does not carry yet. The
/// declared list is not
/// checked against the known one, because it comes from a file a human wrote
/// rather than from a flag; so a stack with no fragments is skipped, and does
/// not leave an empty folder behind.
#[test]
fn a_declared_stack_nunki_has_no_fragment_for_leaves_nothing_behind() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();

    let config = home.join(nunki::project::CONFIG_FILE);
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, text.replace("- rust", "- rust\n  - solidity")).unwrap();

    let actions = init(&root, &home, &[]).unwrap();

    assert!(
        !home
            .join(nunki::project::STACKS_DIR)
            .join("solidity")
            .exists(),
        "an empty folder was left for a stack with no fragments: {actions:?}"
    );
    // And the stack it does carry is still examined.
    assert!(kept(&actions, "prepush.sh").is_some(), "{actions:?}");
}

/// Gate 8 is a stack's to declare, like the battery and the campaign, and it
/// reaches the container read-only. A script that judges the agent is not the
/// agent's to weaken.
#[test]
fn the_rust_stack_ships_its_mechanical_security() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);

    let actions = init(&root, &home, &["rust".to_string()]).unwrap();

    assert!(created(&actions, nunki::gate::SECURITY), "{actions:?}");
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::gate::SECURITY);
    assert!(script.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&script).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111, "nothing could run it: {mode:o}");
    }

    let body = std::fs::read_to_string(&script).unwrap();
    // The database is a positional argument, never an environment variable:
    // the agent owns its environment inside the container, and a variable
    // would let it point this at an empty directory — no findings, and a
    // green gate.
    assert!(!body.contains("NUNKI_ADVISORIES"), "{body}");
    assert!(
        body.contains(&format!("db=\"${{2:-{}}}\"", nunki::run::ADVISORIES_AT)),
        "the database is not the second argument, at {}:\n{body}",
        nunki::run::ADVISORIES_AT
    );
    // The seven fields of the contract, and no eighth.
    for field in [
        "id",
        "kind",
        "where",
        "via",
        "fix",
        "accepted",
        "was_at_base",
    ] {
        assert!(
            body.contains(&format!("{field}:$")),
            "{field} is not emitted"
        );
    }
    // It carries the two families the battery does not: the dependency audit
    // and the secret scan. Static analysis is `clippy`, at gate 6.
    assert!(body.contains("cargo deny"), "no dependency audit:\n{body}");
    assert!(body.contains("trufflehog git"), "no secret scan:\n{body}");
}

/// A ruling is matched on the whole id, not on a prefix of it.
///
/// Run, with a stub in place of `trufflehog`: what the script does with two
/// rulings whose ids differ only by the line number is the point, and reading
/// the source would only prove the source says what it says.
///
/// The first version was `sed "s|^$1[[:space:]]*||p"`, a prefix match: asked
/// for `…:Postgres:1`, it matched the line for `…:Postgres:10` and returned
/// `0  <that reason>`. A human ruling on one line silenced another.
#[test]
#[cfg(unix)]
fn a_ruling_is_matched_on_the_whole_id_and_not_on_a_prefix_of_it() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::gate::SECURITY);

    let repo = root.join("tree");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=Init Test", "-c", "user.email=init@test"])
            .args(args)
            .output()
            .expect("git is on the path");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["init", "-q"]);
    std::fs::write(repo.join("README.md"), "one\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "the base"]);
    let base = git(&["rev-parse", "HEAD"]);
    std::fs::write(repo.join("README.md"), "two\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "the branch"]);
    let head = git(&["rev-parse", "HEAD"]);

    // One leak, on the branch's commit, at line 1.
    let stubs = root.join("stubs");
    std::fs::create_dir_all(&stubs).unwrap();
    std::fs::write(
        stubs.join("trufflehog"),
        format!(
            "#!/bin/sh\nprintf '%s\\n' '{{\"SourceMetadata\":{{\"Data\":{{\"Git\":\
             {{\"commit\":\"{head}\",\"file\":\"src/leak.rs\",\"line\":1}}}}}},\
             \"DetectorName\":\"Postgres\"}}'\n"
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            stubs.join("trufflehog"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();
    }

    // Two rulings: the one that applies, and one whose id it is a prefix of.
    let secrets = root.join("SECRETS.txt");
    std::fs::write(
        &secrets,
        format!(
            "# a comment, which is not a ruling\n\
             {head}:src/leak.rs:Postgres:10  the wrong line\n\
             {head}:src/leak.rs:Postgres:1  the right line\n"
        ),
    )
    .unwrap();
    let db = root.join("db");
    std::fs::create_dir_all(&db).unwrap();

    let path = format!(
        "{}:{}",
        stubs.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = sh()
        .arg(&script)
        .arg(&base)
        .arg(&db)
        .arg(&root)
        .arg(&secrets)
        .env("PATH", path)
        .current_dir(&repo)
        .output()
        .expect("sh is on the path");

    let said = String::from_utf8_lossy(&out.stdout);
    let line = said
        .lines()
        .find(|l| l.contains("\"kind\":\"secret\""))
        .unwrap_or_else(|| {
            panic!(
                "no secret reported: {said}\n{}",
                String::from_utf8_lossy(&out.stderr)
            )
        });
    assert!(
        line.contains("\"accepted\":\"the right line\""),
        "the wrong ruling applied: {line}"
    );
    // And the id it reports is the one a human would rule on.
    assert!(
        line.contains(&format!("\"id\":\"{head}:src/leak.rs:Postgres:1\"")),
        "{line}"
    );
}

/// A base it cannot read stops it, and does not become an audit against
/// nothing.
///
/// Run, not read: the script is a script, and what it does with a base it
/// cannot resolve is the whole point. It gets a real repository and a base
/// that is not in it, and never reaches `cargo deny`.
///
/// A script that warns and carries on reports every finding as new, and
/// gate 8 goes red on a test credential the base already carries.
#[test]
#[cfg(unix)]
fn a_base_it_cannot_read_stops_the_script_instead_of_counting_everything_as_new() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::gate::SECURITY);

    // A repository with one commit, and a database directory that exists so
    // the script gets past its own 69.
    let repo = root.join("tree");
    std::fs::create_dir_all(&repo).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=Init Test", "-c", "user.email=init@test"])
            .args(args)
            .output()
            .expect("git is on the path");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "-q"]);
    std::fs::write(repo.join("README.md"), "one\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "one"]);
    let db = root.join("db");
    std::fs::create_dir_all(&db).unwrap();

    let out = sh()
        .arg(&script)
        .arg("0000000000000000000000000000000000000000")
        .arg(&db)
        .arg(&root)
        .current_dir(&repo)
        .output()
        .expect("sh is on the path");

    assert_eq!(out.status.code(), Some(70), "{out:?}");
    assert!(
        out.stdout.is_empty(),
        "it reported findings without a base to compare them to: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// A secret has no `fix` and no `via`: it is revoked, not upgraded, and
/// nothing brought it in but the commit that wrote it. That commit is in the
/// fingerprint, which is what tells `was_at_base` exactly.
#[test]
fn the_secret_scan_reads_its_exceptions_and_reports_them() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let body = std::fs::read_to_string(
        home.join(nunki::project::STACKS_DIR)
            .join("rust")
            .join(nunki::gate::SECURITY),
    )
    .unwrap();

    // `--no-ignore-tag` is a rule and not a setting: trufflehog's own
    // exception is a comment **in the source line**, which the agent edits
    // legitimately. Without it, six characters silence a secret.
    //
    // The invocation, not the word: this script explains the flag in a
    // comment just above it, so asserting the word alone watched the flag
    // leave the command line and still called itself green. That trap has
    // caught this file four times now.
    assert!(
        body.contains("--json --no-update --no-ignore-tag"),
        "the agent could silence its own secret:\n{body}"
    );
    // What is accepted is decided outside the container, and reaches the
    // script as an argument at a path `nunki` chooses. The default is the
    // constant, so the two cannot drift apart.
    assert!(
        body.contains(&format!("secrets=\"${{4:-{}}}\"", nunki::secrets::AT)),
        "the secrets file is not the fourth argument, at {}:\n{body}",
        nunki::secrets::AT
    );
    // And not in the mission folder, which goes to `archive/` with the
    // mission: the same secret would stop the next one.
    assert!(
        !body.contains("$mission/SECRETS.txt"),
        "an exception that lives with a mission is lost with it:\n{body}"
    );
    assert!(
        !body.contains("MISSION_DIR"),
        "the mission folder is an argument, not an environment the agent owns:\n{body}"
    );
    // Which commit introduced it, and not merely that it is there.
    assert!(body.contains("merge-base --is-ancestor"), "{body}");
}

/// The tool that finds the secrets is pinned and checked. A binary nobody
/// verifies is a dependency nobody reviewed (SPEC section 7).
#[test]
fn the_secret_scanner_is_pinned_and_its_download_is_checked() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let dockerfile = std::fs::read_to_string(
        home.join(nunki::project::STACKS_DIR)
            .join("rust/Dockerfile"),
    )
    .unwrap();

    // A version, not a moving name: `ARG GITLEAKS=` alone stays true for
    // `latest`, and a first version of this test watched that pass.
    let pinned = dockerfile
        .lines()
        .find_map(|l| l.strip_prefix("ARG TRUFFLEHOG="))
        .expect("the scanner's version is declared");
    assert!(
        pinned
            .split('.')
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())),
        "the scanner is not pinned to a version: {pinned:?}"
    );
    assert!(
        dockerfile.contains("sha256sum -c -"),
        "the download is not checked:\n{dockerfile}"
    );
    // Both architectures nunki targets, or the build says so rather than
    // producing an image with no scanner in it.
    assert!(dockerfile.contains("amd64)"), "{dockerfile}");
    assert!(dockerfile.contains("arm64)"), "{dockerfile}");
    assert!(dockerfile.contains("ships no build for"), "{dockerfile}");
}

/// The image must carry a JSON parser, because the script parses JSON. A
/// fragment that cannot run is a gate that cannot be played.
#[test]
fn the_image_carries_what_the_security_script_needs() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();

    let dockerfile = std::fs::read_to_string(
        home.join(nunki::project::STACKS_DIR)
            .join("rust/Dockerfile"),
    )
    .unwrap();

    assert!(
        dockerfile.contains(" jq "),
        "the image has no JSON parser:\n{dockerfile}"
    );
}

/// A Python project gets every file its gates read, and the two that are
/// executed are executable.
///
/// The list is not decoration: gate 6 runs `prepush.sh`, gate 6 for the
/// integrator runs `system.sh`, gate 7 runs `mutation.sh` and gate 8 runs
/// `security.sh`. A fragment missing one holds that gate red for a reason no
/// agent is told.
#[test]
fn a_python_project_gets_every_file_its_gates_read() {
    let (_d, root, nunki) = fresh();
    let actions = init(&root, &nunki, &["python".to_string()]).unwrap();
    let stack = home(&root).join("stacks/python");

    for name in [
        "allow.txt",
        "prepush.sh",
        "mutation.sh",
        nunki::gate::SECURITY,
        "run.sh",
        nunki::gate::SYSTEM_BATTERY,
        "Dockerfile",
        "writable.txt",
        "advisories.txt",
        "caches.txt",
    ] {
        assert!(created(&actions, name), "{name} missing from {actions:?}");
        assert!(stack.join(name).is_file(), "{name}");
    }

    #[cfg(unix)]
    for script in [
        "prepush.sh",
        "mutation.sh",
        nunki::gate::SECURITY,
        "run.sh",
        nunki::gate::SYSTEM_BATTERY,
    ] {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(stack.join(script))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "{script}: {mode:o}");
    }

    let allow = std::fs::read_to_string(stack.join("allow.txt")).unwrap();
    assert!(allow.contains("pypi.org"), "{allow}");
    assert!(
        !allow.contains("github.com"),
        "a fragment must not carry a forge domain: {allow}"
    );
    // And the interpreter is not fetched from one either: uv downloads a
    // Python of its own unless it is told not to, from a forge rule 6 does
    // not name — a refusal that would read as a flaky network.
    let dockerfile = std::fs::read_to_string(stack.join("Dockerfile")).unwrap();
    assert!(
        dockerfile.contains("UV_PYTHON_DOWNLOADS=never"),
        "{dockerfile}"
    );
}

/// Gate 8's unfiltered view has to be one the project cannot filter.
///
/// Measured on osv-scanner 2.6.0: the tool loads
/// `osv-scanner.toml` **from the scanned tree on its own** — "Loaded filter
/// from: /w/osv-scanner.toml" with no `--config` given at all. The first
/// draft of this fragment relied on that absence, so the run meant to see
/// everything was filtered by the very file whose effect it exists to
/// measure: every acceptance came back empty, and an agent could have
/// silenced any finding by writing that file.
///
/// So every scan whose answer is read as "everything there is" — the branch's
/// and the base's — names a configuration that ignores nothing, and the only
/// scan that reads the project's own is the one measuring what it accepts.
#[test]
fn the_python_audit_asks_for_a_view_the_project_cannot_filter() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let script = std::fs::read_to_string(
        home(&root)
            .join("stacks/python")
            .join(nunki::gate::SECURITY),
    )
    .unwrap();
    // The scans are written across continuations; read them as one line each.
    let joined = script.replace("\\\n", " ");
    let scans: Vec<&str> = joined
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("osv-scanner scan source"))
        .collect();
    assert_eq!(
        scans.len(),
        3,
        "the branch, its base, and what it accepts: {scans:?}"
    );

    let unfiltered: Vec<&&str> = scans
        .iter()
        .filter(|l| !l.contains("--config osv-scanner.toml"))
        .collect();
    assert_eq!(unfiltered.len(), 2, "{scans:?}");
    for scan in unfiltered {
        assert!(
            scan.contains(r#"--config "$work/none.toml""#),
            "this scan would be filtered by the tree's own osv-scanner.toml: {scan}"
        );
    }
    // And that configuration really ignores nothing.
    let none = script
        .lines()
        .find(|l| l.contains(r#"> "$work/none.toml""#))
        .expect("the fragment writes the empty configuration");
    assert!(!none.contains("IgnoredVulns"), "{none}");
}

/// A campaign that could not run must not reach the line that says it
/// finished.
///
/// Measured on mutmut 3.8.0: `mutmut run` exits **0** whether
/// every mutant was killed or some survived, and **1** when it could not run
/// at all. The first draft swallowed that status and guarded on the
/// `mutants/` directory instead — which mutmut creates *before* it generates
/// anything, so a source file it could not parse produced
/// `{"campaign":"done"}` with no survivor. Gate 7 green on nothing, which is
/// the one failure this contract exists to prevent (SPEC 4.4, gate 7).
#[test]
fn the_python_campaign_says_nothing_when_it_could_not_run() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let script = std::fs::read_to_string(home(&root).join("stacks/python/mutation.sh")).unwrap();

    let run = script
        .lines()
        .find(|l| l.contains("mutmut run") && !l.trim_start().starts_with('#'))
        .expect("the campaign runs mutmut");
    assert!(
        !run.contains("|| true"),
        "the status is the only thing that tells a dead campaign from a green one: {run}"
    );
    assert!(run.trim_start().starts_with("if !"), "{run}");

    // The terminal line comes last, and after the guard that leaves without
    // it: `nunki` reads no other line as the campaign having measured
    // anything.
    // Two terminal lines, and the order between them is the invariant: one
    // for a branch with nothing mutable in it, which is a measurement, and
    // one for a campaign that ran — with the guard for a campaign that could not run between
    // them, so a dead campaign reaches neither.
    assert_eq!(
        script.matches(r#"printf '{"campaign":"done""#).count(),
        2,
        "{script}"
    );
    let nothing = script
        .find(r#"printf '{"campaign":"done","tried":0,"found":0,"by_file":true}\n'"#)
        .expect("a branch with nothing to mutate says so");
    let guard = script
        .find("the campaign could not run")
        .expect("the guard says why it stopped");
    let done = script
        .rfind(r#"printf '{"campaign":"done","tried":%s,"found":%s,"by_file":true}\n'"#)
        .expect("the campaign says when it got to the end");
    assert!(nothing < guard, "{script}");
    assert!(
        guard < done,
        "the terminal line is printed before the guard"
    );
}

/// The integrator's gate 6 runs the system tests, and the coder's battery
/// never does: they need the mission's services, which only the system
/// profile has.
#[test]
fn the_python_integrators_battery_runs_the_system_tests_and_only_those() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let stack = home(&root).join("stacks/python");

    let script = std::fs::read_to_string(stack.join(nunki::gate::SYSTEM_BATTERY)).unwrap();
    let line = script
        .lines()
        .find(|l| l.contains("uv run") && l.contains("pytest"))
        .expect("the system battery calls pytest");
    assert!(line.contains("-m system"), "{line}");
    assert!(script.contains("@pytest.mark.system"), "{script}");
    // A battery that ran nothing proved nothing: pytest answers 5 when it
    // collected none, and 0 when it collected them and skipped them all.
    assert!(script.contains(r#""$status" -eq 5"#), "{script}");
    assert!(script.contains(r#""$ran" -eq 0"#), "{script}");

    let prepush = std::fs::read_to_string(stack.join("prepush.sh")).unwrap();
    let coder = prepush
        .lines()
        .find(|l| l.contains("uv run") && l.contains("pytest"))
        .expect("the coder's battery calls pytest");
    assert!(
        coder.contains(r#"-m "not system""#),
        "the coder's battery would run tests that need services it cannot reach: {coder}"
    );
}

/// The battery does not read what the campaign leaves behind.
///
/// On a Python stack, gate 7's
/// campaign runs `mutmut`, which copies the whole tree into `mutants/` before
/// it generates anything. Git ignores that directory, so the `git clean -fd`
/// `nunki exec` performs leaves it where it is, and the next battery
/// type-checks two copies of every module — `Duplicate module named
/// "pygrep"`, exit 2.
///
/// Gate 6 is then green before the campaign and red after it, on a tree the
/// coder has not touched, and `nunki` opens a volet sending the agent to
/// repair code that was never broken. The first campaign of a project would
/// poison every battery after it.
#[test]
fn the_python_battery_does_not_read_what_the_campaign_leaves() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let stack = home(&root).join("stacks/python");

    // The directory really is the campaign's: the stack declares it writable
    // because `mutmut` writes there, which is what makes it the battery's
    // problem rather than a stray folder nobody put there.
    let writable = std::fs::read_to_string(stack.join(nunki::project::WRITABLE_FILE)).unwrap();
    assert!(
        writable.lines().any(|l| l.trim() == "mutants"),
        "the stack does not declare the campaign's directory: {writable}"
    );

    // **Every** tool the two batteries run, and not a list written by hand.
    // The first fix named ruff and mypy, left pytest out, and the battery
    // was red again one command further down — a second reason wearing the
    // same exit status. A test that enumerates what was fixed proves only
    // that it was fixed; this one asks the property of whatever is there.
    for script in ["prepush.sh", nunki::gate::SYSTEM_BATTERY] {
        let text = std::fs::read_to_string(stack.join(script)).unwrap();
        let walkers: Vec<&str> = text
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .filter(|l| l.contains("uv run"))
            // `uv sync` and `--version` probes read no tree.
            .filter(|l| l.contains("ruff") || l.contains("mypy") || l.contains("pytest"))
            .filter(|l| !l.contains("--version"))
            .collect();
        assert!(!walkers.is_empty(), "{script} runs nothing");
        for tool in walkers {
            assert!(
                tool.contains("mutants"),
                "{script}: this walks the copy the campaign left in `mutants/`: {tool}"
            );
        }
    }

    // And the campaign clears the copy itself, three times over, because the
    // three cover different failures:
    //
    // - a `trap`, set before anything can create it, for every ordinary exit
    //   — including the early ones `set -eu` leaves through, which is what a
    //   failed campaign takes;
    // - before the run, which is what clears the copy a *killed* campaign
    //   left, since no trap runs for one of those;
    // - at the end, once the survivors have been read out of it.
    //
    // The exclusion asserted above is still the guard rather than these: it
    // is the only one that does not depend on this script having run at all.
    let campaign = std::fs::read_to_string(stack.join("mutation.sh")).unwrap();
    assert!(
        campaign.contains("trap 'rm -rf mutants' EXIT"),
        "a campaign that exits early must not leave `mutants/` for gate 1 to \
         read as the agent's uncommitted change: {campaign}"
    );
    assert_eq!(
        campaign.matches("rm -rf mutants").count(),
        3,
        "the trap, before the run, and after it: {campaign}"
    );
}

/// A Next.js project gets every file its gates read, and the five that are
/// executed are executable.
#[test]
fn a_next_project_gets_every_file_its_gates_read() {
    let (_d, root, nunki) = fresh();
    let actions = init(&root, &nunki, &["next".to_string()]).unwrap();
    let stack = home(&root).join("stacks/next");

    for name in [
        "allow.txt",
        "prepush.sh",
        "mutation.sh",
        nunki::gate::SECURITY,
        "run.sh",
        nunki::gate::SYSTEM_BATTERY,
        "Dockerfile",
        "writable.txt",
        "advisories.txt",
        "caches.txt",
    ] {
        assert!(created(&actions, name), "{name} missing from {actions:?}");
        assert!(stack.join(name).is_file(), "{name}");
    }

    #[cfg(unix)]
    for script in [
        "prepush.sh",
        "mutation.sh",
        nunki::gate::SECURITY,
        "run.sh",
        nunki::gate::SYSTEM_BATTERY,
    ] {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(stack.join(script))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111, "{script}: {mode:o}");
    }

    let allow = std::fs::read_to_string(stack.join("allow.txt")).unwrap();
    assert!(allow.contains("registry.npmjs.org"), "{allow}");
    assert!(
        !allow.contains("github.com"),
        "a fragment must not carry a forge domain: {allow}"
    );
    // Playwright's CDN is on no allowlist and must not be: the browsers come
    // with the image, so a run can never fetch one.
    assert!(!allow.contains("playwright"), "{allow}");
    let dockerfile = std::fs::read_to_string(stack.join("Dockerfile")).unwrap();
    assert!(
        dockerfile.contains("PLAYWRIGHT_BROWSERS_PATH"),
        "{dockerfile}"
    );
    // Next.js phones home to a domain rule 6 does not name, and the refusal
    // would read as a flaky network rather than as the rule it is.
    assert!(
        dockerfile.contains("NEXT_TELEMETRY_DISABLED=1"),
        "{dockerfile}"
    );
    // Stryker spawns `ps` to find its children, and a slim image has none.
    assert!(dockerfile.contains("procps"), "{dockerfile}");
}

/// The Next.js campaign reads its report, and of its exit status trusts only
/// a failure: it says nothing when there is no report to read, and nothing
/// when Stryker did not exit 0.
///
/// Measured on Stryker 9.6.1: the status is **0** with survivors,
/// 0 when `--mutate` names a file that is not there, and 0 on a source that
/// does not parse. A campaign that trusted a 0 would call a run that never
/// happened a run with no survivor — gate 7 green on nothing. A status
/// other than 0 is a campaign that did not complete (final HQ review).
#[test]
fn the_next_campaign_trusts_its_report_and_only_a_failing_status() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["next".to_string()]).unwrap();
    let script = std::fs::read_to_string(home(&root).join("stacks/next/mutation.sh")).unwrap();

    let run = script
        .lines()
        .find(|l| l.contains("stryker run") && !l.trim_start().starts_with('#'))
        .expect("the campaign runs stryker");
    // The sandbox goes even when the run fails, so a killed campaign leaves
    // no copy of the project beside the tree.
    assert!(run.contains("--cleanTempDir always"), "{run}");
    // Nothing on the command line overrides the project's own configuration:
    // its test runner is the one Stryker runs.
    assert!(!run.contains("--testRunner"), "{run}");
    // And the touched files are a flag, which is what the Python stack could
    // not do — one flag, since Stryker keeps only the last it is given
    // (`the_next_campaign_mutates_every_touched_source_and_only_it`).
    assert!(run.contains(r#"--mutate "$mutate""#), "{run}");
    // A project's incremental mode reuses nothing: the file is one no run
    // wrote (`the_next_campaign_keeps_strykers_incremental_file_outside_the_tree`).
    assert!(run.contains(r#"--incrementalFile "$scratch/"#), "{run}");

    // Two terminal lines, and the order between them is the invariant: one
    // for a branch with nothing mutable in it, which is a measurement, and
    // one for a campaign that ran — with the guard for a campaign that left no report between
    // them, so a dead campaign reaches neither.
    assert_eq!(
        script.matches(r#"printf '{"campaign":"done""#).count(),
        2,
        "{script}"
    );
    let nothing = script
        .find(r#"printf '{"campaign":"done","tried":0,"found":0,"by_file":true}\n'"#)
        .expect("a branch with nothing to mutate says so");
    let guard = script
        .find("left no report at")
        .expect("the guard says why it stopped");
    let done = script
        .find(r#"printf '{"campaign":"done","tried":%s,"found":%s,"by_file":true}\n'"#)
        .expect("the campaign says when it got to the end");
    // A Stryker that did not exit 0 is stopped before the report is read.
    let status = script
        .find("stryker exited $status")
        .expect("a failing status stops the campaign");
    assert!(nothing < status && status < guard, "{script}");
    assert!(
        guard < done,
        "the terminal line is printed before the guard"
    );

    // The id is built rather than taken: Stryker numbers its mutants per file
    // and the numbers move between runs, so a coder answering "#7" would name
    // something else next time. The replacement is in it because one span
    // carries several mutants — `ConditionalExpression` to `true` and to
    // `false` replace the very same code — and the span whole because that
    // is what `--mutate` runs again
    // (`a_next_campaign_runs_a_named_mutant_by_its_span_and_reports_it_alone`).
    assert!(
        script.contains("[file, span, mutant.mutatorName, was].join(\":\")"),
        "{script}"
    );
    assert!(
        script.contains("`${start.line}:${start.column}-${end.line}:${end.column}`"),
        "{script}"
    );
    // Everything Stryker does not call detected or invalid owes an answer,
    // `NoCoverage` and `Pending` included.
    for status in [
        "Killed",
        "Timeout",
        "CompileError",
        "RuntimeError",
        "Ignored",
    ] {
        assert!(
            script.contains(status),
            "{status} missing from the answered set"
        );
    }
}

/// The Next.js audit reads both range shapes, and asks for a view the project
/// cannot filter.
///
/// npm advisories publish their fixed versions as
/// `SEMVER` ranges where PyPI uses `ECOSYSTEM`. A reader that looked only at
/// the second reported **every** npm finding as having no fix — `qs 6.15.1`
/// came back empty when 6.16.0 fixes it. An empty `fix` is not cosmetic: it
/// tells a human nothing can be done, and it is what stops `nunki` calling an
/// accepted finding an exception a fix has overtaken (SPEC 4.4).
#[test]
fn the_next_audit_reads_the_ranges_npm_publishes() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["next".to_string()]).unwrap();
    let script =
        std::fs::read_to_string(home(&root).join("stacks/next").join(nunki::gate::SECURITY))
            .unwrap();

    assert!(
        script.contains(r#"span.type !== "SEMVER" && span.type !== "ECOSYSTEM""#),
        "{script}"
    );

    // And the same unfiltered view the Python stack had to be taught: every
    // scan whose answer is read as "everything there is" names a
    // configuration that ignores nothing.
    let joined = script.replace("\\\n", " ");
    let scans: Vec<&str> = joined
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("osv-scanner scan source"))
        .collect();
    assert_eq!(scans.len(), 3, "{scans:?}");
    for scan in scans
        .iter()
        .filter(|l| !l.contains("--config osv-scanner.toml"))
    {
        assert!(
            scan.contains(r#"--config "$work/none.toml""#),
            "this scan would be filtered by the tree's own osv-scanner.toml: {scan}"
        );
    }
}

/// No tool in either Next.js battery walks the copy the campaign leaves, and
/// the one that cannot be told to skip is named rather than hidden.
#[test]
fn the_next_batteries_do_not_read_what_the_campaign_leaves() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["next".to_string()]).unwrap();
    let stack = home(&root).join("stacks/next");

    let writable = std::fs::read_to_string(stack.join(nunki::project::WRITABLE_FILE)).unwrap();
    for name in ["reports", ".stryker-tmp"] {
        assert!(
            writable.lines().any(|l| l.trim() == name),
            "the stack does not declare {name}: {writable}"
        );
    }

    let prepush = std::fs::read_to_string(stack.join("prepush.sh")).unwrap();
    let walkers: Vec<&str> = prepush
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter(|l| l.contains("pnpm exec"))
        .filter(|l| l.contains("eslint") || l.contains("vitest"))
        .filter(|l| !l.contains("--version"))
        .collect();
    assert_eq!(walkers.len(), 2, "eslint and vitest: {walkers:?}");
    for tool in walkers {
        assert!(
            tool.contains("reports") && tool.contains(".stryker-tmp"),
            "this walks what the campaign leaves: {tool}"
        );
    }
    // Prettier takes no such flag — measured, it answers "Ignored unknown
    // option" — and tsc is driven by the project's tsconfig. Both are said in
    // the script rather than quietly skipped.
    assert!(
        prepush.contains("Prettier takes no `--ignore-pattern`"),
        "{prepush}"
    );
    assert!(prepush.contains("`tsc` is the exception"), "{prepush}");
}

/// Every stack `nunki init` knows has its image scanned.
///
/// A stack ships a Dockerfile, and an image nobody scans is the hole that
/// workflow exists to close. A new stack is easy to forget in that list,
/// which is why it is checked against `KNOWN_STACKS` rather than read by eye.
#[test]
fn the_image_scan_covers_every_stack_that_ships_one() {
    let workflow = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/images.yml"),
    )
    .expect("the images workflow is in the repository");
    let matrix = workflow
        .lines()
        .find(|l| l.trim_start().starts_with("stack: ["))
        .expect("the scan runs over a matrix of stacks");
    for stack in KNOWN_STACKS {
        assert!(
            matrix.contains(stack),
            "{stack} ships an image the scan never builds: {matrix}"
        );
    }
}

/// A campaign with nothing to mutate says it finished, in every stack.
///
/// `nunki` reads a campaign that stops without its terminal line as one that
/// was killed: nothing is written, and gate 7 asks for another
/// (`mutants::Progress::Lost`). A branch that touched only tests, or only
/// documentation, has nothing mutable in it — and the three scripts left
/// without a word, so that branch would have been asked for a campaign for
/// ever.
///
/// Having nothing to mutate **is** a measurement: no mutants, therefore no
/// survivors, and gate 7 is satisfied. The scripts are run here rather than
/// read, because that early path exits before it needs any toolchain.
#[cfg(unix)]
#[test]
fn a_campaign_with_nothing_to_mutate_says_it_finished() {
    for stack in KNOWN_STACKS {
        let (_d, root, nunki) = fresh();
        init(&root, &nunki, &[stack.to_string()]).unwrap();
        let script = home(&root).join("stacks").join(stack).join("mutation.sh");

        // A path no stack mutates: the branch changed its README and nothing
        // else.
        let out = sh()
            .arg(&script)
            .arg("abc1234")
            .arg("README.md")
            .current_dir(root.parent().unwrap())
            .output()
            .expect("sh runs the campaign");

        assert!(
            out.status.success(),
            "{stack}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            nunki::mutants::completed(&said),
            "{stack}: a campaign that stops without this line is read as one that was \
             killed, and gate 7 would ask again for ever — it said:\n{said}"
        );
        // Nothing was mutable, so nothing was tried, and it says so with a
        // number: a `standard` gate 7 passes a campaign that tried nothing.
        assert_eq!(nunki::mutants::tried(&said), Some(0), "{stack}: {said}");
        // And nothing it could be mistaken for a survivor.
        assert_eq!(
            said.lines().filter(|l| l.contains("\"file\"")).count(),
            0,
            "{stack}: {said}"
        );
    }
}

/// The campaign leaves the system tests alone, the way the battery beside it
/// does.
///
/// `prepush.sh` deselects them with `-m "not system"` because they reach
/// services and the coder's profile carries none. The campaign runs in that
/// same profile and runs the **whole** suite in its copy, so it has to
/// deselect them too — and it drives pytest itself, so it cannot be told on a
/// command line: measured on mutmut 3.8.0, `mutmut run` accepts
/// `--max-children` and nothing else.
///
/// On a project whose system tests open a database, the campaign dies in
/// collection on the driver's connection error, `nunki` reads that as a
/// campaign that could not run, and the mission stops at gate 7 with nothing
/// pointing at the cause.
///
/// The script is **run**, not read, with `uv` replaced by a stub that records
/// the environment it was called in. Asserting that the file contains the
/// line would pass just as well if the line were unreachable, which is the
/// shape of test this repository has been caught writing before.
#[cfg(unix)]
#[test]
fn the_campaign_deselects_the_system_tests() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let script = home(&root)
        .join("stacks")
        .join("python")
        .join("mutation.sh");

    // A `uv` that writes down how it was called, and answers every probe the
    // script makes so it reaches the campaign.
    let bin = root.parent().unwrap().join("stub-bin");
    std::fs::create_dir_all(&bin).unwrap();
    let seen = root.parent().unwrap().join("pytest-addopts.txt");
    std::fs::write(
        bin.join("uv"),
        format!(
            "#!/bin/sh\nenv >> {}\necho '---' >> {}\nexit 0\n",
            seen.display(),
            seen.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(
        bin.join("uv"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = sh()
        .arg(&script)
        .arg("abc1234")
        .arg("src/pkg/thing.py")
        .current_dir(root.parent().unwrap())
        .env("PATH", path)
        .output()
        .expect("sh runs the campaign");

    let recorded = std::fs::read_to_string(&seen).unwrap_or_default();
    let calls: Vec<&str> = recorded
        .split("---")
        .filter(|c| !c.trim().is_empty())
        .collect();
    assert!(
        !calls.is_empty(),
        "the campaign never reached its toolchain, so this proves nothing: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    for (n, call) in calls.iter().enumerate() {
        let addopts = call
            .lines()
            .find_map(|l| l.strip_prefix("PYTEST_ADDOPTS="))
            .unwrap_or("<unset>");
        assert!(
            addopts.contains("not system"),
            "call {n} would run pytest without deselecting the system tests, \
             which reach services no campaign has — PYTEST_ADDOPTS was {addopts:?}"
        );
    }
}

/// A branch that touched only its own tests has nothing to mutate either, and
/// that is not the same statement as the one above: `README.md` is not a
/// source file in any language, while a test **is**, and a campaign that takes
/// it for one asks its tool a question the tool cannot answer.
///
/// On a branch that touches only files under `tests/` and no source at all,
/// mutmut mutates what `source_paths` names rather than what it is handed,
/// finds nothing, and says `Stopping early, because we could not find any
/// test case for any mutant` with a non-zero status. `nunki` reads that as a
/// campaign that could not run, gate 7 keeps asking, and the mission stops.
///
/// One stack is named and not run, deliberately. Rust hands the file to
/// `cargo mutants --file`, which answers this correctly on its own: measured
/// on cargo-mutants 27.1.0, a selection naming only
/// `tests/it.rs` exits 0, warns `No mutants found under the active filters`
/// and writes an empty `missed.txt`, which the fragment already reads as no
/// survivors. Running it here would need a crate and a toolchain to prove
/// something the tool already guarantees. A stack added later has to answer
/// A campaign that fails leaves nothing behind, because gate 1 reads what it
/// leaves as the agent's own uncommitted change.
///
/// `mutants/` is a copy of the tree. It is untracked, it is gitignored
/// nowhere, and `.gitignore` is outside a mission's perimeter — so a
/// directory the agent never created, and cannot ignore, fails its clean-tree
/// gate: a campaign that dies during mutmut's baseline collection makes the
/// next gate run come back "the tree holds 1 uncommitted change(s): ?? mutants/".
///
/// Clearing `mutants/` at the script's end is not enough. The end is the one place
/// a failing campaign never reaches, which is why this is a trap.
#[test]
fn a_campaign_that_fails_leaves_no_copy_of_the_tree_behind() {
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let script = home(&root)
        .join("stacks")
        .join("python")
        .join("mutation.sh");

    // A `uv` that makes the directory the real one would, then fails the way
    // a campaign fails: non-zero, after writing nothing the script can read.
    let bin = root.parent().unwrap().join("stub-bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(
        bin.join("uv"),
        "#!/bin/sh\nmkdir -p mutants\necho copied > mutants/whatever.py\nexit 1\n",
    )
    .unwrap();
    std::fs::set_permissions(
        bin.join("uv"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();

    let cwd = root.parent().unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = sh()
        .arg(&script)
        .arg("abc1234")
        .arg("src/pkg/thing.py")
        .current_dir(cwd)
        .env("PATH", path)
        .output()
        .expect("sh runs the campaign");

    assert!(
        !out.status.success(),
        "this test is about a campaign that fails; it did not"
    );
    assert!(
        !cwd.join("mutants").exists(),
        "the campaign failed and left mutants/ behind, which gate 1 reads as \
         the agent's uncommitted change: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// this question rather than inherit an answer — hence the `panic!`.
#[cfg(unix)]
#[test]
fn a_campaign_whose_branch_touched_only_tests_says_it_finished() {
    for stack in KNOWN_STACKS {
        // What a test file of this stack's language looks like, or why this
        // stack is not asked here.
        let touched: &[&str] = match stack {
            "python" => &[
                "tests/test_search.py",
                "src/pkg/thing_test.py",
                "conftest.py",
            ],
            "next" => &["src/lib/search.test.ts", "e2e/smoke.spec.ts"],
            "rust" => continue,
            other => panic!(
                "{other} is a stack this test has never been told about: say what one of \
                 its test files is called, or why its tool already refuses to mutate one"
            ),
        };

        let (_d, root, nunki) = fresh();
        init(&root, &nunki, &[stack.to_string()]).unwrap();
        let script = home(&root).join("stacks").join(stack).join("mutation.sh");
        // The files are there, as in a clean copy of HEAD: a script that
        // drops a file it cannot find must not be what keeps them out.
        let cwd = root.parent().unwrap();
        for path in touched {
            let file = cwd.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "\n").unwrap();
        }

        // A full campaign, and a partial one as a chain hands it: a base,
        // a budget, a pace and the chain's fraction — which these stacks
        // do not sample by, and which must not change the answer.
        let base = "0".repeat(40);
        let partial = [
            (nunki::mutants::BASE_ENV, base.as_str()),
            (nunki::mutants::BUDGET_ENV, "2700"),
            (nunki::mutants::PACE_ENV, "20"),
            (nunki::mutants::SAMPLE_ENV, "3"),
        ];
        for env in [&[][..], &partial[..]] {
            let mut command = sh();
            command.arg(&script).arg("abc1234");
            for path in touched {
                command.arg(path);
            }
            let out = command
                .envs(env.iter().copied())
                .current_dir(cwd)
                .output()
                .expect("sh runs the campaign");

            assert!(
                out.status.success(),
                "{stack} {env:?}: a campaign told about tests alone must not reach its tool — \
                 it said:\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let said = String::from_utf8_lossy(&out.stdout);
            assert!(
                nunki::mutants::completed(&said),
                "{stack} {env:?}: a branch that touched only tests left gate 7 asking for \
                 ever — it said:\n{said}"
            );
            // Nothing was mutable, so nothing was tried, and it says so with
            // a number: a `standard` gate 7 passes a campaign that tried
            // nothing.
            assert_eq!(nunki::mutants::tried(&said), Some(0), "{stack}: {said}");
            assert_eq!(nunki::mutants::unmeasured(&said), None, "{stack}: {said}");
            assert_eq!(
                said.lines().filter(|l| l.contains("\"file\"")).count(),
                0,
                "{stack}: {said}"
            );
        }
    }
}

/// Every argument a fragment's `versions.txt` reads must be one its Dockerfile
/// declares: an undeclared build argument is dropped by the engine with a
/// warning nobody reads, and the image keeps its default (SPEC 4.2).
#[test]
fn every_version_a_fragment_reads_is_an_argument_its_image_declares() {
    for stack in KNOWN_STACKS {
        let (_d, root, nunki) = fresh();
        init(&root, &nunki, &[stack.to_string()]).unwrap();
        let fragment = home(&root).join("stacks").join(stack);
        let file = fragment.join(nunki::versions::FILE);
        let sources = nunki::versions::parse(&std::fs::read_to_string(&file).unwrap(), &file)
            .unwrap_or_else(|e| panic!("{stack}: {e}"));
        assert!(
            !sources.sources.is_empty(),
            "{stack} reads no version at all"
        );
        let dockerfile = std::fs::read_to_string(fragment.join("Dockerfile")).unwrap();
        assert_eq!(
            nunki::versions::undeclared(&sources.sources, &dockerfile),
            Vec::<String>::new(),
            "{stack}"
        );
    }
}

/// What each fragment reads out of a repository that pins everything, the
/// way that ecosystem writes it. A key misspelt in a fragment would leave the
/// image on its default without a word.
#[test]
fn each_fragment_reads_the_versions_its_ecosystem_pins() {
    // A stack, the files its repository holds, and what should be read.
    type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a [(&'a str, &'a str)]);
    let cases: [Case; 4] = [
        (
            "rust",
            &[(
                "rust-toolchain.toml",
                "[toolchain]\nchannel = \"1.98.0\"\nprofile = \"minimal\"\n\
                 components = [\"rustfmt\", \"clippy\"]\ntargets = [\"wasm32-unknown-unknown\"]\n",
            )],
            &[
                ("RUST_VERSION", "1.98.0"),
                ("RUST_COMPONENTS", "rustfmt,clippy"),
                ("RUST_TARGETS", "wasm32-unknown-unknown"),
            ],
        ),
        (
            "python",
            &[(".python-version", "3.13\n")],
            &[("PYTHON", "3.13")],
        ),
        (
            "next",
            &[
                (".nvmrc", "v24.1.0\n"),
                (
                    "package.json",
                    r#"{"engines": {"node": ">=20"}, "packageManager": "pnpm@11.15.0+sha512.0f",
                        "devDependencies": {"@playwright/test": "^1.51.1"}}"#,
                ),
                // The range in `package.json` is not the version; the lockfile
                // holds what was resolved, and the image's browsers must be
                // exactly those.
                (
                    "pnpm-lock.yaml",
                    "lockfileVersion: '9.0'\nimporters:\n  .:\n    devDependencies:\n\
                     \x20     '@playwright/test':\n        specifier: ^1.51.1\n\
                     \x20       version: 1.61.1\npackages:\n\
                     \x20 '@playwright/test@1.61.1':\n    resolution: {}\n",
                ),
            ],
            &[
                ("NODE", "24.1.0"),
                ("PNPM", "11.15.0"),
                ("PLAYWRIGHT", "1.61.1"),
            ],
        ),
        // npm's lockfile says the same thing another way.
        (
            "next",
            &[(
                "package-lock.json",
                r#"{"packages": {"node_modules/@playwright/test": {"version": "1.60.0"}}}"#,
            )],
            &[("PLAYWRIGHT", "1.60.0")],
        ),
    ];
    for (stack, files, want) in cases {
        let (_d, root, nunki) = fresh();
        init(&root, &nunki, &[stack.to_string()]).unwrap();
        for (name, body) in files {
            std::fs::write(root.join(name), body).unwrap();
        }
        let file = home(&root)
            .join("stacks")
            .join(stack)
            .join(nunki::versions::FILE);
        let sources =
            nunki::versions::parse(&std::fs::read_to_string(&file).unwrap(), &file).unwrap();
        let got = nunki::versions::pinned(&nunki::versions::resolve(&root, &root, &sources));
        let want: std::collections::BTreeMap<String, String> = want
            .iter()
            .map(|(a, v)| (a.to_string(), v.to_string()))
            .collect();
        assert_eq!(got, want, "{stack}");
    }
}

/// A tree with a base commit and one branch commit on top, and the fork
/// point, for the campaign's diff.
#[cfg(unix)]
fn forked_tree(root: &std::path::Path) -> (std::path::PathBuf, String) {
    let tree = root.join("tree");
    std::fs::create_dir_all(tree.join("src")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["init", "-q", "-b", "dev"]);
    std::fs::write(
        tree.join("src/lib.rs"),
        "pub fn keep(a: i32) -> bool { a > 2 }\n\npub fn other(a: i32) -> i32 { a + 1 }\n",
    )
    .unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    std::fs::write(
        tree.join("src/lib.rs"),
        "pub fn keep(a: i32) -> bool { a > 2 }\n\npub fn other(a: i32) -> i32 { a + 2 }\n",
    )
    .unwrap();
    git(&["commit", "-q", "-am", "L1"]);
    (tree, base)
}

/// A `cargo` stub on the path, and the `PATH` that puts it first.
#[cfg(unix)]
fn stub_cargo(root: &std::path::Path, body: &str) -> String {
    stubs(&root.join("stubs"), &[("cargo", body)])
}

/// The campaign answers for the lines the branch changed, not for every line
/// of the files it touched (SPEC 4.4).
///
/// Run, with a real `git` and a stub `cargo` that records what it was asked:
/// given the fork point, the script hands cargo-mutants the diff since it
/// (`--in-diff`), and no longer the whole files (`--file`). Measured on
/// cargo-mutants 27.1.0 against a real crate: a comment-only diff yields no
/// mutant, and a changed body yields only that function's.
#[test]
#[cfg(unix)]
fn the_campaign_mutates_what_the_branch_changed_and_not_whole_files() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, base) = forked_tree(&root);
    let asked = root.join("asked.txt");
    let path = stub_cargo(
        &root,
        &format!(
            "#!/bin/sh
echo \"$@\" > {asked}
out=\"\"
while [ $# -gt 0 ]; do
  case \"$1\" in
    --output) out=$2 ;;
    --in-diff) cat \"$2\" >> {asked} ;;
  esac
  shift
done
echo 'MissedMutant|src/lib.rs|3|3|src/lib.rs:3:33: replace + with - in other' \\
  | mutants-out \"$out/mutants.out\"
exit 2
",
            asked = asked.display()
        ),
    );

    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&tree)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        nunki::mutants::completed(&said),
        "{said}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(nunki::mutants::parse(&said).len(), 1, "{said}");

    let asked = std::fs::read_to_string(&asked).unwrap();
    let args = asked.lines().next().unwrap();
    assert!(
        args.contains("--in-diff"),
        "not restricted to the diff: {args}"
    );
    assert!(!args.contains("--file"), "still whole files: {args}");
    // The diff it was handed is the branch's own change, from the fork point.
    assert!(
        asked.contains("+pub fn other(a: i32) -> i32 { a + 2 }"),
        "{asked}"
    );
    assert!(
        asked.contains("-pub fn other(a: i32) -> i32 { a + 1 }"),
        "{asked}"
    );
}

/// A campaign outside missions on what changed since gives the empty tree
/// for a fork point (SPEC 4.4, the campaigns outside missions): every line
/// of each file handed is then a line changed, so the file is mutated
/// whole, and a file removed gives no hunk — a campaign that found nothing,
/// not one that could not run.
///
/// Run, with a real `git` and a stub `cargo`. Measured with this script and
/// cargo-mutants 27.1.0 on a real crate: a file handed alone, 10 tried, as
/// `--file`; beside a removed one, the same 10; a removed one alone, or a
/// file with nothing to mutate, done with nothing tried.
#[test]
#[cfg(unix)]
fn against_the_empty_tree_each_file_handed_is_mutated_whole() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, _base) = forked_tree(&root);
    let empty = {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["hash-object", "-t", "tree", "/dev/null"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let asked = root.join("asked.txt");
    let path = stub_cargo(
        &root,
        &format!(
            "#!/bin/sh
echo \"$@\" > {asked}
out=\"\"
diff=\"\"
while [ $# -gt 0 ]; do
  case \"$1\" in
    --output) out=$2 ;;
    --in-diff) diff=$2; cat \"$2\" >> {asked} ;;
  esac
  shift
done
if [ ! -s \"$diff\" ]; then
  echo ' INFO Diff file is empty' >&2
  exit 0
fi
echo 'MissedMutant|src/lib.rs|1|1|src/lib.rs:1:33: replace > with == in keep' \\
  | mutants-out \"$out/mutants.out\"
exit 2
",
            asked = asked.display()
        ),
    );
    let run = |paths: &[&str]| {
        let out = sh()
            .arg(&script)
            .arg("off-mission-abc")
            .args(paths)
            .env("PATH", &path)
            .env(nunki::mutants::BASE_ENV, &empty)
            .current_dir(&tree)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(
            nunki::mutants::completed(&said),
            "{paths:?}: {said}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        said
    };

    let said = run(&["src/gone.rs", "src/lib.rs"]);
    assert_eq!(nunki::mutants::parse(&said).len(), 1, "{said}");
    let asked_now = std::fs::read_to_string(&asked).unwrap();
    assert!(asked_now.lines().next().unwrap().contains("--in-diff"));
    // The whole file, the line the last commit left alone included.
    for line in [
        "+pub fn keep(a: i32) -> bool { a > 2 }",
        "+pub fn other(a: i32) -> i32 { a + 2 }",
    ] {
        assert!(asked_now.contains(line), "{line}: {asked_now}");
    }
    assert!(
        !asked_now
            .lines()
            .any(|l| l.starts_with('-') && !l.starts_with("---")),
        "a line removed: {asked_now}"
    );

    let said = run(&["src/gone.rs"]);
    assert_eq!(nunki::mutants::tried(&said), Some(0), "{said}");
    assert!(nunki::mutants::parse(&said).is_empty(), "{said}");
}

/// A diff that reaches no mutant is a campaign that found nothing, not one
/// that could not run.
///
/// Measured on cargo-mutants 27.1.0: a comment-only diff makes it exit 0
/// with "No mutants to filter", and without writing `mutants.out` at all. A
/// crate that does not parse also leaves no `mutants.out`, but exits 1 —
/// `a_campaign_that_could_not_run_does_not_report_the_last_ones_survivors`
/// holds that side, with and without the fork point.
#[test]
#[cfg(unix)]
fn a_diff_that_reaches_no_mutant_is_a_campaign_that_found_nothing() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, base) = forked_tree(&root);
    let path = stub_cargo(
        &root,
        "#!/bin/sh\necho ' INFO No mutants to filter' >&2\nexit 0\n",
    );

    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&tree)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        nunki::mutants::completed(&said),
        "a campaign with nothing to mutate never finished: {said}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(nunki::mutants::parse(&said).is_empty(), "{said}");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}

/// A campaign ends with its tool however soon the tool ends, the sweeper
/// beside it included.
///
/// A tool that ends at once is when the sweeper was stopped before it had
/// set its own trap, and a TERM that reaches a subshell then is lost: on
/// CI, `a_diff_that_reaches_no_mutant_is_a_campaign_that_found_nothing`
/// waited 41 minutes on a sweeper that outlived its TERM. So the campaign
/// is run many times over at once, under dash when there is one — the shell
/// of the Rust image, and the one that lost it — each in a process group of
/// its own, killed whole if it outlives its deadline.
#[test]
#[cfg(unix)]
fn a_campaign_whose_tool_ends_at_once_ends_with_it() {
    use std::os::unix::process::CommandExt;
    use std::time::{Duration, Instant};

    const THREADS: usize = 16;
    const RUNS: usize = 20;
    let shell = if Path::new("/bin/dash").exists() {
        "/bin/dash"
    } else {
        "sh"
    };
    // Each thread its own repository: two campaigns never share a copy.
    let (outlived, reached): (Vec<Vec<String>>, Vec<usize>) = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS)
            .map(|thread| {
                scope.spawn(move || {
                    let (_dir, root, _nunki) = fresh();
                    let home = home(&root);
                    init(&root, &home, &["rust".to_string()]).unwrap();
                    let script = home
                        .join(nunki::project::STACKS_DIR)
                        .join("rust")
                        .join(nunki::mutants::SCRIPT);
                    let (tree, base) = forked_tree(&root);
                    // `true` itself, and not a script: the sooner the tool
                    // ends, the sooner the sweeper is stopped after it
                    // started. Measured on the script before this test, with
                    // a stand-in script that wrote a file and exited, not
                    // one of 96 campaigns outlived its tool; with `true`, 6
                    // of 320 did.
                    let path = stub_cargo(&root, "#!/bin/sh\nexit 0\n");
                    let cargo = root.join("stubs/cargo");
                    std::fs::remove_file(&cargo).unwrap();
                    std::os::unix::fs::symlink(true_on_the_path(), &cargo).unwrap();
                    let mut outlived = Vec::new();
                    let mut completed = 0;
                    for run in 0..RUNS {
                        let mut command = std::process::Command::new(shell);
                        for variable in nunki::mutants::CAMPAIGN_ENV {
                            command.env_remove(variable);
                        }
                        let mut child = command
                            .arg(&script)
                            .arg("abc123")
                            .arg("src/lib.rs")
                            .env("PATH", &path)
                            .env(nunki::mutants::BASE_ENV, &base)
                            .current_dir(&tree)
                            .stdin(std::process::Stdio::null())
                            // Into a file, not a pipe: what outlived the
                            // script would hold a pipe open.
                            .stdout(std::fs::File::create(root.join("said")).unwrap())
                            .stderr(std::process::Stdio::null())
                            .process_group(0)
                            .spawn()
                            .expect("the shell runs the campaign");
                        let deadline = Instant::now() + Duration::from_secs(20);
                        while child.try_wait().unwrap().is_none() {
                            if Instant::now() > deadline {
                                // The whole group: the sweeper with the script.
                                let _ = std::process::Command::new("kill")
                                    .args(["-KILL", "--", &format!("-{}", child.id())])
                                    .status();
                                let _ = child.wait();
                                outlived.push(format!("thread {thread}, run {run}"));
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(20));
                        }
                        // The campaign reached its tool, and the sweeper
                        // started beside it, only if it says it completed.
                        let said = std::fs::read_to_string(root.join("said")).unwrap();
                        if nunki::mutants::completed(&said) {
                            completed += 1;
                        }
                    }
                    (outlived, completed)
                })
            })
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).unzip()
    });
    let outlived: Vec<String> = outlived.into_iter().flatten().collect();
    assert!(
        outlived.is_empty(),
        "under {shell}, {} of {} campaigns outlived their tool by 20 s: {outlived:?}",
        outlived.len(),
        THREADS * RUNS
    );
    assert_eq!(
        reached.iter().sum::<usize>(),
        THREADS * RUNS,
        "every campaign reached its tool and completed"
    );

    // And nothing it leaves behind holds its output open: the sweeper's nap
    // outlives the KILL that ends the sweeper, for as long as it naps.
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, base) = forked_tree(&root);
    let path = stub_cargo(&root, "#!/bin/sh\nexit 0\n");
    let mut command = sh();
    command
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&tree);
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(command.output());
    });
    let out = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the campaign's output was still open 10 s after it began")
        .unwrap();
    assert!(
        nunki::mutants::completed(&String::from_utf8_lossy(&out.stdout)),
        "{out:?}"
    );
    assert!(out.stderr.is_empty(), "nothing said on stderr: {out:?}");
}

/// The `true` on the path, as a file a symbolic link can point at.
#[cfg(unix)]
fn true_on_the_path() -> std::path::PathBuf {
    ["/usr/bin/true", "/bin/true"]
        .iter()
        .map(std::path::PathBuf::from)
        .find(|p| p.exists())
        .expect("a `true` in /usr/bin or /bin")
}

/// A base the copy cannot diff against is a campaign that cannot run, said
/// as one — never a silent fall back to mutating whole files.
#[test]
#[cfg(unix)]
fn a_campaign_that_cannot_diff_against_its_base_says_so() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, _base) = forked_tree(&root);
    let called = root.join("called");
    let path = stub_cargo(
        &root,
        &format!("#!/bin/sh\ntouch {}\nexit 0\n", called.display()),
    );

    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env(
            nunki::mutants::BASE_ENV,
            "0123456789abcdef0123456789abcdef01234567",
        )
        .current_dir(&tree)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert_ne!(out.status.code(), Some(0), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("cannot diff against the base"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!called.exists(), "it mutated anyway");
}

/// With the fork point, a campaign that left no `mutants.out` is either one
/// with nothing to mutate or one that could not run, and only cargo-mutants'
/// status tells them apart: a crate that does not parse exits 1 (measured on
/// 27.1.0). Read as "nothing to mutate", gate 7 would go green on a crate
/// nobody could mutate.
#[test]
#[cfg(unix)]
fn a_campaign_that_could_not_run_is_not_read_as_one_with_nothing_to_mutate() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, base) = forked_tree(&root);
    let path = stub_cargo(
        &root,
        "#!/bin/sh\necho 'cannot parse string into token stream' >&2\nexit 1\n",
    );

    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&tree)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert_ne!(out.status.code(), Some(0), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("left no"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The diff's paths are the stack's own, from where cargo-mutants runs.
///
/// A stack below the repository's root runs its campaign from its own
/// directory, where the crate's files are `src/…`; a diff that names them
/// `backend/src/…` matches none of them.
#[test]
#[cfg(unix)]
fn the_campaign_diff_names_files_from_the_stacks_own_directory() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, base) = forked_tree(&root);
    // The same crate, moved below the root after the fork point: its own
    // commit, so the change and the move are both in the diff.
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    std::fs::create_dir_all(tree.join("backend")).unwrap();
    git(&["mv", "src", "backend/src"]);
    git(&["commit", "-q", "-m", "move"]);
    let asked = root.join("asked.txt");
    let path = stub_cargo(
        &root,
        &format!(
            "#!/bin/sh
out=\"\"
while [ $# -gt 0 ]; do
  case \"$1\" in
    --output) out=$2 ;;
    --in-diff) cat \"$2\" > {asked} ;;
  esac
  shift
done
mkdir -p \"$out/mutants.out\"
: > \"$out/mutants.out/missed.txt\"
",
            asked = asked.display()
        ),
    );

    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(tree.join("backend"))
        .output()
        .unwrap();
    assert!(
        nunki::mutants::completed(&String::from_utf8_lossy(&out.stdout)),
        "{out:?}"
    );
    let asked = std::fs::read_to_string(&asked).unwrap();
    assert!(asked.contains("+++ b/src/lib.rs"), "{asked}");
    assert!(!asked.contains("backend/"), "{asked}");
}

// ---------------------------------------------------------------------------
// Every stack's campaign says how many mutants it tried (SPEC 4.4, gate 7 at
// `standard`). Each is run with stubs standing in for its tool, writing what
// the tool writes, so what is asserted is what the script does with it.
// ---------------------------------------------------------------------------

/// Stubs on a fresh `PATH`, each an executable shell script.
/// Stands in for what cargo-mutants 27.1.0 leaves in `mutants.out`, the
/// directory it is given: `mutants.json`, its listing of every mutant, and
/// `outcomes.json`, its account of what it did with each, closed by its
/// tallies — the shapes measured on the real tool
/// (`the_rust_campaign_records_every_survivor_of_a_name_with_a_tab_or_a_newline`).
/// One mutant per line on stdin, `summary|file|first line|last line|name`,
/// `-` as the summary of a mutant listed and never tried. `STUB_MISSED`, when
/// set, is the `missed` tally whatever the outcomes say: a tool whose
/// account disagrees with itself.
#[cfg(unix)]
const MUTANTS_OUT: &str = r#"#!/bin/sh
set -e
mkdir -p "$1"
all=$(jq -R -s '[split("\n")[] | select(length > 0) | split("|")
  | {summary: .[0], mutant: {name: (.[4:] | join("|")), file: .[1],
     span: {start: {line: (.[2] | tonumber), column: 1},
            end: {line: (.[3] | tonumber), column: 1}}}}]')
printf '%s' "$all" | jq '[.[].mutant]' > "$1/mutants.json"
printf '%s' "$all" | jq --argjson missed "${STUB_MISSED:-null}" '
  def n(s): [.[] | select(.summary == s)] | length;
  {
    outcomes: ([{scenario: "Baseline", summary: "Success"}]
      + [.[] | select(.summary != "-") | {scenario: {Mutant: .mutant}, summary}]),
    total_mutants: length,
    missed: ($missed // n("MissedMutant")),
    caught: n("CaughtMutant"),
    timeout: n("Timeout"),
    unviable: n("Unviable"),
    success: 0
  }' > "$1/outcomes.json"
"#;

/// What a stubbed `uv` does first for the Python campaign: the program the
/// campaign runs in the project's interpreter (`uv run … python -`) runs for
/// real, in `python3`, with [`DIFF_APPLY`] standing in for the one module of
/// mutmut it imports.
#[cfg(unix)]
const UV_RUNS_PYTHON: &str = "case \"$*\" in\n  \"run --frozen --no-sync python -\"*)\n    shift 4\n    PYTHONPATH=\"${0%/*}/pylib\" exec python3 \"$@\"\n    ;;\nesac\n";

/// A stand-in for mutmut's `get_diff_for_mutant`, written beside the stubs
/// as `pylib/mutmut/mutation/diff_apply.py`: the diff is the one the stubbed
/// `uv` prints for `mutmut show`, as the campaign once asked for it.
#[cfg(unix)]
const DIFF_APPLY: &str = r#"import subprocess


def get_diff_for_mutant(mutant_name, source=None, path=None):
    return subprocess.run(
        ["uv", "run", "--frozen", "--no-sync", "mutmut", "show", mutant_name],
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    ).stdout
"#;

/// A `uv` stub for the Python campaign: `body`, after [`UV_RUNS_PYTHON`].
#[cfg(unix)]
fn python_uv(body: &str) -> String {
    let rest = body
        .strip_prefix("#!/bin/sh\n")
        .expect("a stub starts with its shebang");
    format!("#!/bin/sh\n{UV_RUNS_PYTHON}{rest}")
}

#[cfg(unix)]
fn stubs(at: &Path, scripts: &[(&str, &str)]) -> String {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(at).unwrap();
    for (name, body) in scripts.iter().chain(&[("mutants-out", MUTANTS_OUT)]) {
        std::fs::write(at.join(name), body).unwrap();
        std::fs::set_permissions(at.join(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let mutation = at.join("pylib/mutmut/mutation");
    std::fs::create_dir_all(&mutation).unwrap();
    std::fs::write(at.join("pylib/mutmut/__init__.py"), "").unwrap();
    std::fs::write(mutation.join("__init__.py"), "").unwrap();
    std::fs::write(mutation.join("diff_apply.py"), DIFF_APPLY).unwrap();
    format!(
        "{}:{}",
        at.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

#[cfg(unix)]
fn campaign_of(stack: &str, touched: &str, stub: &[(&str, &str)]) -> (String, String) {
    let (said, why, _) = campaign_in(stack, touched, stub, &[]);
    (said, why)
}

/// [`campaign_of`], in a tree holding `files`, and with the exit status.
#[cfg(unix)]
fn campaign_in(
    stack: &str,
    touched: &str,
    stub: &[(&str, &str)],
    files: &[(&str, &str)],
) -> (String, String, Option<i32>) {
    campaign_with(stack, touched, stub, files, &[])
}

/// [`campaign_in`], with `env` set on the script as `nunki` sets it.
#[cfg(unix)]
fn campaign_with(
    stack: &str,
    touched: &str,
    stub: &[(&str, &str)],
    files: &[(&str, &str)],
    env: &[(&str, &str)],
) -> (String, String, Option<i32>) {
    let touched: Vec<&str> = touched.split_whitespace().collect();
    campaign_of_paths(stack, &touched, stub, files, env)
}

/// [`campaign_with`], with the touched paths given one by one, so that a
/// path may hold a space.
#[cfg(unix)]
fn campaign_of_paths(
    stack: &str,
    touched: &[&str],
    stub: &[(&str, &str)],
    files: &[(&str, &str)],
    env: &[(&str, &str)],
) -> (String, String, Option<i32>) {
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &[stack.to_string()]).unwrap();
    let script = home(&root).join("stacks").join(stack).join("mutation.sh");
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(&tree).unwrap();
    for (path, body) in files {
        let at = tree.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, body).unwrap();
    }
    let path = stubs(&dir.path().join("stub-bin"), stub);
    // One argument per path, as `nunki` passes them.
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .args(touched)
        .env("PATH", path)
        .envs(env.iter().copied())
        .current_dir(&tree)
        .output()
        .expect("sh runs the campaign");
    let left: Vec<String> = std::fs::read_dir(&tree)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        format!(
            "{}\nleft in the tree: {left:?}",
            String::from_utf8_lossy(&out.stderr)
        ),
        out.status.code(),
    )
}

/// Rust: caught, missed and timed out are tried — read from cargo-mutants'
/// own tallies, closing `outcomes.json` — and unviable is not. And the
/// survivors it reported, `missed`, from that tally and never from the
/// lines the script printed: a tool whose tally says three while its
/// outcomes name one is a campaign `nunki` refuses, with both numbers.
#[cfg(unix)]
#[test]
fn the_rust_campaign_says_how_many_mutants_it_tried() {
    let cargo = "#!/bin/sh
out=\"\"
while [ $# -gt 0 ]; do
  if [ \"$1\" = --output ]; then out=$2; fi
  shift
done
mutants-out \"$out/mutants.out\" <<'LISTED'
CaughtMutant|src/lib.rs|2|2|src/lib.rs:2:5: replace keep -> bool with true
CaughtMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with == in keep
CaughtMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with < in keep
MissedMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with >= in keep
Timeout|src/lib.rs|9|9|src/lib.rs:9:1: replace spin with ()
Unviable|src/lib.rs|5|5|src/lib.rs:5:5: replace make -> Opaque with Default::default()
Unviable|src/lib.rs|6|6|src/lib.rs:6:5: replace x
LISTED
exit 2
";
    let (said, why) = campaign_of("rust", "src/lib.rs", &[("cargo", cargo)]);
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::parse(&said).len(), 1, "{said}");
    assert_eq!(nunki::mutants::tried(&said), Some(5), "{said}\n{why}");
    // Seven mutants listed, two of them unviable: five testable found.
    assert_eq!(nunki::mutants::found(&said), Some(5), "{said}\n{why}");
    assert!(said.contains(r#""missed":1"#), "{said}");
    assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");

    let (said, why, _) = campaign_with(
        "rust",
        "src/lib.rs",
        &[("cargo", cargo)],
        &[],
        &[("STUB_MISSED", "3")],
    );
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::parse(&said).len(), 1, "{said}");
    let refused = nunki::mutants::unmeasured(&said).unwrap_or_else(|| panic!("{said}"));
    assert!(
        refused.contains("reported 3 survivor(s)") && refused.contains("read 1 survivor"),
        "{refused}"
    );
}

/// Rust: each file's counts too, keyed by the file each mutant names in the
/// tool's own JSON — `tried` from its outcomes, `found` from its listing
/// less the unviable ones — adding up to the totals, so `nunki` can rebuild
/// a later partial campaign from them (SPEC 4.4, the chain of campaigns).
/// A listing `jq` cannot read gives none.
#[cfg(unix)]
#[test]
fn the_rust_campaign_counts_each_file() {
    let cargo = |after: &str| {
        format!(
            "#!/bin/sh
out=\"\"
while [ $# -gt 0 ]; do
  if [ \"$1\" = --output ]; then out=$2; fi
  shift
done
o=\"$out/mutants.out\"
mutants-out \"$o\" <<'LISTED'
CaughtMutant|src/lib.rs|2|2|src/lib.rs:2:5: replace keep -> bool with true
CaughtMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with < in keep
Timeout|src/lib.rs|9|9|src/lib.rs:9:1: replace spin with ()
-|src/lib.rs|4|4|src/lib.rs:4:1: replace never tried
CaughtMutant|src/b.rs|2|2|src/b.rs:2:7: replace * with + in b
MissedMutant|src/b.rs|2|2|src/b.rs:2:7: replace * with / in b
Unviable|src/b.rs|5|5|src/b.rs:5:5: replace make -> Opaque with Default::default()
MissedMutant|src/co:lon.rs|1|1|src/co:lon.rs:1:1: replace c -> u8 with 0
LISTED
{after}
exit 2
"
        )
    };
    let (said, why) = campaign_of("rust", "src/lib.rs", &[("cargo", &cargo(""))]);
    let files = nunki::mutants::by_file(&said, "h").unwrap_or_else(|| panic!("{said}\n{why}"));
    let count = |f: &str| (files[f].tried, files[f].found);
    assert_eq!(count("src/lib.rs"), (3, Some(4)), "{said}");
    assert_eq!(count("src/b.rs"), (2, Some(2)), "{said}");
    // A colon in the path: keyed by the tool's file, both counts alike,
    // never by the text before the first colon (HQ review of 00f8e51).
    assert_eq!(count("src/co:lon.rs"), (1, Some(1)), "{said}");
    assert_eq!(files.len(), 3, "{said}");
    assert_eq!(nunki::mutants::tried(&said), Some(6));
    assert_eq!(nunki::mutants::found(&said), Some(7));
    let survivors = nunki::mutants::parse(&said);
    assert_eq!(
        survivors
            .iter()
            .map(|s| (s.file.as_str(), s.description.as_str()))
            .collect::<Vec<_>>(),
        [
            ("src/b.rs", "replace * with / in b"),
            ("src/co:lon.rs", "replace c -> u8 with 0"),
        ],
        "{said}"
    );

    // The listing unreadable: no file for any mutant found, so no per-file
    // count, and the totals still said.
    let (said, why) = campaign_of(
        "rust",
        "src/lib.rs",
        &[("cargo", &cargo("echo 'not json' > \"$o/mutants.json\""))],
    );
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::tried(&said), Some(6));
    assert!(!said.contains("measured"), "{said}");
    assert_eq!(nunki::mutants::by_file(&said, "h"), None, "{said}");

    // Nothing this branch touched is mutable: counted, and nothing in it.
    let (said, why) = campaign_of("rust", "README.md", &[("cargo", "#!/bin/sh\nexit 9\n")]);
    assert_eq!(
        nunki::mutants::by_file(&said, "h"),
        Some(Default::default()),
        "{said}\n{why}"
    );
}

/// Python: each touched file's counts, and the totals they add up to. A
/// mutant mutmut's type check caught, or one it skipped, is neither found nor
/// tried: no test had to kill it, as none has to kill cargo-mutants'
/// unviable ones. One left `not checked` is found and not tried, and is a
/// survivor. Without `NUNKI_BASE` — a run by hand — every mutant of a touched
/// file counts.
#[cfg(unix)]
#[test]
fn the_python_campaign_counts_each_file_and_leaves_out_what_no_test_had_to_kill() {
    if !present(
        "python3",
        "the_python_campaign_counts_each_file_and_leaves_out_what_no_test_had_to_kill",
    ) {
        return;
    }
    let uv = python_uv(
        r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    mkdir -p mutants/src/pkg
    printf '%s' '{"exit_code_by_key":{"pkg.thing.x_a__mutmut_1":1,"pkg.thing.x_a__mutmut_2":3,"pkg.thing.x_a__mutmut_3":37,"pkg.thing.x_a__mutmut_4":0,"pkg.thing.x_a__mutmut_5":null,"pkg.thing.x_a__mutmut_6":34}}' > mutants/src/pkg/thing.py.meta
    ;;
  *"mutmut results"*)
    printf '    pkg.thing.x_a__mutmut_3: caught by type check\n    pkg.thing.x_a__mutmut_4: survived\n    pkg.thing.x_a__mutmut_5: not checked\n    pkg.thing.x_a__mutmut_6: skipped\n'
    ;;
  *"mutmut show"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n-    return a > b\n+    return a >= b\n'
    ;;
esac
exit 0
"#,
    );
    let (said, why, code) = campaign_in(
        "python",
        "src/pkg/thing.py",
        &[("uv", &uv)],
        &[("src/pkg/thing.py", "def x_a(a, b):\n    return a > b\n")],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    let survivors: Vec<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(
        survivors,
        ["pkg.thing.x_a__mutmut_4", "pkg.thing.x_a__mutmut_5"],
        "{said}"
    );
    assert_eq!(nunki::mutants::tried(&said), Some(3), "{said}\n{why}");
    assert_eq!(nunki::mutants::found(&said), Some(4), "{said}\n{why}");
    let files = nunki::mutants::by_file(&said, "h").expect("each file is counted");
    let thing = &files["src/pkg/thing.py"];
    assert_eq!((thing.tried, thing.found), (3, Some(4)), "{said}");
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":3,"found":4,"by_file":true}"#),
        "{said}"
    );
    assert!(
        !why.contains("\"mutants\""),
        "mutants/ was left behind: {why}"
    );
}

/// The Python campaign, run as `nunki` runs it on a branch: in a git tree
/// whose branch changed `src/pkg/thing.py` from `before` to `after` — or
/// removed it, when `after` is empty — with the fork point in `NUNKI_BASE`.
#[cfg(unix)]
fn python_campaign_on_branch(before: &str, after: &str, uv: &str) -> (String, String, Option<i32>) {
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &["python".to_string()]).unwrap();
    let script = home(&root).join("stacks/python/mutation.sh");
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(tree.join("src/pkg")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["init", "-q", "-b", "dev"]);
    std::fs::write(tree.join("src/pkg/thing.py"), before).unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    if after.is_empty() {
        git(&["rm", "-q", "src/pkg/thing.py"]);
    } else {
        std::fs::write(tree.join("src/pkg/thing.py"), after).unwrap();
    }
    git(&["commit", "-q", "-am", "branch"]);
    let path = stubs(&dir.path().join("stub-bin"), &[("uv", uv)]);
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/pkg/thing.py")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &base)
        .current_dir(&tree)
        .output()
        .expect("sh runs the campaign");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// A module whose branch changed line 7, in `other`, and nothing else.
#[cfg(unix)]
const THING_BEFORE: &str = "def keep(a):\n    return a > 2\n\n\ndef other(a):\n    b = a + 1\n    return b * 3\n\n\nclass Tally:\n    def add(self, n):\n        return n + 1\n";
#[cfg(unix)]
const THING_AFTER: &str = "def keep(a):\n    return a > 2\n\n\ndef other(a):\n    b = a + 1\n    return b * 2\n\n\nclass Tally:\n    def add(self, n):\n        return n + 1\n";

/// mutmut as a filtered run on [`THING_AFTER`] leaves it: `keep` and
/// `Tally.add` not checked, and in `other` a survivor on line 6, which the
/// branch did not change, one on line 7, which it did, and a mutant killed
/// on line 7. `RECORD` is replaced by the mutants mutmut made.
#[cfg(unix)]
const THING_UV: &str = r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    echo "asked: $*" >&2
    RECORD
    ;;
  *"mutmut results"*)
    printf '    pkg.thing.x_keep__mutmut_1: not checked\n    pkg.thing.x_other__mutmut_1: survived\n    pkg.thing.x_other__mutmut_2: survived\n    pkg.thing.xǁTallyǁadd__mutmut_1: not checked\n'
    ;;
  *"mutmut show pkg.thing.x_other__mutmut_1"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,3 +1,3 @@\n def other(a):\n-    b = a + 1\n+    b = a - 1\n     return b * 2\n'
    ;;
  *"mutmut show pkg.thing.x_other__mutmut_2"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,3 +1,3 @@\n def other(a):\n     b = a + 1\n-    return b * 2\n+    return b / 2\n'
    ;;
  *"mutmut show pkg.thing.x_other__mutmut_3"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,3 +1,3 @@\n def other(a):\n     b = a + 1\n-    return b * 2\n+    return b * 3\n'
    ;;
  *"mutmut show"*)
    echo "shown: $*" >&2
    exit 1
    ;;
esac
exit 0
"#;

/// The mutants mutmut makes in [`THING_AFTER`].
#[cfg(unix)]
const THING_MUTANTS: [&str; 5] = [
    "pkg.thing.x_keep__mutmut_1",
    "pkg.thing.x_other__mutmut_1",
    "pkg.thing.x_other__mutmut_2",
    "pkg.thing.x_other__mutmut_3",
    "pkg.thing.xǁTallyǁadd__mutmut_1",
];

/// mutmut's record of [`THING_MUTANTS`] and of `more`, as the filtered run
/// leaves it: the killed mutant of `other` with its exit code, every other
/// one either a survivor or never run, which `mutmut results` lists.
#[cfg(unix)]
fn thing_record(more: &[&str]) -> String {
    let coded: Vec<(&str, &str)> = THING_MUTANTS
        .iter()
        .chain(more)
        .map(|key| {
            let code = if *key == "pkg.thing.x_other__mutmut_3" {
                "1"
            } else {
                "null"
            };
            (*key, code)
        })
        .collect();
    record_coded("src/pkg/thing.py", &coded)
}

/// Python, on a branch: mutmut tests only the functions and methods that
/// hold a changed line, and the campaign counts and reports only the mutants
/// whose change reaches one (SPEC 4.4). `other` is tested whole; its
/// survivor on line 6, which the branch did not change, is neither counted
/// nor reported; `keep` and `Tally.add` are not tested, and nothing of them
/// is even placed. Measured with the real mutmut 3.8.0 the same way: on a
/// branch that changed a function and a method, 13 mutants tested, 6
/// counted, and of the 3 survivors the 2 on changed lines reported.
#[cfg(unix)]
#[test]
fn the_python_campaign_counts_only_the_mutants_of_the_lines_the_branch_changed() {
    if !present(
        "python3",
        "the_python_campaign_counts_only_the_mutants_of_the_lines_the_branch_changed",
    ) {
        return;
    }
    let uv = python_uv(THING_UV).replace("RECORD", &thing_record(&[]));
    let (said, why, code) = python_campaign_on_branch(THING_BEFORE, THING_AFTER, &uv);
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert_eq!(
        asked(&why),
        "run --frozen --no-sync mutmut run pkg.thing.x_other__mutmut_*",
        "only the function that holds a changed line is tested"
    );
    assert!(
        !why.contains("shown: "),
        "a mutant nobody tested was placed: {why}"
    );
    assert_eq!(
        spans(&said),
        [("pkg.thing.x_other__mutmut_2".to_string(), Some((7, 7)))].into(),
        "{said}\n{why}"
    );
    let files = nunki::mutants::by_file(&said, "h").expect("each file is counted");
    let thing = &files["src/pkg/thing.py"];
    assert_eq!((thing.tried, thing.found), (2, Some(2)), "{said}");
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":2,"found":2,"by_file":true}"#),
        "{said}"
    );
}

/// Python, on a branch: a mutant of a function the campaign cannot find in
/// the file is one it cannot say the branch left alone. It is refused, and
/// the campaign measured nothing, rather than passed over as untouched.
#[cfg(unix)]
#[test]
fn a_python_campaign_refuses_a_mutant_of_a_function_it_cannot_find() {
    if !present(
        "python3",
        "a_python_campaign_refuses_a_mutant_of_a_function_it_cannot_find",
    ) {
        return;
    }
    let uv = python_uv(THING_UV).replace("RECORD", &thing_record(&["pkg.thing.x_ghost__mutmut_1"]));
    let (said, why, code) = python_campaign_on_branch(THING_BEFORE, THING_AFTER, &uv);
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert_ne!(code, Some(0), "{why}");
    assert!(
        why.contains("pkg.thing.x_ghost__mutmut_1 is a mutant of src/pkg/thing.py in no function"),
        "{why}"
    );
}

/// Python: a mutant `mutmut results` does not list was killed, since mutmut
/// 3.8.0 lists every other outcome — unless its record says it never ran.
/// That one the campaign cannot account for, and it measured nothing rather
/// than count it killed.
#[cfg(unix)]
#[test]
fn a_python_campaign_refuses_a_mutant_that_never_ran_and_is_not_listed() {
    if !present(
        "python3",
        "a_python_campaign_refuses_a_mutant_that_never_ran_and_is_not_listed",
    ) {
        return;
    }
    let uv = python_uv(THING_UV).replace("RECORD", &record("src/pkg/thing.py", &THING_MUTANTS));
    let (said, why, code) = python_campaign_on_branch(THING_BEFORE, THING_AFTER, &uv);
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert_ne!(code, Some(0), "{why}");
    assert!(
        why.contains("pkg.thing.x_other__mutmut_3 never ran, and mutmut results does not list it"),
        "{why}"
    );
}

/// Python, on a branch whose changed lines are in no function — a module's
/// constant — mutmut mutates nothing the branch changed: the campaign says it
/// finished with nothing tried, and never runs mutmut. And when mutmut does
/// run and refuses its patterns for matching nothing, that is nothing to
/// test only if no record holds a mutant of a function that holds a changed
/// line, or of one the campaign cannot find.
#[cfg(unix)]
#[test]
fn a_python_branch_that_changed_no_function_has_nothing_mutable() {
    if !present(
        "python3",
        "a_python_branch_that_changed_no_function_has_nothing_mutable",
    ) {
        return;
    }
    let done = r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#;
    let uv = python_uv(
        "#!/bin/sh\ncase \"$*\" in\n  *\"mutmut run\"*) echo \"asked: $*\" >&2 ;;\nesac\nexit 0\n",
    );
    let (said, why, code) = python_campaign_on_branch(
        &format!("LIMIT = 3\n\n\n{THING_BEFORE}"),
        &format!("LIMIT = 4\n\n\n{THING_BEFORE}"),
        &uv,
    );
    assert_eq!(code, Some(0), "{why}");
    assert_eq!(said.lines().last(), Some(done), "{said}\n{why}");
    assert!(!why.contains("asked: "), "mutmut ran for nothing: {why}");

    // `other` is changed and holds no mutant: mutmut refuses its pattern.
    let refusing = |keys: &[&str]| {
        python_uv(&format!(
            "#!/bin/sh\ncase \"$*\" in\n  *\"mutmut run\"*)\n    mkdir -p mutants\n    \
             touch mutants/mutmut-stats.json\n    {}\n    \
             echo 'AssertionError: Filtered for specific mutants, but nothing matches' >&2\n    \
             exit 1\n    ;;\nesac\nexit 0\n",
            record("src/pkg/thing.py", keys)
        ))
    };
    let (said, why, code) = python_campaign_on_branch(
        THING_BEFORE,
        THING_AFTER,
        &refusing(&["pkg.thing.x_keep__mutmut_1"]),
    );
    assert_eq!(code, Some(0), "{why}");
    assert_eq!(said.lines().last(), Some(done), "{said}\n{why}");
    for keys in [
        ["pkg.thing.x_other__mutmut_1"],
        ["pkg.thing.x_ghost__mutmut_1"],
    ] {
        let (said, why, code) =
            python_campaign_on_branch(THING_BEFORE, THING_AFTER, &refusing(&keys));
        assert!(!nunki::mutants::completed(&said), "{keys:?}: {said}\n{why}");
        assert_ne!(code, Some(0), "{keys:?}: {why}");
        assert!(
            why.contains("the campaign could not run"),
            "{keys:?}: {why}"
        );
    }
}

/// Python, on a branch: a changed decorator belongs to the function it
/// decorates, which is tested — whether mutmut mutates a decorator was not
/// measured, so the campaign does not assume it never does. And a touched
/// file the branch removed has nothing left to mutate: it is not read, and
/// mutmut is not run for it.
#[cfg(unix)]
#[test]
fn a_python_campaign_tests_a_function_whose_decorator_changed_and_not_a_removed_file() {
    if !present(
        "python3",
        "a_python_campaign_tests_a_function_whose_decorator_changed_and_not_a_removed_file",
    ) {
        return;
    }
    let uv = python_uv(
        "#!/bin/sh\ncase \"$*\" in\n  *\"mutmut run\"*) echo \"asked: $*\" >&2 ;;\nesac\nexit 0\n",
    );
    let decorated = |size: &str| {
        format!(
            "import functools\n\n\n@functools.lru_cache({size})\ndef keep(a):\n    return a > 2\n"
        )
    };
    let (said, why, code) = python_campaign_on_branch(&decorated("1"), &decorated("2"), &uv);
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert_eq!(
        asked(&why),
        "run --frozen --no-sync mutmut run pkg.thing.x_keep__mutmut_*"
    );
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");

    let (said, why, code) = python_campaign_on_branch(THING_BEFORE, "", &uv);
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#),
        "{said}\n{why}"
    );
    assert!(
        !why.contains("asked: "),
        "mutmut ran for a removed file: {why}"
    );
}

/// What dev's Python campaign printed, for a chain to continue from: no
/// count of any file.
#[cfg(unix)]
const PYTHON_LOG_WITHOUT_COUNTS: &str = "{\"id\": \"pkg.thing.x_other__mutmut_2\", \"file\": \"src/pkg/thing.py\", \"line\": 7, \"end_line\": 7, \"description\": \"survived: return b * 2 -> return b / 2\"}\n{\"campaign\":\"done\"}\n";

/// Python's campaign now gives what a chain is rebuilt from (SPEC 4.4, the
/// chain of campaigns). Recorded as `nunki` records it, the log the script
/// prints on a branch lets the next campaign be partial, every other
/// condition being met; dev's log, which counted no file, made it full.
#[cfg(unix)]
#[test]
fn a_python_campaign_lets_the_next_one_be_partial() {
    if !present("python3", "a_python_campaign_lets_the_next_one_be_partial") {
        return;
    }
    let uv = python_uv(THING_UV).replace("RECORD", &thing_record(&[]));
    let (said, why, code) = python_campaign_on_branch(THING_BEFORE, THING_AFTER, &uv);
    assert_eq!(code, Some(0), "{said}\n{why}");
    let head = "c".repeat(40);
    let fork = "f".repeat(40);
    let handed = vec!["src/pkg/thing.py".to_string()];
    let recorded = |log: &str| nunki::mutants::Campaign {
        fingerprint: "fingerprint".to_string(),
        head: head.clone(),
        date: "2026-11-02T00:00:00Z".to_string(),
        survivors: nunki::mutants::parse(log),
        tried: nunki::mutants::tried(log),
        files: nunki::mutants::trusted_files(log, &head, Some(&handed)),
        chain: nunki::mutants::Chain {
            tooling: Some("tools".to_string()),
            fork: Some(fork.clone()),
            handed: Some(handed.clone()),
            ..Default::default()
        },
        stopped: None,
    };
    let next = |previous: &nunki::mutants::Campaign| {
        nunki::mutants::scope(
            nunki::mission::Rigor::Standard,
            nunki::mutants::Replay::WhenChanged,
            Some(previous),
            Ok("tools"),
            &fork,
            |_| None,
            |_| true,
            |_| None,
        )
    };
    assert_eq!(
        next(&recorded(&said)),
        nunki::mutants::Scope::Partial {
            since: head.clone()
        },
        "{said}"
    );
    assert!(
        matches!(
            next(&recorded(PYTHON_LOG_WITHOUT_COUNTS)),
            nunki::mutants::Scope::Full { why } if why.contains("did not count each file")
        ),
        "dev's log"
    );
}

/// A source for the Next.js campaign to find in its tree: it skips a touched
/// path that names no file, as one the branch removed.
#[cfg(unix)]
const PAGE: (&str, &str) = ("app/page.ts", "export const x = 1;\n");

/// Next.js: each file's counts, and the totals. `Killed` and `Timeout` are
/// tried and answered; `Survived` and `NoCoverage` tried and owed; `Pending`
/// found and owed, and not tried; `CompileError`, `RuntimeError` and
/// `Ignored` neither found nor tried, as cargo-mutants' unviable mutants are
/// neither. And a survivor's description names the mutation, not the status
/// it came back with, which changes from one campaign to the next.
#[cfg(unix)]
#[test]
fn the_next_campaign_counts_each_file_and_leaves_out_what_no_test_had_to_kill() {
    if !present(
        "node",
        "the_next_campaign_counts_each_file_and_leaves_out_what_no_test_had_to_kill",
    ) {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    mkdir -p reports/mutation
    printf '%s' '{"files":{"app/page.ts":{"mutants":[
      {"status":"Killed"},{"status":"Timeout"},{"status":"Survived","mutatorName":"M","replacement":"x","location":{"start":{"line":1,"column":1}}},
      {"status":"NoCoverage","mutatorName":"N","replacement":"y","location":{"start":{"line":2,"column":1}}},
      {"status":"Pending","mutatorName":"P","replacement":"z","location":{"start":{"line":3,"column":1}}},
      {"status":"CompileError"},{"status":"RuntimeError"},{"status":"Ignored"}]}}}' > reports/mutation/mutation.json
    ;;
esac
exit 0
"#;
    let (said, why, status) = campaign_in("next", "app/page.ts", &[("pnpm", pnpm)], &[PAGE]);
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    let described: Vec<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|survivor| survivor.description)
        .collect();
    assert_eq!(described, ["M -> x", "N -> y", "P -> z"], "{said}\n{why}");
    assert_eq!(nunki::mutants::tried(&said), Some(4), "{said}\n{why}");
    assert_eq!(nunki::mutants::found(&said), Some(5), "{said}\n{why}");
    assert!(
        said.contains(r#"{"measured":"app/page.ts","tried":4,"found":5}"#),
        "{said}"
    );
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":4,"found":5,"by_file":true}"#),
        "{said}"
    );
}

/// A Stryker that reads `--mutate` as Stryker 10.0.0 does, measured: each
/// flag replaces the one before, its value is split on commas, and each
/// entry is a glob over the tree's files — matched here with the shell's
/// own patterns, whose brackets are minimatch's. Every file it matches gets
/// one survivor in the report, so the survivors say what was mutated.
#[cfg(unix)]
const STRYKER_MUTATE: &str = r#"#!/bin/sh
case "$*" in
  *"stryker run"*) ;;
  *) exit 0 ;;
esac
echo "asked: $*" >&2
mutate=""
while [ $# -gt 0 ]; do
  if [ "$1" = --mutate ]; then mutate=$2; fi
  shift
done
matched=$(find . -type f -name '*.ts' | sed 's#^\./##' | sort | while IFS= read -r file; do
  rest=$mutate
  while [ -n "$rest" ]; do
    pattern=${rest%%,*}
    case "$rest" in
      (*,*) rest=${rest#*,} ;;
      (*) rest="" ;;
    esac
    case "$file" in
      ($pattern) echo "$file"; break ;;
    esac
  done
done)
mkdir -p reports/mutation
printf '%s\n' "$matched" | jq -R -s '{files: (split("\n") | map(select(length > 0))
  | map({key: ., value: {mutants: [{status: "Survived", mutatorName: "M", replacement: "x",
      location: {start: {line: 1, column: 1}}}]}}) | from_entries)}' > reports/mutation/mutation.json
exit 0
"#;

/// Every source the branch touched is mutated, and no other file. Three
/// failures, all measured on Stryker 10.0.0. One `--mutate` per path
/// mutated the last path alone, and the campaign said it finished. A
/// Next.js dynamic route is a glob's character class: `app/[slug]/page.ts`
/// handed as it is mutates `app/s/page.ts`, and `app/[[...rest]]/page.ts`
/// matches nothing. And a path holding a space, split in two, had Stryker
/// read its second half as a configuration file and exit 1.
#[cfg(unix)]
#[test]
fn the_next_campaign_mutates_every_touched_source_and_only_it() {
    if !present(
        "node",
        "the_next_campaign_mutates_every_touched_source_and_only_it",
    ) {
        return;
    }
    let body = "export const x = 1;\n";
    let (said, why, status) = campaign_of_paths(
        "next",
        &[
            "app/page.ts",
            "app/[slug]/page.ts",
            "app/[[...rest]]/page.ts",
            "app/with space/page.ts",
        ],
        &[("pnpm", STRYKER_MUTATE)],
        &[
            ("app/page.ts", body),
            ("app/[slug]/page.ts", body),
            ("app/[[...rest]]/page.ts", body),
            ("app/with space/page.ts", body),
            // What the route's brackets reach when nobody escapes them.
            ("app/s/page.ts", body),
            ("app/r]/page.ts", body),
        ],
        &[],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    let mutated: std::collections::BTreeSet<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|survivor| survivor.file)
        .collect();
    assert_eq!(
        mutated,
        [
            "app/page.ts",
            "app/[slug]/page.ts",
            "app/[[...rest]]/page.ts",
            "app/with space/page.ts",
        ]
        .map(String::from)
        .into(),
        "{said}\n{why}"
    );
}

/// A path holding a comma cannot be handed to Stryker, which splits
/// `--mutate` on commas: the campaign says so and measures nothing, rather
/// than mutate two halves that name no file and finish green.
#[cfg(unix)]
#[test]
fn a_next_campaign_refuses_a_path_stryker_would_split() {
    let (said, why, status) = campaign_in(
        "next",
        "app/page.ts app/a,b.ts",
        &[("pnpm", STRYKER_MUTATE)],
        &[PAGE, ("app/a,b.ts", "export const y = 2;\n")],
    );
    assert_ne!(status, Some(0), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(why.contains("app/a,b.ts holds a comma"), "{why}");
    assert!(!why.contains("asked: "), "Stryker ran: {why}");
}

/// The Next.js campaign, run as `nunki` runs it on a branch: in a git tree
/// whose branch changed `app/page.ts` from `before` to `after` — or removed
/// it, when `after` is empty — with the fork point in `NUNKI_BASE`.
#[cfg(unix)]
fn next_campaign_on_branch(before: &str, after: &str, pnpm: &str) -> (String, String, Option<i32>) {
    next_campaign_naming(before, after, pnpm, None)
}

/// [`next_campaign_on_branch`], handed `names` in `NUNKI_MUTATION_NAMES`
/// when given.
#[cfg(unix)]
fn next_campaign_naming(
    before: &str,
    after: &str,
    pnpm: &str,
    names: Option<&str>,
) -> (String, String, Option<i32>) {
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &["next".to_string()]).unwrap();
    let script = home(&root).join("stacks/next/mutation.sh");
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(tree.join("app")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    git(&["init", "-q", "-b", "dev"]);
    std::fs::write(tree.join("app/page.ts"), before).unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "base"]);
    let fork = git(&["rev-parse", "HEAD"]);
    if after.is_empty() {
        git(&["rm", "-q", "app/page.ts"]);
    } else {
        std::fs::write(tree.join("app/page.ts"), after).unwrap();
    }
    git(&["commit", "-q", "-am", "branch"]);
    let path = stubs(&dir.path().join("stub-bin"), &[("pnpm", pnpm)]);
    let mut campaign = sh();
    campaign
        .arg(&script)
        .arg("abc123")
        .arg("app/page.ts")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &fork)
        .current_dir(&tree);
    if let Some(names) = names {
        campaign.env(nunki::mutants::NAMES_ENV, names);
    }
    let out = campaign.output().expect("sh runs the campaign");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
    )
}

/// A page whose branch changes line 2, removes line 6, and adds lines 8 to
/// 11: three hunks, the second of which adds nothing.
#[cfg(unix)]
const PAGE_BEFORE: &str = "export function a(n: number): number {\n  return n + 1;\n}\n\nexport function b(n: number): number {\n  const unused = 0;\n  return n * 2;\n}\n";
#[cfg(unix)]
const PAGE_AFTER: &str = "export function a(n: number): number {\n  return n + 2;\n}\n\nexport function b(n: number): number {\n  return n * 2;\n}\n\nexport function c(n: number): number {\n  return n - 3;\n}\n";

/// A Stryker that says what it was asked to mutate, refuses a range as
/// Stryker 10.0.0's options validator does — one that starts before line 1
/// or ends before it starts, and the whole run with it — and, as 10.0.0 does
/// when nothing it was handed names a file, exits 1 having run no test.
/// Otherwise it leaves `REPORT` as its report.
#[cfg(unix)]
const STRYKER_RANGES: &str = r#"#!/bin/sh
case "$*" in
  *"stryker run"*) ;;
  *) exit 0 ;;
esac
echo "asked: $*" >&2
mutate=""
while [ $# -gt 0 ]; do
  if [ "$1" = --mutate ]; then mutate=$2; fi
  shift
done
echo "mutate: $mutate" >&2
rest=$mutate
named=0
while [ -n "$rest" ]; do
  entry=${rest%%,*}
  case "$rest" in
    (*,*) rest=${rest#*,} ;;
    (*) rest="" ;;
  esac
  file=${entry%%:*}
  [ -f "$file" ] && named=1
  case "$entry" in
    (*:*-*)
      range=${entry##*:}
      first=${range%-*}
      last=${range#*-}
      if [ "$first" -lt 1 ] || [ "$first" -gt "$last" ]; then
        echo "Mutation range \"$range\" is invalid" >&2
        exit 1
      fi
      ;;
  esac
done
if [ "$named" = 0 ]; then
  echo "No tests were executed. Stryker will exit prematurely." >&2
  exit 1
fi
mkdir -p reports/mutation
printf '%s' 'REPORT' > reports/mutation/mutation.json
exit 0
"#;

/// What Stryker's report could hold for [`PAGE_AFTER`]: a survivor on line 2,
/// which the branch changed; one on line 6, which it did not; a block over
/// lines 1 to 3, which reaches line 2; one whose report gives only where it
/// starts, on line 6; and a mutant killed on line 10, which the branch added.
#[cfg(unix)]
const PAGE_REPORT: &str = r#"{"files":{"app/page.ts":{"mutants":[
  {"status":"Survived","mutatorName":"A","replacement":"a","location":{"start":{"line":2,"column":10},"end":{"line":2,"column":15}}},
  {"status":"Survived","mutatorName":"B","replacement":"b","location":{"start":{"line":6,"column":10},"end":{"line":6,"column":15}}},
  {"status":"NoCoverage","mutatorName":"C","replacement":"{}","location":{"start":{"line":1,"column":38},"end":{"line":3,"column":2}}},
  {"status":"Survived","mutatorName":"E","replacement":"e","location":{"start":{"line":6,"column":1}}},
  {"status":"Killed","mutatorName":"D","replacement":"d","location":{"start":{"line":10,"column":10},"end":{"line":10,"column":15}}}]}}}"#;

/// The lines a branch changed are what Stryker is asked to mutate, one range
/// for each run of lines the diff adds, and what the campaign counts: a
/// mutant whose lines reach a changed one, and no other. A hunk that only
/// removes lines gives no range — Stryker would refuse `5-4`, and the
/// campaign with it.
#[cfg(unix)]
#[test]
fn the_next_campaign_mutates_and_counts_only_the_lines_the_branch_changed() {
    if !present(
        "node",
        "the_next_campaign_mutates_and_counts_only_the_lines_the_branch_changed",
    ) {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", PAGE_REPORT);
    let (said, why, code) = next_campaign_on_branch(PAGE_BEFORE, PAGE_AFTER, &pnpm);
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(
        why.contains("mutate: app/page.ts:2-2,app/page.ts:8-11\n"),
        "{why}"
    );
    let survivors: Vec<(String, u32)> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|survivor| (survivor.description, survivor.line))
        .collect();
    assert_eq!(
        survivors,
        [
            ("A -> a".to_string(), 2),
            ("C -> {}".to_string(), 1),
            ("E -> e".to_string(), 6)
        ],
        "{said}"
    );
    assert_eq!(nunki::mutants::tried(&said), Some(4), "{said}");
    assert_eq!(nunki::mutants::found(&said), Some(4), "{said}");
    assert!(
        said.contains(r#"{"measured":"app/page.ts","tried":4,"found":4}"#),
        "{said}"
    );
}

/// [`PAGE_REPORT`] as a span returns it besides the lines the branch
/// changed: `B`, on line 6, which the branch did not change, and `F`, a
/// second mutation of the very code `B` replaces.
#[cfg(unix)]
const NAMED_REPORT: &str = r#"{"files":{"app/page.ts":{"mutants":[
  {"status":"Survived","mutatorName":"A","replacement":"a","location":{"start":{"line":2,"column":10},"end":{"line":2,"column":15}}},
  {"status":"NoCoverage","mutatorName":"B","replacement":"b","location":{"start":{"line":6,"column":10},"end":{"line":6,"column":15}}},
  {"status":"Survived","mutatorName":"F","replacement":"f","location":{"start":{"line":6,"column":10},"end":{"line":6,"column":15}}},
  {"status":"NoCoverage","mutatorName":"C","replacement":"{}","location":{"start":{"line":1,"column":38},"end":{"line":3,"column":2}}},
  {"status":"Killed","mutatorName":"D","replacement":"d","location":{"start":{"line":10,"column":10},"end":{"line":10,"column":15}}}]}}}"#;

/// A survivor's id carries the span of the code it replaces, and a name
/// handed is run by that span, its columns counted from 0 as `--mutate`
/// counts them where the report counts from 1 (measured on Stryker 10.0.0).
/// Of what the span returns, the campaign reports and counts the mutant
/// named and not `F`, its sibling on a line the branch did not change.
#[cfg(unix)]
#[test]
fn a_next_campaign_runs_a_named_mutant_by_its_span_and_reports_it_alone() {
    if !present(
        "node",
        "a_next_campaign_runs_a_named_mutant_by_its_span_and_reports_it_alone",
    ) {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", NAMED_REPORT);
    let (said, why, code) = next_campaign_naming(
        PAGE_BEFORE,
        PAGE_AFTER,
        &pnpm,
        Some(r#"["app/page.ts:6:10-6:15:B:b"]"#),
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(
        why.contains("mutate: app/page.ts:2-2,app/page.ts:8-11,app/page.ts:6:9-6:14\n"),
        "{why}"
    );
    let ids: Vec<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|survivor| survivor.id)
        .collect();
    assert_eq!(
        ids,
        [
            "app/page.ts:2:10-2:15:A:a",
            "app/page.ts:6:10-6:15:B:b",
            "app/page.ts:1:38-3:2:C:{}"
        ],
        "{said}"
    );
    assert!(
        said.contains(r#"{"measured":"app/page.ts","tried":4,"found":4}"#),
        "{said}"
    );
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":4,"found":4,"by_file":true}"#),
        "{said}"
    );
}

/// Handed names and no path, the campaign runs the named mutants alone,
/// counts them in their file, and reads no diff: there is no git here, and
/// the base names no commit.
#[cfg(unix)]
#[test]
fn a_next_campaign_handed_names_and_no_path_runs_them_alone_and_reads_no_diff() {
    if !present(
        "node",
        "a_next_campaign_handed_names_and_no_path_runs_them_alone_and_reads_no_diff",
    ) {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", NAMED_REPORT);
    let (said, why, code) = campaign_of_paths(
        "next",
        &[],
        &[("pnpm", &pnpm)],
        &[("app/page.ts", PAGE_AFTER)],
        &[
            (nunki::mutants::BASE_ENV, "not-a-commit"),
            (
                nunki::mutants::NAMES_ENV,
                r#"["app/page.ts:6:10-6:15:B:b"]"#,
            ),
        ],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(why.contains("mutate: app/page.ts:6:9-6:14\n"), "{why}");
    let ids: Vec<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|survivor| survivor.id)
        .collect();
    assert_eq!(ids, ["app/page.ts:6:10-6:15:B:b"], "{said}");
    assert!(
        said.contains(r#"{"measured":"app/page.ts","tried":1,"found":1}"#),
        "{said}"
    );
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":1,"found":1,"by_file":true}"#),
        "{said}"
    );
}

/// What a campaign cannot run by name measured nothing, and Stryker is not
/// started: a list that is not one, a name without a span — what an older
/// script gave — a name in a file that is not there, and one in a file
/// whose path `--mutate` would split.
#[cfg(unix)]
#[test]
fn a_next_campaign_refuses_names_it_cannot_run_before_stryker_starts() {
    if !present(
        "node",
        "a_next_campaign_refuses_names_it_cannot_run_before_stryker_starts",
    ) {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", NAMED_REPORT);
    for (names, said_why) in [
        (r#"{"a":1}"#, "is a JSON list of at least one mutant's name"),
        ("[]", "is a JSON list of at least one mutant's name"),
        (
            r#"["app/page.ts:6:10:B:b"]"#,
            "is no name this script gives",
        ),
        (
            r#"["app/gone.ts:6:10-6:15:B:b"]"#,
            "names app/gone.ts, which is not in the code",
        ),
        (r#"["app/a,b.ts:1:1-1:5:B:b"]"#, "app/a,b.ts holds a comma"),
    ] {
        let (said, why, code) = campaign_of_paths(
            "next",
            &[],
            &[("pnpm", &pnpm)],
            &[
                ("app/page.ts", PAGE_AFTER),
                ("app/a,b.ts", "export const y = 2;\n"),
            ],
            &[(nunki::mutants::NAMES_ENV, names)],
        );
        assert_ne!(code, Some(0), "{names}: {said}\n{why}");
        assert!(!nunki::mutants::completed(&said), "{names}: {said}\n{why}");
        assert!(why.contains(said_why), "{names}: {why}");
        assert!(!why.contains("asked: "), "{names}: Stryker ran: {why}");
    }
}

/// Two survivors of the very same code share a span, and `--mutate` is
/// handed it once; each is reported, under its own id.
#[cfg(unix)]
#[test]
fn a_next_campaign_runs_one_span_for_two_survivors_of_the_same_code() {
    if !present(
        "node",
        "a_next_campaign_runs_one_span_for_two_survivors_of_the_same_code",
    ) {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", NAMED_REPORT);
    let (said, why, code) = campaign_of_paths(
        "next",
        &[],
        &[("pnpm", &pnpm)],
        &[("app/page.ts", PAGE_AFTER)],
        &[(
            nunki::mutants::NAMES_ENV,
            r#"["app/page.ts:6:10-6:15:B:b","app/page.ts:6:10-6:15:F:f"]"#,
        )],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(why.contains("mutate: app/page.ts:6:9-6:14\n"), "{why}");
    let ids: Vec<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|survivor| survivor.id)
        .collect();
    assert_eq!(
        ids,
        ["app/page.ts:6:10-6:15:B:b", "app/page.ts:6:10-6:15:F:f"],
        "{said}"
    );
}

/// A name Stryker does not make again is a mutant no longer in the code,
/// and the campaign measured nothing: read without it, it would report
/// killed a mutant it never ran. Found by its whole id, so a span that
/// holds a mutant of another mutator is not the one named.
#[cfg(unix)]
#[test]
fn a_next_campaign_that_does_not_find_a_named_mutant_measured_nothing() {
    if !present(
        "node",
        "a_next_campaign_that_does_not_find_a_named_mutant_measured_nothing",
    ) {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", NAMED_REPORT);
    for names in [
        r#"["app/page.ts:6:10-6:16:B:b"]"#,
        r#"["app/page.ts:6:10-6:15:G:b"]"#,
    ] {
        let (said, why, code) = campaign_of_paths(
            "next",
            &[],
            &[("pnpm", &pnpm)],
            &[("app/page.ts", PAGE_AFTER)],
            &[(nunki::mutants::NAMES_ENV, names)],
        );
        assert_ne!(code, Some(0), "{names}: {said}\n{why}");
        assert!(!nunki::mutants::completed(&said), "{names}: {said}\n{why}");
        assert!(
            why.contains("asked: "),
            "{names}: Stryker did not run: {why}"
        );
        assert!(
            why.contains(
                "1 of the 1 mutant(s) this campaign was handed by name are not in the code"
            ),
            "{names}: {why}"
        );
    }
}

/// A branch that only removed lines from the sources it touched has nothing
/// mutable, and says so without running Stryker: none of its mutants is on a
/// line the branch changed, and an empty `--mutate` would have Stryker mutate
/// whatever its configuration names.
#[cfg(unix)]
#[test]
fn a_next_branch_that_only_removed_lines_has_nothing_mutable() {
    if !present(
        "node",
        "a_next_branch_that_only_removed_lines_has_nothing_mutable",
    ) {
        return;
    }
    let after = PAGE_BEFORE.replace("  const unused = 0;\n", "");
    let pnpm = STRYKER_RANGES.replace("REPORT", PAGE_REPORT);
    let (said, why, code) = next_campaign_on_branch(PAGE_BEFORE, &after, &pnpm);
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(!why.contains("asked: "), "Stryker ran: {why}");
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#),
        "{said}"
    );
}

/// A source the branch removed is not handed to Stryker, with a base or
/// without one. Handed alone, measured on Stryker 10.0.0, a path that names
/// no file has Stryker exit 1, "No tests were executed": a campaign that
/// could not run, and gate 7 asking for ever.
#[cfg(unix)]
#[test]
fn a_next_campaign_skips_a_source_the_branch_removed() {
    if !present("node", "a_next_campaign_skips_a_source_the_branch_removed") {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", PAGE_REPORT);
    let (said, why, code) = next_campaign_on_branch(PAGE_BEFORE, "", &pnpm);
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert!(!why.contains("asked: "), "Stryker ran: {why}");
    assert_eq!(nunki::mutants::tried(&said), Some(0), "{said}");

    let pnpm = STRYKER_RANGES.replace(
        "REPORT",
        r#"{"files":{"app/page.ts":{"mutants":[{"status":"Killed"}]}}}"#,
    );
    let (said, why, status) = campaign_in(
        "next",
        "app/gone.ts app/page.ts",
        &[("pnpm", &pnpm)],
        &[PAGE],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(why.contains("mutate: app/page.ts\n"), "{why}");
    assert_eq!(nunki::mutants::tried(&said), Some(1), "{said}");

    let (said, why, status) = campaign_in("next", "app/gone.ts", &[("pnpm", &pnpm)], &[PAGE]);
    assert_eq!(status, Some(0), "{why}");
    assert!(!why.contains("asked: "), "Stryker ran: {why}");
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#),
        "{said}"
    );
}

/// A report that holds mutants of a file the campaign did not hand Stryker
/// is one whose patterns took a file by mistake — what an unescaped dynamic
/// route did — and the campaign measured nothing it can name.
#[cfg(unix)]
#[test]
fn a_next_campaign_refuses_a_report_of_a_file_it_did_not_hand() {
    if !present(
        "node",
        "a_next_campaign_refuses_a_report_of_a_file_it_did_not_hand",
    ) {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    mkdir -p reports/mutation
    printf '%s' '{"files":{"app/page.ts":{"mutants":[{"status":"Killed"}]},"app/s/page.ts":{"mutants":[{"status":"Killed"}]}}}' > reports/mutation/mutation.json
    ;;
esac
exit 0
"#;
    let (said, why, status) = campaign_in("next", "app/page.ts", &[("pnpm", pnpm)], &[PAGE]);
    assert_ne!(status, Some(0), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(why.contains("mutants of app/s/page.ts"), "{why}");
}

/// Stryker's incremental file goes in a directory of the campaign's own,
/// outside the tree, that no run has written and that is gone once the
/// campaign ends: a project that turns the mode on reuses nothing, and no
/// file is left beside its sources. Measured on Stryker 10.0.0, with the
/// mode on and its own file kept, a campaign over two ranges reported the
/// 55 mutants of both files, where the ranges hold 14.
#[cfg(unix)]
#[test]
fn the_next_campaign_keeps_strykers_incremental_file_outside_the_tree() {
    if !present(
        "node",
        "the_next_campaign_keeps_strykers_incremental_file_outside_the_tree",
    ) {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*) ;;
  *) exit 0 ;;
esac
while [ $# -gt 0 ]; do
  if [ "$1" = --incrementalFile ]; then
    if [ -e "$2" ]; then echo "an incremental file was already there" >&2; fi
    echo "incremental: $2" >&2
    echo '{}' > "$2"
  fi
  shift
done
mkdir -p reports/mutation
printf '%s' '{"files":{"app/page.ts":{"mutants":[{"status":"Killed"}]}}}' > reports/mutation/mutation.json
exit 0
"#;
    let (said, why, status) = campaign_in("next", "app/page.ts", &[("pnpm", pnpm)], &[PAGE]);
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(!why.contains("already there"), "{why}");
    let file = why
        .lines()
        .find_map(|l| l.strip_prefix("incremental: "))
        .unwrap_or_else(|| panic!("Stryker was given no incremental file: {why}"));
    let file = Path::new(file);
    assert!(file.is_absolute(), "{}", file.display());
    assert!(
        !file.parent().unwrap().exists(),
        "the campaign left {}",
        file.display()
    );
}

/// The Next.js campaign now gives what a chain is rebuilt from (SPEC 4.4,
/// the chain of campaigns). Recorded as `nunki` records it, the log the
/// script prints on a branch lets the next campaign be partial, every other
/// condition being met; dev's log, which counted no file, made it full.
#[cfg(unix)]
#[test]
fn a_next_campaign_lets_the_next_one_be_partial() {
    if !present("node", "a_next_campaign_lets_the_next_one_be_partial") {
        return;
    }
    let pnpm = STRYKER_RANGES.replace("REPORT", PAGE_REPORT);
    let (said, why, code) = next_campaign_on_branch(PAGE_BEFORE, PAGE_AFTER, &pnpm);
    assert_eq!(code, Some(0), "{said}\n{why}");
    let head = "c".repeat(40);
    let fork = "f".repeat(40);
    let handed = vec!["app/page.ts".to_string()];
    let recorded = |log: &str| nunki::mutants::Campaign {
        fingerprint: "fingerprint".to_string(),
        head: head.clone(),
        date: "2026-11-02T00:00:00Z".to_string(),
        survivors: nunki::mutants::parse(log),
        tried: nunki::mutants::tried(log),
        files: nunki::mutants::trusted_files(log, &head, Some(&handed)),
        chain: nunki::mutants::Chain {
            tooling: Some("tools".to_string()),
            fork: Some(fork.clone()),
            handed: Some(handed.clone()),
            ..Default::default()
        },
        stopped: None,
    };
    let next = |previous: &nunki::mutants::Campaign| {
        nunki::mutants::scope(
            nunki::mission::Rigor::Standard,
            nunki::mutants::Replay::WhenChanged,
            Some(previous),
            Ok("tools"),
            &fork,
            |_| None,
            |_| true,
            |_| None,
        )
    };
    assert_eq!(
        next(&recorded(&said)),
        nunki::mutants::Scope::Partial {
            since: head.clone()
        },
        "{said}"
    );
    let dev = "{\"id\":\"app/page.ts:2:10:A:a\",\"file\":\"app/page.ts\",\"line\":2,\"end_line\":2,\"description\":\"Survived: A -> a\"}\n{\"campaign\":\"done\"}\n";
    assert!(
        matches!(
            next(&recorded(dev)),
            nunki::mutants::Scope::Full { why } if why.contains("did not count each file")
        ),
        "dev's log"
    );
}

// ---------------------------------------------------------------------------
// The Rust campaign reads no configuration from the tree it mutates, while
// the Python and Next.js ones read theirs as on `dev` (final HQ review); and
// a campaign that did not complete never says it finished (security round 1
// on the rigor mission, HQ ruling).
// ---------------------------------------------------------------------------

/// A `cargo` that answers like cargo-mutants 27.1.0 on a crate with seven
/// survivors and four caught: with no `--no-config`, a tree
/// `.cargo/mutants.toml` setting `timeout_multiplier = 0` turns all eleven
/// into timeouts, and one with `exclude_re` empties the campaign. Measured
/// on the real tool before this stub was written; the stub keeps what the
/// tool does so the battery can ask the script what it passes.
const CARGO_READING_ITS_CONFIG: &str = r#"#!/bin/sh
out=""; noconfig=0
for arg in "$@"; do
  case "$arg" in --no-config) noconfig=1 ;; esac
done
while [ $# -gt 0 ]; do
  if [ "$1" = --output ]; then out=$2; fi
  shift
done
o="$out/mutants.out"
mkdir -p "$o"
config=.cargo/mutants.toml
if [ "$noconfig" = 0 ] && [ -f "$config" ] && grep -q exclude_re "$config"; then
  mutants-out "$o" < /dev/null
  exit 0
fi
if [ "$noconfig" = 0 ] && [ -f "$config" ] && grep -q timeout_multiplier "$config"; then
  for n in 1 2 3 4 5 6 7 8 9 10 11; do echo "Timeout|src/lib.rs|$n|$n|src/lib.rs:$n:1: replace m$n"; done \
    | mutants-out "$o"
  exit 3
fi
{
  for n in 1 2 3 4; do echo "CaughtMutant|src/lib.rs|$n|$n|src/lib.rs:$n:1: replace c$n"; done
  for n in 5 6 7 8 9 10 11; do echo "MissedMutant|src/lib.rs|$n|$n|src/lib.rs:$n:1: replace m$n"; done
} | mutants-out "$o"
exit 2
"#;

/// A tree config that would hide every survivor, or empty the campaign,
/// changes nothing: the script runs cargo-mutants with `--no-config`.
#[cfg(unix)]
#[test]
fn a_tree_config_changes_nothing_in_the_rust_campaign() {
    let stub = [("cargo", CARGO_READING_ITS_CONFIG)];
    let (plain, why, _) = campaign_in("rust", "src/lib.rs", &stub, &[]);
    assert_eq!(nunki::mutants::parse(&plain).len(), 7, "{plain}\n{why}");
    assert_eq!(nunki::mutants::tried(&plain), Some(11), "{plain}");
    for config in [
        "timeout_multiplier = 0.0\nminimum_test_timeout = 0.0\n",
        "exclude_re = [\".*\"]\n",
    ] {
        let (said, why, _) = campaign_in(
            "rust",
            "src/lib.rs",
            &stub,
            &[(".cargo/mutants.toml", config)],
        );
        assert_eq!(said, plain, "{config} changed the campaign:\n{why}");
    }
}

/// A campaign whose tool did not complete never prints the done line,
/// whatever files it left: cargo-mutants exits 4 when the tests fail on the
/// unmutated code, with every outcome file empty — measured on 27.1.0, 12
/// mutants found and none tested.
#[cfg(unix)]
#[test]
fn a_rust_campaign_whose_baseline_fails_never_says_it_finished() {
    let cargo = r#"#!/bin/sh
out=""
while [ $# -gt 0 ]; do
  if [ "$1" = --output ]; then out=$2; fi
  shift
done
o="$out/mutants.out"
for n in 1 2 3 4 5 6 7 8 9 10 11 12; do echo "-|src/lib.rs|$n|$n|src/lib.rs:$n:1: replace m$n"; done \
  | mutants-out "$o"
exit 4
"#;
    let (said, why, status) = campaign_in("rust", "src/lib.rs", &[("cargo", cargo)], &[]);
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert_ne!(status, Some(0), "{why}");
    assert!(why.contains("exited 4"), "{why}");
    // Any status but the three that mean it completed.
    for status in [1, 70] {
        let cargo = cargo.replace("exit 4", &format!("exit {status}"));
        let (said, why, _) = campaign_in("rust", "src/lib.rs", &[("cargo", &cargo)], &[]);
        assert!(!nunki::mutants::completed(&said), "{status}: {said}\n{why}");
    }
}

/// The python campaign runs with the tree's own mutmut configuration, as on
/// `dev`: mutmut needs `source_paths` to find a project's sources, and a
/// campaign that refused it would turn gate 7 red at the default rigor for
/// every project that sets it (final HQ review). That a tree configuration
/// can shape the campaign is deferred with the rest of campaign isolation.
#[cfg(unix)]
#[test]
fn the_python_campaign_runs_with_the_trees_own_mutmut_config() {
    if !present(
        "python3",
        "the_python_campaign_runs_with_the_trees_own_mutmut_config",
    ) {
        return;
    }
    let uv = python_uv(
        r#"#!/bin/sh
echo "uv $*" >&2
case "$*" in
  *"mutmut run"*)
    RECORD
    ;;
  *"mutmut results"*)
    printf '    pkg.thing.x_a__mutmut_4: survived\n'
    ;;
  *"mutmut show"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n-    return a > b\n+    return a >= b\n'
    ;;
esac
exit 0
"#,
    )
    .replace(
        "RECORD",
        &record("src/pkg/thing.py", &["pkg.thing.x_a__mutmut_4"]),
    );
    for (file, body) in [
        (
            "pyproject.toml",
            "[project]\nname = \"x\"\n\n[tool.mutmut]\nsource_paths = [\"src/\"]\n",
        ),
        ("setup.cfg", "[mutmut]\npaths_to_mutate = src/\n"),
    ] {
        let (said, why, status) = campaign_in(
            "python",
            "src/pkg/thing.py",
            &[("uv", &uv)],
            &[
                (file, body),
                ("src/pkg/thing.py", "def x_a(a, b):\n    return a > b\n"),
            ],
        );
        assert_eq!(status, Some(0), "{file}: {why}");
        assert!(
            why.contains("mutmut run"),
            "{file}: mutmut never ran: {why}"
        );
        assert!(nunki::mutants::completed(&said), "{file}: {said}\n{why}");
        assert_eq!(nunki::mutants::parse(&said).len(), 1, "{file}: {said}");
        assert_eq!(
            said.lines().last(),
            Some(r#"{"campaign":"done","tried":1,"found":1,"by_file":true}"#),
            "{file}: {said}"
        );
    }
}

/// The Next.js campaign runs with the tree's own `stryker.config.json`, as
/// on `dev`: Stryker reads it — its test runner among it, which nothing on
/// the command line overrides — and the report is read where it says the
/// json reporter writes (final HQ review).
#[cfg(unix)]
#[test]
fn the_next_campaign_runs_with_the_trees_own_stryker_config() {
    if !present(
        "node",
        "the_next_campaign_runs_with_the_trees_own_stryker_config",
    ) {
        return;
    }
    // A Stryker that writes its report where the configuration tells it to,
    // and says on stderr what it was asked.
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    echo "stryker asked: $*" >&2
    where=$(jq -r '.jsonReporter.fileName // "reports/mutation/mutation.json"' stryker.config.json)
    mkdir -p "$(dirname "$where")"
    printf '%s' '{"files":{"app/page.ts":{"mutants":[{"status":"Killed"},
      {"status":"Survived","mutatorName":"M","replacement":"x","location":{"start":{"line":1,"column":1}}}]}}}' > "$where"
    ;;
esac
exit 0
"#;
    let config = r#"{"testRunner": "vitest", "jsonReporter": {"fileName": "out/stryker.json"}}"#;
    let (said, why, status) = campaign_in(
        "next",
        "app/page.ts",
        &[("pnpm", pnpm)],
        &[("stryker.config.json", config), PAGE],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(why.contains("stryker asked: "), "Stryker never ran: {why}");
    assert!(!why.contains("--testRunner"), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::parse(&said).len(), 1, "{said}\n{why}");
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":2,"found":2,"by_file":true}"#),
        "{said}"
    );
    // The report it read is the one it removes behind itself.
    assert!(!why.contains("\"out\""), "the report was left: {why}");
}

/// Stryker's status of 0 says little, but anything else is a campaign that
/// did not complete — a failing initial test run among them — and it never
/// says it finished, whatever report it left behind.
#[cfg(unix)]
#[test]
fn a_next_campaign_whose_stryker_fails_never_says_it_finished() {
    if !present(
        "node",
        "a_next_campaign_whose_stryker_fails_never_says_it_finished",
    ) {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    mkdir -p reports/mutation
    printf '%s' '{"files":{"app/page.ts":{"mutants":[{"status":"Killed"}]}}}' > reports/mutation/mutation.json
    exit 1
    ;;
esac
exit 0
"#;
    let (said, why, status) = campaign_in("next", "app/page.ts", &[("pnpm", pnpm)], &[PAGE]);
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert_ne!(status, Some(0), "{why}");
    assert!(why.contains("stryker exited 1"), "{why}");
}

// ---------------------------------------------------------------------------
// `mutation_jobs`, handed to every template in `NUNKI_MUTATION_JOBS`: each
// passes it to its tool's own parallelism option, keeps today's command
// without it, and refuses a value that is not a whole number of at least 1
// before the tool runs.
// ---------------------------------------------------------------------------

/// What the stub tool was asked, from the line it writes on stderr.
#[cfg(unix)]
fn asked(why: &str) -> String {
    why.lines()
        .find_map(|l| l.strip_prefix("asked: "))
        .unwrap_or_else(|| panic!("the tool never ran: {why}"))
        .to_string()
}

/// The values every template refuses, and that never reach the tool.
#[cfg(unix)]
const BAD_JOBS: [&str; 5] = ["0", "-1", "1.5", "four", "04"];

/// Rust: `1` is today's in-place run, argument for argument, and so is no
/// variable at all; above 1 the campaign runs `--jobs N`, in copies, and
/// keeps everything else. The terminal line and its counts are unchanged.
#[cfg(unix)]
#[test]
fn the_rust_campaign_runs_in_place_at_one_job_and_in_parallel_above() {
    let cargo = r#"#!/bin/sh
echo "asked: $*" >&2
out=""
while [ $# -gt 0 ]; do
  if [ "$1" = --output ]; then out=$2; fi
  shift
done
o="$out/mutants.out"
printf '%s\n' 'CaughtMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with == in keep' \
  'MissedMutant|src/lib.rs|2|2|src/lib.rs:2:7: replace > with >= in keep' | mutants-out "$o"
exit 2
"#;
    let run =
        |env: &[(&str, &str)]| campaign_with("rust", "src/lib.rs", &[("cargo", cargo)], &[], env);
    let today = "mutants --no-config --in-place --no-shuffle --exclude-re replace main ->  \
                 --output target/mutants-abc123 --file src/lib.rs";

    let (said, why, status) = run(&[]);
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(asked(&why), today, "without the variable");
    let (one, why, status) = run(&[(nunki::mutants::JOBS_ENV, "1")]);
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(asked(&why), today, "at one job");
    assert_eq!(one, said, "one job says what no variable says");

    let (four, why, status) = run(&[(nunki::mutants::JOBS_ENV, "4")]);
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(
        asked(&why),
        today.replace("--in-place", "--jobs 4 --copy-vcs true"),
        "at four jobs"
    );
    // The same answer: what changes is how the tool runs, not what it says.
    assert_eq!(four, said);
    assert!(nunki::mutants::completed(&four), "{four}");
    assert_eq!(nunki::mutants::tried(&four), Some(2), "{four}");
    assert_eq!(nunki::mutants::found(&four), Some(2), "{four}");
    assert_eq!(nunki::mutants::parse(&four).len(), 1, "{four}");

    for bad in BAD_JOBS {
        let (said, why, status) = run(&[(nunki::mutants::JOBS_ENV, bad)]);
        assert!(!nunki::mutants::completed(&said), "{bad}: {said}");
        assert_ne!(status, Some(0), "{bad}: {why}");
        assert!(!why.contains("asked: "), "{bad} reached the tool: {why}");
        assert!(
            why.contains("NUNKI_MUTATION_JOBS is a whole number of at least 1"),
            "{bad}: {why}"
        );
    }
}

/// Python: the value is mutmut's own `--max-children`; without the
/// variable nothing is passed, and mutmut keeps its default, as today.
#[cfg(unix)]
#[test]
fn the_python_campaign_hands_mutation_jobs_to_mutmut() {
    if !present(
        "python3",
        "the_python_campaign_hands_mutation_jobs_to_mutmut",
    ) {
        return;
    }
    let uv = python_uv(
        r#"#!/bin/sh
case "$*" in
  *"mutmut run"*) echo "asked: $*" >&2 ;;
esac
exit 0
"#,
    );
    let run = |env: &[(&str, &str)]| {
        campaign_with("python", "src/pkg/thing.py", &[("uv", &uv)], &[], env)
    };
    let today = "run --frozen --no-sync mutmut run";

    let (said, why, status) = run(&[]);
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(
        asked(&why),
        format!("{today} pkg.thing.x*"),
        "without the variable"
    );
    assert_eq!(
        said.lines().last(),
        Some(r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#),
        "{said}"
    );
    for n in ["1", "6"] {
        let (said, why, status) = run(&[(nunki::mutants::JOBS_ENV, n)]);
        assert_eq!(status, Some(0), "{why}");
        assert_eq!(
            asked(&why),
            format!("{today} --max-children {n} pkg.thing.x*")
        );
        assert_eq!(
            said.lines().last(),
            Some(r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#),
            "{said}"
        );
    }
    for bad in BAD_JOBS {
        let (said, why, status) = run(&[(nunki::mutants::JOBS_ENV, bad)]);
        assert!(!nunki::mutants::completed(&said), "{bad}: {said}");
        assert_ne!(status, Some(0), "{bad}: {why}");
        assert!(!why.contains("asked: "), "{bad} reached the tool: {why}");
        assert!(
            why.contains("NUNKI_MUTATION_JOBS is a whole number of at least 1"),
            "{bad}: {why}"
        );
    }
}

/// Next.js: the value is Stryker's own `--concurrency`; without the
/// variable nothing is passed, and Stryker keeps its default, as today.
#[cfg(unix)]
#[test]
fn the_next_campaign_hands_mutation_jobs_to_stryker() {
    if !present("node", "the_next_campaign_hands_mutation_jobs_to_stryker") {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    echo "asked: $*" >&2
    mkdir -p reports/mutation
    printf '%s' '{"files":{"app/page.ts":{"mutants":[{"status":"Killed"}]}}}' > reports/mutation/mutation.json
    ;;
esac
exit 0
"#;
    let run = |env: &[(&str, &str)]| {
        campaign_with("next", "app/page.ts", &[("pnpm", pnpm)], &[PAGE], env)
    };
    // The incremental file is in a directory made for the run, and is a new
    // one each time; the rest of the command is what is compared.
    let asked = |why: &str| {
        let asked = asked(why);
        match asked.split_once(" --incrementalFile ") {
            Some((before, after)) => {
                let rest = after.split_once(' ').map_or("", |(_, rest)| rest);
                format!("{before} --incrementalFile SCRATCH {rest}")
            }
            None => asked,
        }
    };
    let today = "exec stryker run --mutate app/page.ts --incrementalFile SCRATCH --cleanTempDir always --reporters json";
    let done = r#"{"campaign":"done","tried":1,"found":1,"by_file":true}"#;

    let (said, why, status) = run(&[]);
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(asked(&why), today, "without the variable");
    assert_eq!(said.lines().last(), Some(done), "{said}");
    for n in ["1", "6"] {
        let (said, why, status) = run(&[(nunki::mutants::JOBS_ENV, n)]);
        assert_eq!(status, Some(0), "{why}");
        assert_eq!(
            asked(&why),
            today.replace(
                "--incrementalFile",
                &format!("--concurrency {n} --incrementalFile")
            )
        );
        assert_eq!(said.lines().last(), Some(done), "{said}");
    }
    for bad in BAD_JOBS {
        let (said, why, status) = run(&[(nunki::mutants::JOBS_ENV, bad)]);
        assert!(!nunki::mutants::completed(&said), "{bad}: {said}");
        assert_ne!(status, Some(0), "{bad}: {why}");
        assert!(!why.contains("asked: "), "{bad} reached the tool: {why}");
        assert!(
            why.contains("NUNKI_MUTATION_JOBS is a whole number of at least 1"),
            "{bad}: {why}"
        );
    }
}

/// The shell every test here spawns a script in carries no campaign
/// variable, whatever this process carries: the battery is the same inside a
/// campaign and outside it. Asked of the command itself, because this
/// process has no `NUNKI_BASE` to inherit outside a campaign, and a test
/// that spawned one would prove nothing here.
#[test]
fn the_scripts_here_never_inherit_a_campaign_variable() {
    for variable in [nunki::mutants::BASE_ENV, nunki::mutants::JOBS_ENV] {
        let removed = sh()
            .get_envs()
            .any(|(key, value)| key == variable && value.is_none());
        assert!(removed, "{variable} reaches the scripts");
    }
}

// ---------------------------------------------------------------------------
// Each template's span output: `end_line`, the last line of the code a
// mutation replaces (HQ review 2, E). The tool is a stub; the template's own
// code reading its output runs for real. The Python and Next.js templates
// read it with their stack's interpreter, so their tests run where `python3`
// or `node` is on the path — as on CI's macOS runners — and say they were
// skipped where it is not, rather than pass on nothing.
// ---------------------------------------------------------------------------

/// Whether `program` runs here; when it does not, the reason the test is
/// skipped is printed.
#[cfg(unix)]
fn present(program: &str, test: &str) -> bool {
    let here = std::process::Command::new(program)
        .arg("--version")
        .output()
        .is_ok();
    if !here {
        eprintln!("{test}: skipped — no `{program}` on the path, so its template code cannot run");
    }
    here
}

/// The shell line a stubbed `mutmut run` uses to leave mutmut's record of
/// `path`, `mutants/<path>.meta`, naming `keys`: where the Python campaign
/// reads a touched file's mutants from. Each is recorded as never run, as a
/// filtered run leaves every mutant it did not take; [`record_coded`] gives
/// each its exit code.
#[cfg(unix)]
fn record(path: &str, keys: &[&str]) -> String {
    let never_ran: Vec<(&str, &str)> = keys.iter().map(|key| (*key, "null")).collect();
    record_coded(path, &never_ran)
}

/// [`record`], with each mutant's exit code as mutmut writes it: `null`
/// for one never run, `1` for one a test killed.
#[cfg(unix)]
fn record_coded(path: &str, keys: &[(&str, &str)]) -> String {
    let keys: Vec<String> = keys
        .iter()
        .map(|(key, code)| format!("\"{key}\":{code}"))
        .collect();
    let dir = std::path::Path::new(path)
        .parent()
        .map(|dir| dir.display().to_string())
        .unwrap_or_default();
    format!(
        "mkdir -p 'mutants/{dir}' && printf '%s' '{{\"exit_code_by_key\":{{{}}}}}' > 'mutants/{path}.meta'",
        keys.join(",")
    )
}

/// The survivors' spans a campaign printed, by id.
#[cfg(unix)]
fn spans(said: &str) -> std::collections::BTreeMap<String, Option<(u32, u32)>> {
    nunki::mutants::parse(said)
        .into_iter()
        .map(|s| (s.id.clone(), s.span()))
        .collect()
}

/// Python: the span is the run of lines mutmut's diff removes, placed in the
/// file — one line, two lines, and a removal in a second hunk read from that
/// hunk's own first line, not the first hunk's.
#[cfg(unix)]
#[test]
fn the_python_campaign_carries_each_survivors_span_from_mutmuts_diff() {
    if !present(
        "python3",
        "the_python_campaign_carries_each_survivors_span_from_mutmuts_diff",
    ) {
        return;
    }
    let thing = "def x_a(a, b):\n    return a > b\n\n\ndef x_b(n):\n    y = n + 1\n    return y\n";
    let uv = python_uv(r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    RECORD
    ;;
  *"mutmut results"*)
    printf 'pkg.thing.x_a__mutmut_1: survived\npkg.thing.x_b__mutmut_2: survived\npkg.thing.x_b__mutmut_3: survived\n'
    ;;
  *"mutmut show pkg.thing.x_a__mutmut_1"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n-    return a > b\n+    return a >= b\n'
    ;;
  *"mutmut show pkg.thing.x_b__mutmut_2"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,3 +1,2 @@\n def x_b(n):\n-    y = n + 1\n-    return y\n+    return None\n'
    ;;
  *"mutmut show pkg.thing.x_b__mutmut_3"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n     return a > b\n@@ -5,3 +5,3 @@\n def x_b(n):\n-    y = n + 1\n+    y = n - 1\n     return y\n'
    ;;
esac
exit 0
"#)
    .replace(
        "RECORD",
        &record(
            "src/pkg/thing.py",
            &[
                "pkg.thing.x_a__mutmut_1",
                "pkg.thing.x_b__mutmut_2",
                "pkg.thing.x_b__mutmut_3",
            ],
        ),
    );
    let (said, why, code) = campaign_in(
        "python",
        "src/pkg/thing.py",
        &[("uv", &uv)],
        &[("src/pkg/thing.py", thing)],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    let spans = spans(&said);
    assert_eq!(spans["pkg.thing.x_a__mutmut_1"], Some((2, 2)), "{said}");
    assert_eq!(spans["pkg.thing.x_b__mutmut_2"], Some((6, 7)), "{said}");
    assert_eq!(
        spans["pkg.thing.x_b__mutmut_3"],
        Some((6, 6)),
        "a second hunk counts from its own first line: {said}"
    );
}

/// Python: a method's survivor reaches gate 7, on the line the file has it.
/// mutmut names a method with its own separator, `xǁCountǁup`, and prints
/// its diff dedented, as a function of its own (both measured on 3.8.0): a
/// name pattern of ASCII letters skipped every method's survivor, and a
/// search for the signature as the diff spells it found none.
#[cfg(unix)]
#[test]
fn the_python_campaign_reports_a_methods_survivor_on_its_own_line() {
    if !present(
        "python3",
        "the_python_campaign_reports_a_methods_survivor_on_its_own_line",
    ) {
        return;
    }
    let thing = "def x_a(a, b):\n    return a > b\n\n\nclass Count:\n    def up(self, n):\n        if n < 0:\n            n = 0\n        return n + 1\n";
    let uv = python_uv(r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    RECORD
    ;;
  *"mutmut results"*)
    printf '    pkg.thing.x_a__mutmut_1: survived\n    pkg.thing.xǁCountǁup__mutmut_2: survived\n'
    ;;
  *"mutmut show pkg.thing.x_a__mutmut_1"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n-    return a > b\n+    return a >= b\n'
    ;;
  *"mutmut show pkg.thing.xǁCountǁup__mutmut_2"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,4 +1,4 @@\n def up(self, n):\n-    if n < 0:\n+    if n <= 0:\n         n = 0\n     return n + 1\n'
    ;;
esac
exit 0
"#)
    .replace(
        "RECORD",
        &record(
            "src/pkg/thing.py",
            &["pkg.thing.x_a__mutmut_1", "pkg.thing.xǁCountǁup__mutmut_2"],
        ),
    );
    let (said, why, code) = campaign_in(
        "python",
        "src/pkg/thing.py",
        &[("uv", &uv)],
        &[("src/pkg/thing.py", thing)],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    let spans = spans(&said);
    assert_eq!(spans.len(), 2, "every survivor, the method's too: {said}");
    assert_eq!(spans["pkg.thing.x_a__mutmut_1"], Some((2, 2)), "{said}");
    assert_eq!(
        spans["pkg.thing.xǁCountǁup__mutmut_2"],
        Some((7, 7)),
        "the method's line in the file, not in its dedented diff: {said}"
    );
}

/// Python: a line of `mutmut results` the campaign cannot read is a
/// campaign that measured nothing, not a line to skip — skipping is how
/// every method's survivor went unseen.
#[cfg(unix)]
#[test]
fn the_python_campaign_refuses_a_result_it_cannot_read() {
    if !present(
        "python3",
        "the_python_campaign_refuses_a_result_it_cannot_read",
    ) {
        return;
    }
    let uv = python_uv(
        r#"#!/bin/sh
case "$*" in
  *"mutmut results"*)
    printf '    pkg.thing.x_a__mutmut_1: killed\n    pkg.thing.x_a mutant 2: survived\n'
    ;;
esac
exit 0
"#,
    );
    let (said, why, code) = campaign_in(
        "python",
        "src/pkg/thing.py",
        &[("uv", &uv)],
        &[("src/pkg/thing.py", "def x_a(a, b):\n    return a > b\n")],
    );
    assert!(!nunki::mutants::completed(&said), "{said}\n{why}");
    assert_ne!(code, Some(0), "{why}");
    assert!(
        why.contains("cannot read: '    pkg.thing.x_a mutant 2: survived'"),
        "{why}"
    );
}

/// Python: mutmut tests only the touched files' mutants, through one pattern
/// per touched source, spelt as mutmut names a mutant (measured on 3.8.0):
/// the dotted path without a leading `src.` or a trailing `.__init__`, then
/// `x*`, which takes every function and method. A test is no source, a path
/// written `./` is the same file, and what is not Python is left out.
#[cfg(unix)]
#[test]
fn the_python_campaign_tests_only_the_touched_files_mutants() {
    if !present(
        "python3",
        "the_python_campaign_tests_only_the_touched_files_mutants",
    ) {
        return;
    }
    let uv = python_uv(
        r#"#!/bin/sh
case "$*" in
  *"mutmut run"*) echo "asked: $*" >&2 ;;
esac
exit 0
"#,
    );
    let (said, why, status) = campaign_in(
        "python",
        "src/pkg/thing.py src/pkg/__init__.py lib/tool.py tests/test_thing.py \
         src/pkg/sub/__init__.py __init__.py ./src/pkg/other.py README.md",
        &[("uv", &uv)],
        &[],
    );
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(
        asked(&why),
        "run --frozen --no-sync mutmut run pkg.thing.x* pkg.x* lib.tool.x* pkg.sub.x* \
         __init__.x* pkg.other.x*"
    );
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
}

/// Python: patterns that match no mutant are a branch with nothing mutable,
/// not a campaign that could not run. mutmut refuses them, status 1
/// (measured on 3.8.0), when no touched file holds a mutant — a module of
/// constants, a script outside `source_paths` — and the campaign tells that
/// from a real failure by what mutmut left: its stats, written once every
/// file is generated, and no touched file's record naming a mutant.
#[cfg(unix)]
#[test]
fn a_python_campaign_whose_touched_files_hold_no_mutant_says_it_finished() {
    if !present(
        "python3",
        "a_python_campaign_whose_touched_files_hold_no_mutant_says_it_finished",
    ) {
        return;
    }
    let uv = |left: &str| {
        python_uv(&format!(
            "#!/bin/sh\ncase \"$*\" in\n  *\"mutmut run\"*)\n    mkdir -p mutants\n    {left}\n    \
             echo 'AssertionError: Filtered for specific mutants, but nothing matches' >&2\n    \
             exit 1\n    ;;\nesac\nexit 0\n"
        ))
    };
    let run = |left: &str| {
        campaign_in(
            "python",
            "src/pkg/consts.py scripts/tool.py",
            &[("uv", &uv(left))],
            &[],
        )
    };
    let stats = "touch mutants/mutmut-stats.json";

    // A module of constants leaves a record naming no mutant; a script
    // outside `source_paths` leaves none at all.
    for left in [
        format!("{stats} && {}", record("src/pkg/consts.py", &[])),
        stats.to_string(),
    ] {
        let (said, why, code) = run(&left);
        assert_eq!(code, Some(0), "{left}: {why}");
        assert_eq!(
            said.lines().last(),
            Some(r#"{"campaign":"done","tried":0,"found":0,"by_file":true}"#),
            "{left}: {said}\n{why}"
        );
    }

    // Anything else could not run: no stats, as when the run died before
    // every file was generated; a touched file's record naming a mutant; and
    // a record that cannot be read.
    for left in [
        record("src/pkg/consts.py", &[]),
        format!(
            "{stats} && {}",
            record("src/pkg/consts.py", &["pkg.consts.x_a__mutmut_1"])
        ),
        format!(
            "{stats} && mkdir -p mutants/src/pkg && echo nonsense > mutants/src/pkg/consts.py.meta"
        ),
    ] {
        let (said, why, code) = run(&left);
        assert!(!nunki::mutants::completed(&said), "{left}: {said}\n{why}");
        assert_ne!(code, Some(0), "{left}: {why}");
        assert!(why.contains("the campaign could not run"), "{left}: {why}");
    }
}

/// Python: only the touched files' survivors are shown. After a filtered run
/// `mutmut results` lists every other file's mutant too, `not checked` — a
/// project of 13,733 mutants had 12,091 of them — and showing each, one
/// process at a time, would spend the campaign's deadline on files nobody
/// touched.
#[cfg(unix)]
#[test]
fn the_python_campaign_shows_only_the_touched_files_survivors() {
    if !present(
        "python3",
        "the_python_campaign_shows_only_the_touched_files_survivors",
    ) {
        return;
    }
    let uv = python_uv(r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    RECORD
    ;;
  *"mutmut results"*)
    printf '    pkg.other.x_b__mutmut_1: not checked\n    pkg.thing.x_a__mutmut_1: survived\n'
    ;;
  *"mutmut show pkg.thing.x_a__mutmut_1"*)
    printf -- '--- src/pkg/thing.py\n+++ src/pkg/thing.py\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n-    return a > b\n+    return a >= b\n'
    ;;
  *"mutmut show"*)
    echo "shown: $*" >&2
    printf -- '--- src/pkg/other.py\n+++ src/pkg/other.py\n@@ -1,2 +1,2 @@\n def x_b(n):\n-    return n\n+    return None\n'
    ;;
esac
exit 0
"#)
    .replace(
        "RECORD",
        &record("src/pkg/thing.py", &["pkg.thing.x_a__mutmut_1"]),
    );
    let (said, why, code) = campaign_in(
        "python",
        "src/pkg/thing.py",
        &[("uv", &uv)],
        &[
            ("src/pkg/thing.py", "def x_a(a, b):\n    return a > b\n"),
            ("src/pkg/other.py", "def x_b(n):\n    return n\n"),
        ],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert_eq!(
        spans(&said).into_keys().collect::<Vec<_>>(),
        ["pkg.thing.x_a__mutmut_1"],
        "{said}"
    );
    assert!(
        !why.contains("shown: "),
        "an untouched file's mutant was shown: {why}"
    );
}

/// Python: code in `src/__init__.py` is a module whose own name is
/// `__init__`, and mutmut records its results under a second name, less the
/// `__init__.` (measured on 3.8.0). Both names are read, as they were before
/// the campaign was filtered, and the second is not refused for being no
/// pattern's: refused, such a branch could never finish a campaign. The
/// second is placed by the name it copies, the one mutmut made: whether
/// mutmut can give the diff of the copy was never measured.
#[cfg(unix)]
#[test]
fn a_python_campaign_reads_both_names_mutmut_gives_a_module_called_init() {
    if !present(
        "python3",
        "a_python_campaign_reads_both_names_mutmut_gives_a_module_called_init",
    ) {
        return;
    }
    let uv = python_uv(r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    RECORD
    ;;
  *"mutmut results"*)
    printf '    __init__.x_top__mutmut_1: not checked\n    x_top__mutmut_1: no tests\n'
    ;;
  *"mutmut show __init__.x_top__mutmut_1"*)
    printf -- '--- src/__init__.py\n+++ src/__init__.py\n@@ -1,2 +1,2 @@\n def top(a):\n-    return a + 1\n+    return a - 1\n'
    ;;
  *"mutmut show"*)
    echo "no diff for $*" >&2
    exit 1
    ;;
esac
exit 0
"#)
    .replace(
        "RECORD",
        &record(
            "src/__init__.py",
            &["__init__.x_top__mutmut_1", "x_top__mutmut_1"],
        ),
    );
    let (said, why, code) = campaign_in(
        "python",
        "src/__init__.py",
        &[("uv", &uv)],
        &[("src/__init__.py", "def top(a):\n    return a + 1\n")],
    );
    assert_eq!(code, Some(0), "{said}\n{why}");
    assert_eq!(
        spans(&said).into_keys().collect::<Vec<_>>(),
        ["__init__.x_top__mutmut_1", "x_top__mutmut_1"],
        "{said}"
    );
}

/// Python: a touched file's mutant that no pattern takes was never tested,
/// and the campaign says so rather than report it `not checked`: the coder
/// would be asked to answer for a mutant nothing ran. And a survivor whose
/// diff names another file than the record it was read from is refused, not
/// dropped: dropped, it would be a touched file's survivor gone.
#[cfg(unix)]
#[test]
fn a_python_campaign_refuses_a_touched_mutant_it_cannot_account_for() {
    if !present(
        "python3",
        "a_python_campaign_refuses_a_touched_mutant_it_cannot_account_for",
    ) {
        return;
    }
    let uv = |name: &str, file: &str| {
        python_uv(r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    RECORD
    ;;
  *"mutmut results"*)
    printf '    NAME: not checked\n'
    ;;
  *"mutmut show"*)
    printf -- '--- FILE\n+++ FILE\n@@ -1,2 +1,2 @@\n def x_a(a, b):\n-    return a > b\n+    return a >= b\n'
    ;;
esac
exit 0
"#)
        .replace("RECORD", &record("src/pkg/thing.py", &[name]))
        .replace("NAME", name)
        .replace("FILE", file)
    };
    let thing = "def x_a(a, b):\n    return a > b\n";
    for (name, file, why_not) in [
        (
            "elsewhere.x_a__mutmut_1",
            "src/pkg/thing.py",
            "so it was never tested",
        ),
        (
            "pkg.thing.x_a__mutmut_1",
            "src/pkg/other.py",
            "named src/pkg/other.py, and its record is src/pkg/thing.py's",
        ),
    ] {
        let (said, why, code) = campaign_in(
            "python",
            "src/pkg/thing.py",
            &[("uv", &uv(name, file))],
            &[("src/pkg/thing.py", thing), ("src/pkg/other.py", thing)],
        );
        assert!(!nunki::mutants::completed(&said), "{name}: {said}\n{why}");
        assert_ne!(code, Some(0), "{name}: {why}");
        assert!(why.contains(why_not), "{name}: {why}");
    }
}

/// Next.js: the span is the report's `location.end.line` when it is a whole
/// number from 1 up, and 0 — unknown — when it is anything else, as the
/// Rust template does with what jq reads. And the id carries the span only
/// from a location whole numbers give in full: from any other, it says
/// where the code starts, and names a mutant no name can run again.
#[cfg(unix)]
#[test]
fn the_next_campaign_carries_each_survivors_span_and_sanitises_it() {
    if !present(
        "node",
        "the_next_campaign_carries_each_survivors_span_and_sanitises_it",
    ) {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    mkdir -p reports/mutation
    printf '%s' '{"files":{"app/page.ts":{"mutants":[
      {"status":"Survived","mutatorName":"A","replacement":"a","location":{"start":{"line":2,"column":1},"end":{"line":4,"column":2}}},
      {"status":"Survived","mutatorName":"B","replacement":"b","location":{"start":{"line":5,"column":1},"end":{"line":"7","column":2}}},
      {"status":"Survived","mutatorName":"C","replacement":"c","location":{"start":{"line":6,"column":1},"end":{"line":6.5,"column":2}}},
      {"status":"Survived","mutatorName":"D","replacement":"d","location":{"start":{"line":7,"column":1},"end":{"line":-1,"column":2}}},
      {"status":"Survived","mutatorName":"E","replacement":"e","location":{"start":{"line":8,"column":1}}}]}}}' > reports/mutation/mutation.json
    ;;
esac
exit 0
"#;
    let (said, why, _) = campaign_in("next", "app/page.ts", &[("pnpm", pnpm)], &[PAGE]);
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    let ends: Vec<Option<u32>> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|s| s.end_line)
        .collect();
    assert_eq!(
        ends,
        vec![Some(4), Some(0), Some(0), Some(0), Some(0)],
        "{said}"
    );
    let ids: Vec<String> = nunki::mutants::parse(&said)
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(
        ids,
        [
            "app/page.ts:2:1-4:2:A:a",
            "app/page.ts:5:1:B:b",
            "app/page.ts:6:1:C:c",
            "app/page.ts:7:1:D:d",
            "app/page.ts:8:1:E:e"
        ],
        "{said}"
    );
}

// ---------------------------------------------------------------------------
// A campaign leaves the build cache as it found it (SPEC 4.4, gate 7): what
// its mutants built is removed however it ends, and so are the copies the
// tool builds in above one job.
// ---------------------------------------------------------------------------

/// A stand-in `cargo mutants` that builds like one: it adds "mutant
/// artefacts" to the cache — in `deps`, in a fresh incremental session, in a
/// fingerprint of its own, and over the crate's own library, whose name a
/// mutant shares with the baseline — a new name hard-linked to an old file,
/// as rustc relinks unchanged units, and a copy under `$TMPDIR` above one
/// job. Then it ends the way `STUB_END` says.
#[cfg(unix)]
const CARGO_THAT_BUILDS: &str = r#"#!/bin/sh
out=""
jobs=""
while [ $# -gt 0 ]; do
  if [ "$1" = --output ]; then out=$2; fi
  if [ "$1" = --jobs ]; then jobs=$2; fi
  shift
done
mkdir -p target/debug/deps target/debug/incremental/crate-1/s-new target/debug/.fingerprint/crate-new
echo mutant > target/debug/deps/crate-mutant.rcgu.o
echo mutant > target/debug/deps/libcrate-0001.rlib
echo mutant > target/debug/incremental/crate-1/s-new/a.o
echo mutant > target/debug/.fingerprint/crate-new/lib-crate
# What a real rebuild leaves most of: an unchanged unit hard-linked under a
# new name, which keeps the old file's time.
ln target/debug/deps/libdep-1.rlib target/debug/deps/dep-relinked.rcgu.dwo
if [ -n "$jobs" ]; then
  mkdir -p "$TMPDIR/cargo-mutants-tree-x/target"
  echo copy > "$TMPDIR/cargo-mutants-tree-x/target/big"
fi
o="$out/mutants.out"
case "$STUB_END" in
  caught) echo 'CaughtMutant|src/lib.rs|1|1|src/lib.rs:1:1: replace a' | mutants-out "$o"; exit 0 ;;
  missed) echo 'MissedMutant|src/lib.rs|1|1|src/lib.rs:1:1: replace a' | mutants-out "$o"; exit 2 ;;
  baseline) echo '-|src/lib.rs|1|1|src/lib.rs:1:1: replace a' | mutants-out "$o"; exit 4 ;;
  crash) exit 1 ;;
  stopped) kill -TERM "$PPID"; exec sleep 30 ;;
esac
"#;

/// Every file under `dir`, relative to it, with its content, and every
/// directory, the way a test compares a cache before and after.
#[cfg(unix)]
fn cache_of(dir: &Path) -> std::collections::BTreeMap<String, Option<String>> {
    fn walk(root: &Path, at: &Path, into: &mut std::collections::BTreeMap<String, Option<String>>) {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            let name = path.strip_prefix(root).unwrap().display().to_string();
            if path.is_dir() {
                into.insert(format!("{name}/"), None);
                walk(root, &path, into);
            } else {
                into.insert(
                    name,
                    Some(std::fs::read_to_string(&path).unwrap_or_default()),
                );
            }
        }
    }
    let mut into = std::collections::BTreeMap::new();
    if dir.is_dir() {
        walk(dir, dir, &mut into);
    }
    into
}

/// Write `body` at `path` with a modification time `minutes` ago.
#[cfg(unix)]
fn aged(path: &Path, body: &str, minutes: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(60 * minutes);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(then)
        .unwrap();
}

/// The Rust campaign, run against [`CARGO_THAT_BUILDS`] in a tree whose
/// cache was built an hour ago — and which an earlier campaign, killed
/// outright, left with its file list, a mutant's artefact, its answer and a
/// copy. Each way a campaign ends, at one job and at three: afterwards the
/// cache holds what was built before the campaign and nothing else; only the
/// crate's own library, which a mutant overwrote under the same name, is
/// gone, to be rebuilt once. The campaign's own output stays.
#[cfg(unix)]
#[test]
fn a_rust_campaign_leaves_the_build_cache_as_it_found_it_however_it_ends() {
    for jobs in ["1", "3"] {
        for end in ["caught", "missed", "baseline", "crash", "stopped"] {
            let (dir, root, nunki) = fresh();
            init(&root, &nunki, &["rust".to_string()]).unwrap();
            let script = home(&root).join("stacks/rust/mutation.sh");
            let tree = dir.path().join("tree");
            let target = tree.join("target");
            aged(&tree.join("src/lib.rs"), "pub fn a() {}\n", 90);
            aged(&target.join("debug/deps/libdep-1.rlib"), "dep", 60);
            aged(&target.join("debug/deps/libcrate-0001.rlib"), "crate", 60);
            aged(&target.join("debug/.fingerprint/dep-1/lib-dep"), "fp", 60);
            aged(&target.join("release/keep"), "release", 60);
            let built = cache_of(&target);
            // What a campaign killed outright left behind: the list it
            // recorded, a mutant's artefact, an answer and a copy.
            // An earlier campaign's answer, there before it: on its list.
            aged(
                &target.join("mutants-earlier/mutants.out/missed.txt"),
                "x",
                50,
            );
            let mut listed: Vec<String> = built
                .iter()
                .filter(|(_, body)| body.is_some())
                .map(|(name, _)| format!("target/{name}\n"))
                .collect();
            listed.push("target/mutants-earlier/mutants.out/missed.txt\n".to_string());
            listed.sort();
            aged(&target.join("nunki-campaign.list"), &listed.concat(), 30);
            aged(&target.join("debug/deps/killed-mutant.o"), "mutant", 20);

            let path = stubs(
                &dir.path().join("stub-bin"),
                &[("cargo", CARGO_THAT_BUILDS)],
            );
            // Where copies would go if the script did not say: the
            // system's temporary directory, which nothing cleans.
            let system_tmp = dir.path().join("system-tmp");
            aged(
                &system_tmp.join("nunki-campaign-copies/cargo-mutants-tree-y/big"),
                "copy",
                20,
            );
            let started = std::time::Instant::now();
            let out = sh()
                .arg(&script)
                .arg("abc123")
                .arg("src/lib.rs")
                .env("PATH", path)
                .env("STUB_END", end)
                .env(nunki::mutants::JOBS_ENV, jobs)
                .env("TMPDIR", &system_tmp)
                .current_dir(&tree)
                .output()
                .expect("sh runs the campaign");
            let took = started.elapsed();
            let said = String::from_utf8_lossy(&out.stdout);
            let why = String::from_utf8_lossy(&out.stderr);
            let case = format!("{end} at {jobs} job(s)");

            match end {
                "caught" | "missed" => {
                    assert!(nunki::mutants::completed(&said), "{case}: {said}\n{why}");
                    assert_eq!(
                        nunki::mutants::parse(&said).len(),
                        usize::from(end == "missed"),
                        "{case}: {said}"
                    );
                }
                _ => assert!(!nunki::mutants::completed(&said), "{case}: {said}\n{why}"),
            }
            if end == "stopped" {
                assert_eq!(out.status.code(), Some(143), "{case}: {why}");
                // At once, and not when the tool happens to finish: the
                // stand-in would have run on for thirty seconds.
                assert!(
                    took < std::time::Duration::from_secs(20),
                    "{case}: the stop waited for the tool ({took:?})"
                );
            }
            assert!(
                cache_of(&system_tmp).is_empty(),
                "{case}: a copy was left behind: {:?}",
                cache_of(&system_tmp)
            );

            let mut left = cache_of(&target);
            let own: Vec<String> = left
                .keys()
                .filter(|k| k.starts_with("mutants-abc123/"))
                .cloned()
                .collect();
            if end != "crash" && end != "stopped" {
                assert!(
                    own.iter().any(|k| k.ends_with("mutants.json")),
                    "{case}: the campaign's own output went: {own:?}"
                );
            }
            for k in own {
                left.remove(&k);
            }
            let mut expected = built.clone();
            expected.remove("debug/deps/libcrate-0001.rlib");
            assert_eq!(left, expected, "{case}: the cache is not as it was\n{why}");
        }
    }
}

/// A `sleep` that does not wait, so a sweep every thirty seconds runs at
/// once; the stand-ins below wait with `/bin/sleep`.
#[cfg(unix)]
const SLEEP_AT_ONCE: &str = "#!/bin/sh\nexec /bin/sleep 0.05\n";

/// A `df -Pk` whose free space is the number of KiB in the file `$DF_FREE`,
/// or plenty without one.
#[cfg(unix)]
const DF_FROM_FILE: &str = r#"#!/bin/sh
kib=$(cat "$DF_FREE" 2>/dev/null || echo 99999999)
echo 'Filesystem 1024-blocks Used Available Capacity Mounted on'
echo "/dev/stub 100000000 1 $kib 1% /"
"#;

/// A stand-in `cargo mutants` that writes what a mutant's build leaves in
/// `deps` — a new `.dwo`, an old one hard-linked under a new name, one
/// linked from rustc's incremental session — an object, and a `.dwo` in the
/// incremental working directory; then lets the sweep run, and writes to
/// `$SWEPT` what it saw. With `$SETTLED` at `yes`, the three in `deps` must
/// go and nothing else; otherwise, nothing must go. Above one job, the same
/// in a copy under `$TMPDIR`.
#[cfg(unix)]
const CARGO_THAT_WAITS_FOR_THE_SWEEP: &str = r#"#!/bin/sh
out=""
jobs=""
while [ $# -gt 0 ]; do
  if [ "$1" = --output ]; then out=$2; fi
  if [ "$1" = --jobs ]; then jobs=$2; fi
  shift
done
d=target/debug/deps
inc=target/debug/incremental/crate-1/s-new-working
mkdir -p "$inc"
echo mutant > "$d/crate-mutant.rcgu.dwo"
ln "$d/old.rcgu.dwo" "$d/old-relinked.rcgu.dwo"
echo mutant > "$d/crate-mutant.rcgu.o"
echo mutant > "$inc/unit.dwo"
ln "$inc/unit.dwo" "$d/crate-session.rcgu.dwo"
gone="$d/crate-mutant.rcgu.dwo $d/old-relinked.rcgu.dwo $d/crate-session.rcgu.dwo"
stays="$d/old.rcgu.dwo $d/crate-mutant.rcgu.o $inc/unit.dwo"
if [ -n "$jobs" ]; then
  c="$TMPDIR/cargo-mutants-tree-x/target/debug/deps"
  mkdir -p "$c"
  echo copy > "$c/copy.rcgu.dwo"
  echo copy > "$c/copy.rcgu.o"
  gone="$gone $c/copy.rcgu.dwo"
  stays="$stays $c/copy.rcgu.o"
fi
if [ "$SETTLED" = yes ]; then
  i=0
  while [ $i -lt 200 ]; do
    left=""
    for f in $gone; do [ -e "$f" ] && left="$left $f"; done
    [ -z "$left" ] && break
    /bin/sleep 0.05
    i=$((i + 1))
  done
  must_go=$gone
else
  /bin/sleep 1
  must_go=""
  stays="$stays $gone"
fi
{
  for f in $must_go; do [ -e "$f" ] && echo "kept $f"; done
  for f in $stays; do [ -e "$f" ] || echo "swept $f"; done
} > "$SWEPT"
echo 'CaughtMutant|src/lib.rs|1|1|src/lib.rs:1:1: replace a' | mutants-out "$out/mutants.out"
exit 0
"#;

/// Every process on this machine, as `<pid> <command line>`.
///
/// From `/proc` where there is one: the battery runs in nunki's own Rust
/// image, which carries no procps, so `ps` is not there to ask, and a test
/// that needs it fails there for a reason that is not its subject. From `ps`
/// elsewhere — macOS has no `/proc` and always has `ps`.
#[cfg(unix)]
fn processes() -> Vec<String> {
    let proc = Path::new("/proc");
    if proc.join("self/cmdline").is_file() {
        let Ok(entries) = std::fs::read_dir(proc) else {
            return Vec::new();
        };
        return entries
            .flatten()
            .filter_map(|e| {
                let pid: u32 = e.file_name().to_str()?.parse().ok()?;
                // Gone between the listing and the read: nothing to report.
                let raw = std::fs::read(e.path().join("cmdline")).ok()?;
                let line = String::from_utf8_lossy(&raw).replace('\0', " ");
                Some(format!("{pid} {}", line.trim_end()))
            })
            .collect();
    }
    let ps = std::process::Command::new("ps")
        .args(["-A", "-o", "pid=,command="])
        .output()
        .expect("a machine without /proc has ps");
    String::from_utf8_lossy(&ps.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .collect()
}

/// While the tool runs, a `.dwo` in `target/debug/deps` that a mutant wrote
/// goes once no build has touched its file for the settling time — a new
/// name, an old file linked under one, one linked from the session. Nothing
/// else goes: not a `.dwo` that was there before the campaign, not an
/// object, not a `.dwo` in rustc's incremental directories. Within the
/// settling time, nothing goes: a build in progress reads them. Above one
/// job, the same in the copies. The campaign completes, and the cache is
/// left as it was.
///
/// The settling time is ten minutes, and a file's status time cannot be set
/// back: so the script's copy here is given none, to see what goes, and
/// keeps its ten minutes to see what stays.
#[cfg(unix)]
#[test]
fn a_rust_campaign_sweeps_the_debug_files_its_mutants_write_while_it_runs() {
    for settled in [true, false] {
        for jobs in ["1", "3"] {
            let (dir, root, nunki) = fresh();
            init(&root, &nunki, &["rust".to_string()]).unwrap();
            let script = home(&root).join("stacks/rust/mutation.sh");
            if settled {
                let body = std::fs::read_to_string(&script).unwrap();
                assert!(body.contains("\nsettle_minutes=10\n"), "{body}");
                std::fs::write(
                    &script,
                    body.replace("\nsettle_minutes=10\n", "\nsettle_minutes=0\n"),
                )
                .unwrap();
            }
            let tree = dir.path().join("tree");
            let target = tree.join("target");
            aged(&tree.join("src/lib.rs"), "pub fn a() {}\n", 90);
            aged(&target.join("debug/deps/old.rcgu.dwo"), "old", 60);
            aged(&target.join("debug/deps/libdep-1.rlib"), "dep", 60);
            let built = cache_of(&target);
            let path = stubs(
                &dir.path().join("stub-bin"),
                &[
                    ("cargo", CARGO_THAT_WAITS_FOR_THE_SWEEP),
                    ("sleep", SLEEP_AT_ONCE),
                    ("df", DF_FROM_FILE),
                ],
            );
            let swept = dir.path().join("swept");
            let tmp = dir.path().join("tmp");
            std::fs::create_dir_all(&tmp).unwrap();
            // Into files, not pipes: a sweep that outlived the script would
            // hold a pipe open, and the test would hang instead of failing.
            let (stdout, stderr) = (dir.path().join("stdout"), dir.path().join("stderr"));
            sh().arg(&script)
                .arg("abc123")
                .arg("src/lib.rs")
                .env("PATH", path)
                .env("SWEPT", &swept)
                .env("SETTLED", if settled { "yes" } else { "no" })
                .env("TMPDIR", &tmp)
                .env(nunki::mutants::JOBS_ENV, jobs)
                .current_dir(&tree)
                .stdout(std::fs::File::create(&stdout).unwrap())
                .stderr(std::fs::File::create(&stderr).unwrap())
                .status()
                .expect("sh runs the campaign");
            // The sweep ends with the campaign: nothing still runs this
            // script, which `nunki` would otherwise find still in flight.
            // Whatever does is killed before the test says so.
            let script_at = script.display().to_string();
            let outlived: Vec<String> = processes()
                .into_iter()
                .filter(|l| l.contains(&script_at))
                .collect();
            for line in &outlived {
                if let Some(pid) = line.split_whitespace().next().and_then(|p| p.parse().ok()) {
                    // SAFETY: a signal sent to a pid this test read; nothing
                    // in this process is touched.
                    unsafe { libc::kill(pid, libc::SIGTERM) };
                }
            }
            let said = std::fs::read_to_string(&stdout).unwrap();
            let why = std::fs::read_to_string(&stderr).unwrap();
            let case = format!("settled {settled}, at {jobs} job(s)");
            assert!(
                outlived.is_empty(),
                "{case}: the sweep outlived the campaign: {outlived:?}"
            );
            assert!(nunki::mutants::completed(&said), "{case}: {said}\n{why}");
            let seen = std::fs::read_to_string(&swept).expect("the stand-in ran");
            assert_eq!(seen, "", "{case}: {seen}\n{why}");
            let mut left = cache_of(&target);
            left.retain(|k, _| !k.starts_with("mutants-abc123/"));
            assert_eq!(left, built, "{case}: the cache is not as it was\n{why}");
        }
    }
}

/// A stand-in `cargo mutants` that runs on for thirty seconds, and first
/// writes `$DF_LOW` into `$DF_FREE`, when set: the disk filling while it
/// runs. It says in `$RAN` that it ran.
#[cfg(unix)]
const CARGO_THAT_FILLS_THE_DISK: &str = r#"#!/bin/sh
echo ran > "$RAN"
if [ -n "${DF_LOW:-}" ]; then echo "$DF_LOW" > "$DF_FREE"; fi
exec /bin/sleep 30
"#;

/// The disk is watched. With less than the floor left before the tool
/// starts, the campaign does not start; once the space left falls below it
/// while the tool runs, the tool is stopped at once. Either way the campaign
/// measured nothing, and says why, with the space left and the floor. And a
/// space left that cannot be read is said, and the campaign runs.
#[cfg(unix)]
#[test]
fn a_rust_campaign_stops_before_its_disk_fills_and_says_so() {
    let run = |free_kib: &str, low: Option<&str>| {
        let (dir, root, nunki) = fresh();
        init(&root, &nunki, &["rust".to_string()]).unwrap();
        let script = home(&root).join("stacks/rust/mutation.sh");
        let tree = dir.path().join("tree");
        aged(&tree.join("src/lib.rs"), "pub fn a() {}\n", 90);
        let free = dir.path().join("free");
        std::fs::write(&free, free_kib).unwrap();
        let ran = dir.path().join("ran");
        let path = stubs(
            &dir.path().join("stub-bin"),
            &[
                ("cargo", CARGO_THAT_FILLS_THE_DISK),
                ("sleep", SLEEP_AT_ONCE),
                ("df", DF_FROM_FILE),
            ],
        );
        let mut command = sh();
        command
            .arg(&script)
            .arg("abc123")
            .arg("src/lib.rs")
            .env("PATH", path)
            .env("DF_FREE", &free)
            .env("RAN", &ran)
            .current_dir(&tree);
        if let Some(low) = low {
            command.env("DF_LOW", low);
        }
        let started = std::time::Instant::now();
        let out = command.output().expect("sh runs the campaign");
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            ran.exists(),
            started.elapsed(),
            tree.join("target/nunki-campaign.full").exists(),
        )
    };

    // 1 MiB left: the floor is 2,048 MiB, and the tool never starts.
    let (status, said, why, ran, _, marker) = run("1024", None);
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(!ran, "the tool started on a full disk: {why}");
    assert!(
        why.contains(
            "has 1 MiB left, below the campaign's floor of 2048 MiB, so the campaign did not start"
        ),
        "{why}"
    );
    assert!(!marker, "{why}");

    // Plenty at the start, 1 MiB once the tool runs: stopped at once, not
    // after the stand-in's thirty seconds.
    let (status, said, why, ran, took, marker) = run("99999999", Some("1024"));
    assert_eq!(status, Some(1), "{why}");
    assert!(ran, "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        took < std::time::Duration::from_secs(20),
        "the tool ran on past the floor ({took:?}): {why}"
    );
    assert!(
        why.contains(
            "had 1 MiB left, below the campaign's floor of 2048 MiB, so the tool was stopped"
        ),
        "{why}"
    );
    assert!(!marker, "the floor's marker was left in the cache: {why}");

    // A space left that cannot be read: said, and the tool runs. The
    // stand-in then runs its thirty seconds, so it is stopped as `nunki`
    // stops a campaign past its deadline — not waited for here.
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let script = home(&root).join("stacks/rust/mutation.sh");
    let tree = dir.path().join("tree");
    aged(&tree.join("src/lib.rs"), "pub fn a() {}\n", 90);
    let ran = dir.path().join("ran");
    let path = stubs(
        &dir.path().join("stub-bin"),
        &[
            ("cargo", CARGO_THAT_FILLS_THE_DISK),
            ("df", "#!/bin/sh\necho 'df: cannot read' >&2\nexit 1\n"),
        ],
    );
    let child = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .env("PATH", path)
        .env("RAN", &ran)
        .current_dir(&tree)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("sh runs the campaign");
    let waited = std::time::Instant::now();
    while !ran.exists() && waited.elapsed() < std::time::Duration::from_secs(10) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(
        ran.exists(),
        "the tool did not start without a free space reading"
    );
    let _ = std::process::Command::new("kill")
        .arg("-TERM")
        .arg(child.id().to_string())
        .status();
    let out = child.wait_with_output().unwrap();
    let why = String::from_utf8_lossy(&out.stderr);
    assert!(
        why.contains(
            "the space left under target/ could not be read, so this campaign is not watched for it"
        ),
        "{why}"
    );
}

/// A stand-in `cargo mutants` that writes one outcome, then exits with
/// `$STUB_STATUS`: a tool that got some way and stopped.
#[cfg(unix)]
const CARGO_THAT_EXITS: &str = r#"#!/bin/sh
out=""
while [ $# -gt 0 ]; do
  if [ "$1" = --output ]; then out=$2; fi
  shift
done
echo 'CaughtMutant|src/lib.rs|1|1|src/lib.rs:1:1: replace a' | mutants-out "$out/mutants.out"
exit "$STUB_STATUS"
"#;

/// A campaign that did not complete names the status the tool gave, and
/// explains only that one: 4 is the baseline failing, and nothing else is.
/// A tool that left no outcomes is named with its status too.
#[cfg(unix)]
#[test]
fn a_failed_rust_campaign_explains_only_the_status_it_got() {
    let failed = |status: &str| {
        let (said, why, code) = campaign_with(
            "rust",
            "src/lib.rs",
            &[("cargo", CARGO_THAT_EXITS)],
            &[("src/lib.rs", "pub fn a() {}\n")],
            &[("STUB_STATUS", status)],
        );
        assert_eq!(code, Some(1), "{why}");
        assert!(!nunki::mutants::completed(&said), "{said}");
        why
    };

    let why = failed("1");
    assert!(
        why.contains("cargo mutants exited 1, so the campaign did not complete"),
        "{why}"
    );
    assert!(!why.contains("unmutated"), "exit 1 explained as 4: {why}");

    let why = failed("4");
    assert!(
        why.contains("cargo mutants exited 4: the tests fail on the unmutated code"),
        "{why}"
    );

    let (_, why, code) = campaign_with(
        "rust",
        "src/lib.rs",
        &[("cargo", CARGO_THAT_BUILDS)],
        &[("src/lib.rs", "pub fn a() {}\n")],
        &[("STUB_END", "crash")],
    );
    assert_eq!(code, Some(1), "{why}");
    assert!(
        why.contains(
            "cargo mutants exited 1 and left no target/mutants-abc123/mutants.out/outcomes.json"
        ),
        "{why}"
    );
}

// ---------------------------------------------------------------------------
// A sample when the whole would not fit the budget (SPEC 4.4, gate 7).
// ---------------------------------------------------------------------------

/// A stand-in `cargo mutants` that lists `$LISTING` — a JSON array, as
/// `--list --json` gives it — filtered by the `-F` it is handed, with `jq`'s
/// own regex, and runs what is left: a mutant whose description holds
/// "missed" survives. Every call is written to `$CALLS`. With
/// `STUB_IGNORE_F` set, its `--list` ignores the filter, as a tool whose
/// syntax read it otherwise would; with `STUB_LIST_FAILS`, `--list` fails.
#[cfg(unix)]
const CARGO_THAT_SAMPLES: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$CALLS"
out=""
re=""
list=0
while [ $# -gt 0 ]; do
  case "$1" in
    --output) out=$2; shift ;;
    -F) re=$2; shift ;;
    --list) list=1 ;;
  esac
  shift
done
if [ "$list" = 1 ] && [ -n "${STUB_LIST_FAILS:-}" ]; then
  echo "error: the stand-in cannot list" >&2
  exit 1
fi
if [ "$list" = 1 ] && [ -n "${STUB_IGNORE_F:-}" ]; then
  re=""
fi
sel=$(jq -c --arg re "$re" '[.[] | select($re == "" or (.name | test($re)))]' "$LISTING")
if [ "$list" = 1 ]; then
  printf '%s\n' "$sel"
  exit 0
fi
printf '%s' "$sel" | jq -r '.[]
  | (if (.name | test("missed")) then "MissedMutant" else "CaughtMutant" end)
    + "|" + .file + "|" + (.span.start.line | tostring)
    + "|" + (.span.end.line | tostring) + "|" + .name' \
  | mutants-out "$out/mutants.out"
if printf '%s' "$sel" | jq -e 'any(.[]; .name | test("missed"))' > /dev/null; then
  exit 2
fi
exit 0
"#;

/// A mutant as `--list --json` gives it, at `line`.
#[cfg(unix)]
fn listed(file: &str, line: u32, description: &str) -> serde_json::Value {
    serde_json::json!({
        "name": format!("{file}:{line}:5: {description}"),
        "file": file,
        "span": {"start": {"line": line, "column": 5}, "end": {"line": line, "column": 9}},
    })
}

/// Forty mutants in two files, with names as the real tool writes them —
/// `<impl …>::`, `->`, `&&`, `vec![…]` — each on its own line, `shift` lines
/// further down.
#[cfg(unix)]
fn forty(shift: u32) -> Vec<serde_json::Value> {
    (0..40)
        .map(|i| {
            let file = if i % 2 == 0 { "src/a.rs" } else { "src/b.rs" };
            let description = match i % 4 {
                0 => format!("replace <impl Spawner for S{i}>::alive -> io::Result<u8> with Ok(0)"),
                1 => format!("replace && with || in f{i}"),
                2 => format!(
                    "replace g{i} -> Vec<&'a J> with vec![Box::leak(Box::new(Default::default()))]"
                ),
                _ => format!("replace h{i} -> u8 with 0, missed"),
            };
            listed(file, 10 + i + shift, &description)
        })
        .collect()
}

/// What a campaign run against [`CARGO_THAT_SAMPLES`] with `listing` and
/// `env` said: its stdout, its stderr, its status and every call it made.
#[cfg(unix)]
fn sampled_campaign(
    listing: &[serde_json::Value],
    env: &[(&str, &str)],
) -> (String, String, Option<i32>, String) {
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let script = home(&root).join("stacks/rust/mutation.sh");
    let tree = dir.path().join("tree");
    std::fs::create_dir_all(tree.join("src")).unwrap();
    std::fs::write(tree.join("src/a.rs"), "pub fn a() {}\n").unwrap();
    let file = dir.path().join("listing.json");
    std::fs::write(&file, serde_json::to_string(listing).unwrap()).unwrap();
    let calls = dir.path().join("calls");
    let path = stubs(
        &dir.path().join("stub-bin"),
        &[("cargo", CARGO_THAT_SAMPLES)],
    );
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/a.rs")
        .env("PATH", path)
        .env("LISTING", &file)
        .env("CALLS", &calls)
        .envs(env.iter().copied())
        .current_dir(&tree)
        .output()
        .expect("sh runs the campaign");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
        std::fs::read_to_string(&calls).unwrap_or_default(),
    )
}

/// The names of the mutants a campaign ran, as its stand-in's run named them.
#[cfg(unix)]
fn ran(said: &str) -> std::collections::BTreeSet<String> {
    let campaign: serde_json::Value = serde_json::from_str(
        said.lines()
            .find(|l| l.contains("\"sampled\""))
            .expect("the campaign says what it ran at"),
    )
    .unwrap();
    assert!(campaign["sampled"].as_u64().is_some(), "{said}");
    said.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("id").and_then(|id| id.as_str()).map(str::to_string))
        .collect()
}

/// The hash the script keys a mutant with, written again here: the key that
/// carries rulings — the file and the description — as one JSON string, its
/// characters folded as `jq` folds them.
#[cfg(unix)]
fn key_hash(file: &str, description: &str) -> u64 {
    serde_json::to_string(&[file, description])
        .unwrap()
        .chars()
        .fold(5381u64, |h, c| (h * 33 + u64::from(c)) % 1_000_003)
}

/// The hash is the same in `jq` as written here, on keys with what a real
/// name holds: what pins it, so that no `jq` version and no edit to the
/// script redraws a sample without a test going red.
#[cfg(unix)]
#[test]
fn the_sample_key_hashes_alike_in_jq_and_here() {
    let keys = [
        (
            "src/a.rs",
            "replace <impl Spawner for S0>::alive -> io::Result<u8> with Ok(0)",
        ),
        ("src/b.rs", "replace && with || in f1"),
        (
            "src/lib.rs",
            "replace g -> Vec<&'a J> with vec![Box::leak(Box::new(Default::default()))]",
        ),
        ("src/with space.rs", "replace \"quoted\" with \\ in x"),
    ];
    for (file, description) in keys {
        let out = std::process::Command::new("jq")
            .args([
                "-n",
                "--arg",
                "f",
                file,
                "--arg",
                "d",
                description,
                "[$f, $d] | tojson | explode | reduce .[] as $c (5381; (. * 33 + $c) % 1000003)",
            ])
            .output()
            .expect("jq runs");
        let jq: u64 = String::from_utf8_lossy(&out.stdout).trim().parse().unwrap();
        assert_eq!(jq, key_hash(file, description), "{file} {description}");
    }
    // And the script's own program is the one written here.
    let (_d, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let script = std::fs::read_to_string(home(&root).join("stacks/rust/mutation.sh")).unwrap();
    assert!(
        script.contains("def hash: explode | reduce .[] as $c (5381; (. * 33 + $c) % 1000003);"),
        "the script hashes otherwise"
    );
    assert!(
        script.contains("| [.file, $description] | tojson;"),
        "the script keys otherwise"
    );
}

/// Given a budget its mutants do not fit, a campaign measures a sample:
/// the fraction the budget allows — forty mutants, 60 s each and one more
/// for the baseline, 600 s: nine fit, so one in five — chosen by the key,
/// and only those reach the tool, through a filter checked first. It says
/// what it ran at, and its tallies are the sample's.
#[cfg(unix)]
#[test]
fn a_rust_campaign_over_its_budget_measures_a_sample_chosen_by_the_key() {
    let listing = forty(0);
    let (said, why, status, calls) =
        sampled_campaign(&listing, &[(nunki::mutants::BUDGET_ENV, "600")]);
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    let expected: std::collections::BTreeSet<String> = listing
        .iter()
        .filter(|m| {
            let name = m["name"].as_str().unwrap();
            let file = m["file"].as_str().unwrap();
            let description = name.splitn(4, ':').nth(3).unwrap().trim_start();
            key_hash(file, description).is_multiple_of(5)
        })
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    assert!(!expected.is_empty() && expected.len() < 40, "{expected:?}");
    let line = said.lines().find(|l| l.contains("\"sampled\"")).unwrap();
    let line: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(line["sampled"], 5, "{said}");
    assert_eq!(line["listed"], 40, "{said}");
    assert_eq!(line["paced"], 60, "{said}");
    let tried = nunki::mutants::tried(&said).unwrap() as usize;
    assert_eq!(tried, expected.len(), "{said}");
    // The survivors are the sample's, and only the sample's.
    let survivors: std::collections::BTreeSet<String> = ran(&said);
    assert!(
        survivors.iter().all(|s| expected.contains(s)),
        "{survivors:?}"
    );
    // Listed, checked with the filter, then run with it.
    let calls: Vec<&str> = calls.lines().collect();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert!(
        calls[0].contains("--list") && !calls[0].contains("-F"),
        "{calls:?}"
    );
    assert!(
        calls[1].contains("--list") && calls[1].contains("-F"),
        "{calls:?}"
    );
    assert!(
        !calls[2].contains("--list") && calls[2].contains("-F"),
        "{calls:?}"
    );
}

/// The sample is the same from one return to the next: every line moved
/// and a mutant added in another file, at the chain's fraction, keep every
/// mutant that was in it, and add the new one or not by its own key.
#[cfg(unix)]
#[test]
fn a_sample_keeps_its_mutants_when_lines_move_and_others_are_added() {
    let names = |said: &str| -> std::collections::BTreeSet<String> {
        said.lines()
            .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .filter_map(|v| v.get("id").and_then(|id| id.as_str()).map(str::to_string))
            .collect()
    };
    // Every mutant survives here, so the survivors are the sample.
    let all_missed = |list: Vec<serde_json::Value>| -> Vec<serde_json::Value> {
        list.into_iter()
            .map(|mut m| {
                let name = format!("{}, missed", m["name"].as_str().unwrap());
                m["name"] = serde_json::Value::String(name);
                m
            })
            .collect()
    };
    let key = |name: &str| {
        let mut parts = name.splitn(4, ':');
        let file = parts.next().unwrap().to_string();
        (file, parts.nth(2).unwrap().trim_start().to_string())
    };
    let before = all_missed(forty(0));
    let (said, why, _, _) = sampled_campaign(&before, &[(nunki::mutants::SAMPLE_ENV, "4")]);
    let first: std::collections::BTreeSet<_> = names(&said).iter().map(|n| key(n)).collect();
    assert!(!first.is_empty(), "{said}\n{why}");

    let mut after = all_missed(forty(7));
    after.push(listed(
        "src/c.rs",
        3,
        "replace added -> bool with true, missed",
    ));
    let (said, why, _, _) = sampled_campaign(&after, &[(nunki::mutants::SAMPLE_ENV, "4")]);
    let second: std::collections::BTreeSet<_> = names(&said).iter().map(|n| key(n)).collect();
    let added = (
        "src/c.rs".to_string(),
        "replace added -> bool with true, missed".to_string(),
    );
    let mut without_added = second.clone();
    without_added.remove(&added);
    assert_eq!(
        without_added, first,
        "the sample moved with the lines\n{why}"
    );
    assert_eq!(
        second.contains(&added),
        key_hash(&added.0, &added.1).is_multiple_of(4),
        "the added mutant is in the sample by its own key"
    );
}

/// The selection fails closed. A listing that fails, a filter whose
/// listing names other mutants than the ones chosen, and a sample that holds
/// none of the mutants the scope reaches are campaigns that measured
/// nothing, and say why — never a run of the whole.
#[cfg(unix)]
#[test]
fn a_sample_that_cannot_be_trusted_is_a_campaign_that_measured_nothing() {
    let listing = forty(0);
    let (said, why, status, calls) = sampled_campaign(
        &listing,
        &[
            (nunki::mutants::BUDGET_ENV, "660"),
            ("STUB_LIST_FAILS", "1"),
        ],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("could not list this campaign's mutants"),
        "{why}"
    );
    assert_eq!(
        calls.lines().count(),
        1,
        "the tool ran after a failed listing: {calls}"
    );

    let (said, why, status, calls) = sampled_campaign(
        &listing,
        &[(nunki::mutants::BUDGET_ENV, "660"), ("STUB_IGNORE_F", "1")],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(why.contains("did not select the"), "{why}");
    assert_eq!(
        calls.lines().count(),
        2,
        "the tool ran on an unchecked filter: {calls}"
    );

    // Two mutants whose keys both hash off the fraction: the sample is empty.
    let mut off = Vec::new();
    let mut i = 0;
    while off.len() < 2 {
        let description = format!("replace k{i} -> u8 with 1");
        if !key_hash("src/a.rs", &description).is_multiple_of(2) {
            off.push(listed("src/a.rs", 10 + i, &description));
        }
        i += 1;
    }
    // Drawn from the budget — two mutants, one fits in 120 s at 60 s a
    // mutant, so 1/2: an empty draw at a fraction nobody handed measured
    // nothing.
    let (said, why, status, calls) = sampled_campaign(&off, &[(nunki::mutants::BUDGET_ENV, "120")]);
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("a sample of 1/2 of the 2 mutants this campaign reaches holds none of them"),
        "{why}"
    );
    assert_eq!(calls.lines().count(), 1, "{calls}");

    let (_, why, status, _) = sampled_campaign(&listing, &[(nunki::mutants::BUDGET_ENV, "ten")]);
    assert_eq!(status, Some(1), "{why}");
    assert!(
        why.contains("whole numbers of at least 1, and 'ten' is not"),
        "{why}"
    );
}

/// Given neither a budget nor a fraction, as by an older `nunki`, the
/// campaign runs whole and unlisted, as it always has, and says no sample.
/// Within the budget, it runs whole too, and says so.
#[cfg(unix)]
#[test]
fn a_rust_campaign_within_its_budget_or_without_one_runs_whole() {
    let listing = forty(0);
    let (said, why, status, calls) = sampled_campaign(&listing, &[]);
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}");
    assert!(!said.contains("\"sampled\""), "{said}");
    assert_eq!(calls.lines().count(), 1, "{calls}");
    assert!(!calls.contains("--list"), "{calls}");
    assert_eq!(nunki::mutants::tried(&said), Some(40), "{said}");

    let (said, why, status, calls) =
        sampled_campaign(&listing, &[(nunki::mutants::BUDGET_ENV, "100000")]);
    assert_eq!(status, Some(0), "{why}");
    let line = said.lines().find(|l| l.contains("\"sampled\"")).unwrap();
    let line: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(line["sampled"], 1, "{said}");
    assert_eq!(line["listed"], 40, "{said}");
    assert_eq!(nunki::mutants::tried(&said), Some(40), "{said}");
    assert_eq!(calls.lines().count(), 2, "listed, then run whole: {calls}");
    assert!(!calls.contains("-F"), "{calls}");
}

/// Next.js: the sandbox a killed Stryker left, `.stryker-tmp/`, is cleared
/// before the next run — the one thing Stryker leaves behind that
/// `--cleanTempDir always` cannot remove, since a killed process runs nothing.
#[cfg(unix)]
#[test]
fn a_next_campaign_clears_the_sandbox_a_killed_one_left() {
    if !present(
        "node",
        "a_next_campaign_clears_the_sandbox_a_killed_one_left",
    ) {
        return;
    }
    let pnpm = r#"#!/bin/sh
case "$*" in
  *"stryker run"*)
    if [ -e .stryker-tmp ]; then echo "sandbox still there" >&2; fi
    mkdir -p reports/mutation
    printf '%s' '{"files":{"app/page.ts":{"mutants":[{"status":"Killed"}]}}}' > reports/mutation/mutation.json
    ;;
esac
exit 0
"#;
    let (said, why, status) = campaign_in(
        "next",
        "app/page.ts",
        &[("pnpm", pnpm)],
        &[
            (".stryker-tmp/sandbox-1234/app/page.ts", "a mutant\n"),
            PAGE,
        ],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(!why.contains("sandbox still there"), "{why}");
    assert!(!why.contains(".stryker-tmp"), "the sandbox was left: {why}");
}

/// Python: what mutmut leaves per mutant lives in `mutants/` — the copy of
/// the tree its mutants are written into, with their results — and a killed
/// campaign leaves it all. It is cleared before mutmut runs, not only when
/// the script exits: mutmut would otherwise start from the dead campaign's
/// copy.
#[cfg(unix)]
#[test]
fn a_python_campaign_clears_what_a_killed_one_left_before_it_runs() {
    if !present(
        "python3",
        "a_python_campaign_clears_what_a_killed_one_left_before_it_runs",
    ) {
        return;
    }
    let uv = python_uv(
        r#"#!/bin/sh
case "$*" in
  *"mutmut run"*)
    if [ -e mutants/left-by-the-killed-one.py ]; then echo "old copy still there" >&2; fi
    ;;
esac
exit 0
"#,
    );
    let (said, why, status) = campaign_in(
        "python",
        "src/pkg/thing.py",
        &[("uv", &uv)],
        &[("mutants/left-by-the-killed-one.py", "a mutant\n")],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(!why.contains("old copy still there"), "{why}");
    assert!(!why.contains("\"mutants\""), "mutants/ was left: {why}");
}

/// A file renamed is, for `nunki` and for the Rust campaign alike, a file
/// removed and a file added whole (SPEC 4.4, the chain of campaigns): `nunki`
/// drops the old path's survivors and counts, and the template hands the
/// tool every line of the new one. With git's rename detection in the
/// template, a pure rename gave the tool no hunk, and the survivors were
/// dropped with nothing tried in their place (security round 1).
#[test]
#[cfg(unix)]
fn a_renamed_file_is_dropped_and_mutated_again_whole() {
    let (_dir, root, _nunki) = fresh();
    let home = home(&root);
    init(&root, &home, &["rust".to_string()]).unwrap();
    let script = home
        .join(nunki::project::STACKS_DIR)
        .join("rust")
        .join(nunki::mutants::SCRIPT);
    let (tree, _base) = forked_tree(&root);
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=T", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    // The previous campaign's commit, then a volet that only renames.
    let first = git(&["rev-parse", "HEAD"]);
    git(&["mv", "src/lib.rs", "src/moved.rs"]);
    git(&["commit", "-q", "-m", "volet: a rename"]);

    let asked = root.join("asked.diff");
    let path = stub_cargo(
        &root,
        &format!(
            "#!/bin/sh
while [ $# -gt 0 ]; do
  case \"$1\" in
    --in-diff) cp \"$2\" {asked} ;;
  esac
  shift
done
exit 0
",
            asked = asked.display()
        ),
    );
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .arg("src/lib.rs")
        .arg("src/moved.rs")
        .env("PATH", path)
        .env(nunki::mutants::BASE_ENV, &first)
        .current_dir(&tree)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let handed = std::fs::read_to_string(&asked).expect("the tool was handed a diff");

    // `nunki` reads the rename as the old path removed and the new one
    // added: the old file's survivors and counts are dropped, and the new
    // file is the campaign's to measure.
    let changed = nunki::mutants::changed_between(&tree, &first, "HEAD").unwrap();
    assert!(changed.contains("src/lib.rs"), "{changed:?}");
    assert!(changed.contains("src/moved.rs"), "{changed:?}");
    // And the campaign measures it whole: every line of the file under its
    // new name is in the diff the tool is handed, as added.
    assert!(handed.contains("+++ b/src/moved.rs"), "{handed}");
    let moved = std::fs::read_to_string(tree.join("src/moved.rs")).unwrap();
    for line in moved.lines().filter(|l| !l.is_empty()) {
        assert!(
            handed.contains(&format!("+{line}\n")),
            "{line:?} not mutated:\n{handed}"
        );
    }
}

/// The template names `security_findings`, commented out: left so, the
/// findings a push stands on unfixed are withheld from the Security section
/// `nunki push` writes; uncommented, that section publishes them. An unknown
/// value is refused rather than read as either. The comment says what holds:
/// the section is nunki's, and nothing is cut out of `PR.md`.
#[test]
fn the_nunki_yaml_it_writes_withholds_unfixed_findings_unless_told_to_publish() {
    use nunki::project::SecurityFindings;
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    init(&repo, &home(&repo), &["rust".to_string()]).unwrap();

    let text = std::fs::read_to_string(home(&repo).join("nunki.yaml")).unwrap();
    assert!(text.contains("\n# security_findings: publish\n"), "{text}");
    let comment = text.replace("\n# ", " ");
    assert!(
        comment.contains("What the Security section `nunki push` writes in the pull request says"),
        "{text}"
    );
    assert!(
        comment.contains("The security agent cannot write PR.md"),
        "{text}"
    );
    assert!(!comment.contains("replaces it"), "{text}");
    let commented: nunki::project::Config = nunki::yaml::from_str(&text).unwrap();
    assert_eq!(commented.security_findings, SecurityFindings::Withhold);
    let published: nunki::project::Config =
        nunki::yaml::from_str(&text.replace("\n# security_findings:", "\nsecurity_findings:"))
            .unwrap();
    assert_eq!(published.security_findings, SecurityFindings::Publish);
    let withheld: nunki::project::Config = nunki::yaml::from_str(&text.replace(
        "\n# security_findings: publish",
        "\nsecurity_findings: withhold",
    ))
    .unwrap();
    assert_eq!(withheld.security_findings, SecurityFindings::Withhold);
    assert!(
        nunki::yaml::from_str::<nunki::project::Config>(&text.replace(
            "\n# security_findings: publish",
            "\nsecurity_findings: maybe"
        ),)
        .is_err()
    );
}

/// A bare `nunki init` tops up the stacks the configuration declares. A
/// configuration that exists and cannot be read is not "no stacks": that
/// would examine no fragment and say only "kept".
#[test]
fn init_on_a_configuration_it_cannot_read_says_so_and_examines_nothing() {
    let (_dir, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let config = nunki.join(nunki::project::CONFIG_FILE);
    let text = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, format!("{text}harness: twice\n")).unwrap();
    match init(&root, &nunki, &[]) {
        Err(InitError::UnreadableConfig(path, why)) => {
            assert_eq!(path, config);
            assert!(why.contains("duplicate mapping key"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    // A directory in its place cannot be read either.
    std::fs::remove_file(&config).unwrap();
    std::fs::create_dir(&config).unwrap();
    assert!(matches!(
        init(&root, &nunki, &[]),
        Err(InitError::UnreadableConfig(..))
    ));
}

/// Absent, it declares nothing, as before: a first run is not an error.
#[test]
fn init_without_a_configuration_or_a_stack_is_not_an_error() {
    let (_dir, root, nunki) = fresh();
    assert!(init(&root, &nunki, &[]).is_ok());
}

// ---------------------------------------------------------------------------
// Mutants handed by name (SPEC 4.4, the debt).
// ---------------------------------------------------------------------------

/// A stand-in `cargo mutants` that keeps to its scope as the real one does,
/// measured on 27.1.0: `--in-diff` reaches the names in `$REACHED`, and lists
/// nothing at all — not `[]` — when it reaches none; `--file` reaches the
/// mutants of the files named; and the `-F` filters select **within** that
/// scope, each what it matches, together what any of them matches. It lists
/// `$LISTING`, and runs what is left: a mutant whose name holds "missed"
/// survives. Every call is written to `$CALLS`.
#[cfg(unix)]
const CARGO_THAT_NAMES: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$CALLS"
out=""
list=0
diffed=0
filters="$CALLS.filters"
scope="$CALLS.scope"
: > "$filters"
: > "$scope"
while [ $# -gt 0 ]; do
  case "$1" in
    --output) out=$2; shift ;;
    -F) printf '%s\n' "$2" >> "$filters"; shift ;;
    --file) printf '%s\n' "$2" >> "$scope"; shift ;;
    --in-diff) diffed=1; shift ;;
    --list) list=1 ;;
  esac
  shift
done
files=$(jq -R -s -c 'split("\n") | map(select(. != ""))' < "$scope")
res=$(jq -R -s -c 'split("\n") | map(select(. != ""))' < "$filters")
sel=$(jq -c --argjson files "$files" --argjson res "$res" --argjson diffed "$diffed" \
  --argjson reached "${REACHED:-[]}" '
  [ .[]
    | .name as $n
    | select(if $diffed == 1 then any($reached[]; . == $n)
             elif ($files | length) > 0 then (.file as $f | any($files[]; . == $f))
             else true end)
    | select(($res | length) == 0 or any($res[]; . as $re | $n | test($re))) ]' "$LISTING")
if [ "$diffed" = 1 ] && [ "$(printf '%s' "$sel" | jq 'length')" = 0 ]; then
  echo ' INFO No mutants to filter' >&2
  exit 0
fi
if [ "$list" = 1 ]; then
  printf '%s\n' "$sel"
  exit 0
fi
printf '%s' "$sel" | jq -r '.[]
  | (if (.name | test("missed")) then "MissedMutant" else "CaughtMutant" end)
    + "|" + .file + "|" + (.span.start.line | tostring)
    + "|" + (.span.end.line | tostring) + "|" + .name' \
  | mutants-out "$out/mutants.out"
if printf '%s' "$sel" | jq -e 'any(.[]; .name | test("missed"))' > /dev/null; then
  exit 2
fi
exit 0
"#;

/// What a campaign handed `paths`, from the branch [`forked_tree`] makes and
/// with its fork point, said against [`CARGO_THAT_NAMES`]: its stdout, its
/// stderr, its status and every call it made to the tool.
#[cfg(unix)]
fn named_campaign(
    listing: &[serde_json::Value],
    reached: &[&str],
    paths: &[&str],
    env: &[(&str, &str)],
) -> (String, String, Option<i32>, String) {
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let script = home(&root).join("stacks/rust/mutation.sh");
    let (tree, base) = forked_tree(&root);
    let file = dir.path().join("listing.json");
    std::fs::write(&file, serde_json::to_string(listing).unwrap()).unwrap();
    let calls = dir.path().join("calls");
    let path = stubs(&dir.path().join("stub-bin"), &[("cargo", CARGO_THAT_NAMES)]);
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .args(paths)
        .env("PATH", path)
        .env("LISTING", &file)
        .env("CALLS", &calls)
        .env("REACHED", serde_json::to_string(reached).unwrap())
        .env(nunki::mutants::BASE_ENV, &base)
        .envs(env.iter().copied())
        .current_dir(&tree)
        .output()
        .expect("sh runs the campaign");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
        std::fs::read_to_string(&calls).unwrap_or_default(),
    )
}

/// The survivors a campaign printed, by id.
#[cfg(unix)]
fn survivors_of(said: &str) -> std::collections::BTreeSet<String> {
    nunki::mutants::parse(said)
        .into_iter()
        .map(|s| s.id)
        .collect()
}

/// Every call to the tool hands it one filter at most: two `-F` select what
/// either selects (measured on 27.1.0), so a second one would widen the
/// names, or the sample, to whatever the other one matches.
#[cfg(unix)]
fn one_filter_each(calls: &str) {
    for call in calls.lines() {
        assert!(
            call.matches(" -F ").count() <= 1,
            "two filters in one call: {call}"
        );
    }
}

/// Handed names, a campaign runs them and what its scope reaches by itself
/// — the lines the branch changed — and nothing else: listed by name under
/// the filter alone, in every file of the crate, listed by the diff,
/// checked, then run under one filter of the names the two lists hold and
/// no `--file`, which would keep out a named mutant whose file was not
/// handed.
#[cfg(unix)]
#[test]
fn a_campaign_handed_names_runs_them_and_what_its_branch_changed() {
    let named = "src/lib.rs:1:33: replace > with == in keep";
    let missed = "src/lib.rs:1:33: replace > with < in keep, missed";
    let own = "src/lib.rs:3:33: replace + with - in other";
    let neither = "src/lib.rs:3:33: replace + with * in other";
    let listing = vec![
        listed("src/lib.rs", 1, "replace > with == in keep"),
        listed("src/lib.rs", 1, "replace > with < in keep, missed"),
        listed("src/lib.rs", 3, "replace + with - in other"),
        listed("src/lib.rs", 3, "replace + with * in other"),
    ]
    .into_iter()
    .zip([named, missed, own, neither])
    .map(|(mut m, name)| {
        m["name"] = name.into();
        m
    })
    .collect::<Vec<_>>();
    let names = serde_json::to_string(&[named, missed]).unwrap();
    let (said, why, status, calls) = named_campaign(
        &listing,
        &[own],
        &["src/lib.rs"],
        &[(nunki::mutants::NAMES_ENV, names.as_str())],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::tried(&said), Some(3), "{said}");
    assert_eq!(
        survivors_of(&said),
        [missed.to_string()].into_iter().collect(),
        "{said}"
    );
    one_filter_each(&calls);
    let calls: Vec<&str> = calls.lines().collect();
    assert_eq!(calls.len(), 4, "{calls:?}");
    assert!(
        calls[0].contains("--list") && calls[0].contains(" -F ") && !calls[0].contains("--file"),
        "{calls:?}"
    );
    assert!(
        calls[1].contains("--list") && calls[1].contains("--in-diff") && !calls[1].contains("-F"),
        "{calls:?}"
    );
    assert!(
        calls[2].contains("--list") && calls[2].contains(" -F ") && !calls[2].contains("--file"),
        "{calls:?}"
    );
    assert!(
        !calls[3].contains("--list")
            && !calls[3].contains("--in-diff")
            && !calls[3].contains("--file")
            && calls[3].contains(" -F "),
        "{calls:?}"
    );
    let line = said.lines().find(|l| l.contains("\"sampled\"")).unwrap();
    let line: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(
        (line["sampled"].as_u64(), line["listed"].as_u64()),
        (Some(1), Some(3))
    );
}

/// A name that is not in the code — the line it held moved, or its code
/// changed — is a mutant the campaign cannot run, and it measured nothing:
/// run without it, it would report killed a mutant it never ran. The tool
/// never runs.
#[cfg(unix)]
#[test]
fn a_name_not_in_the_code_is_a_campaign_that_measured_nothing() {
    let listing = vec![listed("src/lib.rs", 1, "replace > with == in keep")];
    let names = serde_json::to_string(&[
        "src/lib.rs:1:5: replace > with == in keep",
        "src/lib.rs:2:5: replace > with == in keep",
    ])
    .unwrap();
    let (said, why, status, calls) = named_campaign(
        &listing,
        &[],
        &["src/lib.rs"],
        &[(nunki::mutants::NAMES_ENV, names.as_str())],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains(
            "1 of the 2 mutant(s) this campaign was handed by name are not in the code it runs on"
        ) && why.contains("src/lib.rs:2:5: replace > with == in keep"),
        "{why}"
    );
    assert!(
        calls.lines().all(|c| c.contains("--list")),
        "the tool ran: {calls}"
    );
}

/// Names that are not a list of names measure nothing, and say so: a list
/// read wrong would run other mutants than the ones asked for.
#[cfg(unix)]
#[test]
fn names_the_campaign_cannot_read_are_a_campaign_that_measured_nothing() {
    let listing = vec![listed("src/lib.rs", 1, "replace > with == in keep")];
    for names in ["[]", "{\"a\":1}", "[\"a\", 1]", "not json"] {
        let (said, why, status, calls) = named_campaign(
            &listing,
            &[],
            &["src/lib.rs"],
            &[(nunki::mutants::NAMES_ENV, names)],
        );
        assert_eq!(status, Some(1), "{names}: {why}");
        assert!(!nunki::mutants::completed(&said), "{names}: {said}");
        assert!(
            why.contains("NUNKI_MUTATION_NAMES is a JSON list of at least one mutant's name"),
            "{names}: {why}"
        );
        assert!(calls.is_empty(), "{names}: {calls}");
    }
}

/// Handed names and no Rust file — the recheck of a branch whose volets
/// changed only tests, which no campaign mutates — a campaign runs the
/// named mutants alone, where they are, and reads no diff: `git diff` given
/// no path is the whole of it, and its scope would be every line the branch
/// changed. Measured on cargo-mutants 27.1.0: four names in a file not
/// handed ran under the filter alone, three caught by a test added since.
#[cfg(unix)]
#[test]
fn a_campaign_handed_names_and_no_rust_file_runs_the_named_mutants_alone() {
    let named = "src/lib.rs:1:5: replace > with == in keep";
    let missed = "src/lib.rs:1:5: replace > with < in keep, missed";
    let other = "src/lib.rs:3:5: replace + with - in other";
    let listing = vec![
        listed("src/lib.rs", 1, "replace > with == in keep"),
        listed("src/lib.rs", 1, "replace > with < in keep, missed"),
        listed("src/lib.rs", 3, "replace + with - in other"),
    ];
    let names = serde_json::to_string(&[named, missed]).unwrap();
    // The last with a base the copy does not hold: no diff is read, so none
    // fails.
    let nowhere = "0".repeat(40);
    for (paths, base) in [
        (&[][..], None),
        (&["README.md"][..], None),
        (&[][..], Some(nowhere.as_str())),
    ] {
        let mut env = vec![(nunki::mutants::NAMES_ENV, names.as_str())];
        env.extend(base.map(|b| (nunki::mutants::BASE_ENV, b)));
        let (said, why, status, calls) = named_campaign(&listing, &[other], paths, &env);
        assert_eq!(status, Some(0), "{paths:?}: {why}");
        assert!(nunki::mutants::completed(&said), "{paths:?}: {said}\n{why}");
        assert_eq!(nunki::mutants::tried(&said), Some(2), "{said}");
        assert_eq!(
            survivors_of(&said),
            [missed.to_string()].into_iter().collect(),
            "{said}"
        );
        one_filter_each(&calls);
        assert!(
            calls
                .lines()
                .all(|c| !c.contains("--in-diff") && !c.contains("--file")),
            "{paths:?}: {calls}"
        );
    }
}

// ---------------------------------------------------------------------------
// A scope that reaches no mutant, under a sample or a budget (SPEC 4.4).
// ---------------------------------------------------------------------------

/// What a campaign said it ran at, `(k, listed)`, from its `sampled` line.
#[cfg(unix)]
fn ran_at(said: &str) -> (Option<u64>, Option<u64>) {
    let line = said
        .lines()
        .find(|l| l.contains("\"sampled\""))
        .unwrap_or_else(|| panic!("the campaign says what it ran at: {said}"));
    let line: serde_json::Value = serde_json::from_str(line).unwrap();
    (line["sampled"].as_u64(), line["listed"].as_u64())
}

/// A partial campaign handed only a file under `tests/` — which no campaign
/// mutates — reaches no mutant: its listing succeeds and is empty. Under the
/// chain's fraction of 1/3, as `followup-fixes`' was, it is a campaign
/// without survivors: the terminal line of the other "nothing to mutate"
/// exits, status 0, its fraction said so that the chain keeps it, and the
/// tool never run, so no filter — let alone an empty one — reaches `-F`.
#[cfg(unix)]
#[test]
fn a_scope_that_reaches_no_mutant_under_a_sample_is_a_campaign_without_survivors() {
    let listing = forty(0);
    for sample in ["3", "2", "40"] {
        let (said, why, status, calls) = named_campaign(
            &listing,
            &[],
            &["tests/engine.rs"],
            &[(nunki::mutants::SAMPLE_ENV, sample)],
        );
        assert_eq!(status, Some(0), "1/{sample}: {why}");
        assert!(
            nunki::mutants::completed(&said),
            "1/{sample}: {said}\n{why}"
        );
        assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");
        assert_eq!(nunki::mutants::tried(&said), Some(0), "{said}");
        assert_eq!(
            said.lines().last(),
            Some(r#"{"campaign":"done","tried":0,"found":0,"missed":0,"by_file":true}"#),
            "{said}"
        );
        assert_eq!(
            ran_at(&said),
            (Some(sample.parse().unwrap()), Some(0)),
            "the chain's fraction is kept: {said}"
        );
        assert!(survivors_of(&said).is_empty(), "{said}");
        let calls: Vec<&str> = calls.lines().collect();
        assert_eq!(calls.len(), 1, "listed, and nothing run: {calls:?}");
        assert!(
            calls[0].contains("--list") && calls[0].contains("--in-diff"),
            "{calls:?}"
        );
        assert!(calls.iter().all(|c| !c.contains("-F")), "{calls:?}");
    }
}

/// The same scope under a budget — one that would hold a sample, one too
/// small for a single mutant, and with the chain's fraction beside it — is
/// the same campaign without survivors: there is nothing to size.
#[cfg(unix)]
#[test]
fn a_scope_that_reaches_no_mutant_under_a_budget_is_a_campaign_without_survivors() {
    let listing = forty(0);
    let sizes: [&[(&str, &str)]; 4] = [
        &[(nunki::mutants::BUDGET_ENV, "600")],
        &[
            (nunki::mutants::BUDGET_ENV, "60"),
            (nunki::mutants::PACE_ENV, "600"),
        ],
        &[
            (nunki::mutants::BUDGET_ENV, "60"),
            (nunki::mutants::PACE_ENV, "600"),
            (nunki::mutants::SAMPLE_ENV, "3"),
        ],
        &[
            (nunki::mutants::BUDGET_ENV, "2700"),
            (nunki::mutants::SAMPLE_ENV, "1"),
        ],
    ];
    for env in sizes {
        let (said, why, status, calls) = named_campaign(&listing, &[], &["tests/engine.rs"], env);
        assert_eq!(status, Some(0), "{env:?}: {why}");
        assert!(nunki::mutants::completed(&said), "{env:?}: {said}\n{why}");
        assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");
        assert_eq!(nunki::mutants::tried(&said), Some(0), "{said}");
        let k = env
            .iter()
            .find(|(name, _)| *name == nunki::mutants::SAMPLE_ENV)
            .map_or(1, |(_, k)| k.parse().unwrap());
        assert_eq!(ran_at(&said), (Some(k), Some(0)), "{env:?}: {said}");
        let calls: Vec<&str> = calls.lines().collect();
        assert_eq!(calls.len(), 1, "listed, and nothing run: {calls:?}");
        assert!(calls.iter().all(|c| !c.contains("-F")), "{calls:?}");
    }
}

/// A scope that holds mutants, whose draw comes out empty (SPEC 4.4, gate
/// 7; ruled by the owner on 2026-12-07):
/// - at a fraction nunki hands, the chain's sample holds none of this
///   scope's mutants, and that is a measurement: the campaign says what it
///   ran at — the fraction handed, and the mutants it listed — and ends
///   `done` having tried nothing, with exit 0;
/// - drawn from the budget, with no fraction handed, it is a budget too
///   small, and it still measured nothing.
///
/// Either way the tool never runs, and no empty filter reaches it.
#[cfg(unix)]
#[test]
fn an_empty_draw_at_a_handed_fraction_is_a_campaign_without_survivors() {
    // Two mutants whose keys both hash off the fraction of 1/2.
    let mut off = Vec::new();
    let mut i = 0;
    while off.len() < 2 {
        let description = format!("replace k{i} -> u8 with 1");
        if !key_hash("src/lib.rs", &description).is_multiple_of(2) {
            off.push(listed("src/lib.rs", 10 + i, &description));
        }
        i += 1;
    }
    let reached: Vec<&str> = off.iter().map(|m| m["name"].as_str().unwrap()).collect();

    let (said, why, status, calls) = named_campaign(
        &off,
        &reached,
        &["src/lib.rs"],
        &[(nunki::mutants::SAMPLE_ENV, "2")],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");
    assert_eq!(nunki::mutants::tried(&said), Some(0), "{said}");
    assert_eq!(ran_at(&said), (Some(2), Some(2)), "{said}");
    assert!(
        said.contains("\"found\":0,\"missed\":0,\"by_file\":true"),
        "{said}"
    );
    let listed: Vec<&str> = calls.lines().collect();
    assert_eq!(listed.len(), 1, "listed, and nothing run: {listed:?}");
    assert!(listed.iter().all(|c| !c.contains("-F")), "{listed:?}");

    // The same draw, from a budget of 120 s at 60 s a mutant — one fits, so
    // 1/2 — with no fraction handed: measured nothing, as before.
    let (said, why, status, calls) = named_campaign(
        &off,
        &reached,
        &["src/lib.rs"],
        &[(nunki::mutants::BUDGET_ENV, "120")],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("a sample of 1/2 of the 2 mutants this campaign reaches holds none of them"),
        "{why}"
    );
    let calls: Vec<&str> = calls.lines().collect();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls.iter().all(|c| !c.contains("-F")), "{calls:?}");
}

/// Mutants handed by name with a scope that reaches no mutant are run, as
/// before: the scope's emptiness is no campaign without survivors when
/// names are handed. Under the chain's fraction of 1/3, the names in its
/// sample run under one filter of their names.
#[cfg(unix)]
#[test]
fn mutants_handed_by_name_with_a_scope_that_reaches_none_are_run() {
    // Three mutants whose keys are in a sample of 1/3, one of them missed.
    let mut listing = Vec::new();
    let mut i = 0;
    while listing.len() < 3 {
        let missed = if listing.is_empty() { ", missed" } else { "" };
        let description = format!("replace n{i} -> u8 with 1{missed}");
        if key_hash("src/lib.rs", &description).is_multiple_of(3) {
            listing.push(listed("src/lib.rs", 10 + i, &description));
        }
        i += 1;
    }
    let names: Vec<&str> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap())
        .collect();
    let json = serde_json::to_string(&names).unwrap();
    for env in [
        vec![(nunki::mutants::NAMES_ENV, json.as_str())],
        vec![
            (nunki::mutants::NAMES_ENV, json.as_str()),
            (nunki::mutants::SAMPLE_ENV, "3"),
        ],
    ] {
        let (said, why, status, calls) = named_campaign(&listing, &[], &["tests/engine.rs"], &env);
        assert_eq!(status, Some(0), "{env:?}: {why}");
        assert!(nunki::mutants::completed(&said), "{env:?}: {said}\n{why}");
        assert_eq!(nunki::mutants::tried(&said), Some(3), "{env:?}: {said}");
        assert_eq!(
            survivors_of(&said),
            [names[0].to_string()].into_iter().collect(),
            "{said}"
        );
        one_filter_each(&calls);
        let last = calls.lines().last().unwrap_or_default();
        assert!(
            !last.contains("--list") && last.contains(" -F "),
            "the named mutants ran under their filter: {calls}"
        );
    }
}

/// Over its budget, a campaign handed names samples what it would run — the
/// names and what its scope reaches — by the key, and hands the sample as
/// its one filter: a filter of the names beside it would bring every one of
/// them back.
#[cfg(unix)]
#[test]
fn a_campaign_handed_names_over_its_budget_samples_them_under_one_filter() {
    let listing = forty(0);
    let names: Vec<&str> = listing
        .iter()
        .take(10)
        .map(|m| m["name"].as_str().unwrap())
        .collect();
    let json = serde_json::to_string(&names).unwrap();
    let (said, why, status, calls) = named_campaign(
        &listing,
        &[],
        &["src/a.rs", "src/b.rs"],
        &[
            (nunki::mutants::NAMES_ENV, json.as_str()),
            (nunki::mutants::BUDGET_ENV, "600"),
        ],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    one_filter_each(&calls);
    let line = said.lines().find(|l| l.contains("\"sampled\"")).unwrap();
    let line: serde_json::Value = serde_json::from_str(line).unwrap();
    // Ten fit nine at 60 s each in 600 s: one in two.
    assert_eq!(
        (line["sampled"].as_u64(), line["listed"].as_u64()),
        (Some(2), Some(10))
    );
    let expected: std::collections::BTreeSet<String> = listing
        .iter()
        .take(10)
        .filter(|m| {
            let name = m["name"].as_str().unwrap();
            let description = name.splitn(4, ':').nth(3).unwrap().trim_start();
            key_hash(m["file"].as_str().unwrap(), description).is_multiple_of(2)
        })
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    assert!(!expected.is_empty() && expected.len() < 10, "{expected:?}");
    assert_eq!(
        nunki::mutants::tried(&said).unwrap() as usize,
        expected.len(),
        "{said}"
    );
    assert!(ran(&said).iter().all(|s| expected.contains(s)), "{said}");
}

/// The Rust and Next.js stacks' scripts say they measure by name, and in
/// every file of the stack, and nunki hands names only to a script that
/// says it: the Python script, whose tool nunki has not measured by name
/// with a guard, does not, and a recheck hands it its survivors' files
/// instead.
#[test]
fn the_python_script_alone_does_not_say_it_measures_by_name() {
    let (_dir, root, nunki) = fresh();
    init(&root, &nunki, &KNOWN_STACKS.map(str::to_string)).unwrap();
    for stack in KNOWN_STACKS {
        let script = std::fs::read_to_string(
            home(&root)
                .join(nunki::project::STACKS_DIR)
                .join(stack)
                .join(nunki::mutants::SCRIPT),
        )
        .unwrap();
        assert_eq!(
            nunki::mutants::measures_by_name(&script),
            stack != "python",
            "{stack}"
        );
        assert_eq!(
            nunki::mutants::measures_by_name_anywhere(&script),
            stack != "python",
            "{stack}"
        );
    }
}

/// Under a budget, a campaign whose diff reaches no mutant — a branch that
/// changed only tests — is listed first, and `--list --json` then prints
/// nothing at all, not `[]` (measured on 27.1.0, "No mutants to filter"). It
/// is read as the empty list it means: the campaign is done with nothing
/// tried, and the shell is not asked to compare an empty count, which it
/// said on stderr.
#[cfg(unix)]
#[test]
fn a_budgeted_campaign_whose_diff_reaches_no_mutant_reads_an_empty_listing() {
    let (said, why, status, calls) = named_campaign(
        &[listed("src/lib.rs", 1, "replace > with == in keep")],
        &[],
        &["src/lib.rs"],
        &[(nunki::mutants::BUDGET_ENV, "600")],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}");
    assert_eq!(nunki::mutants::tried(&said), Some(0), "{said}");
    assert!(
        calls.lines().next().is_some_and(|c| c.contains("--list")),
        "{calls}"
    );
    assert!(
        !why.contains("integer expression") && !why.contains("Illegal number"),
        "{why}"
    );
}

// ---------------------------------------------------------------------------
// Mutants the tool adds against the filter (SPEC 4.4, gate 7: the sample and
// the campaign by name). cargo-mutants 27.1.0 applies no `-F` to its
// `StructField` mutants, sourcefrog/cargo-mutants#632.
// ---------------------------------------------------------------------------

/// A stand-in `cargo mutants` that keeps to its scope as [`CARGO_THAT_NAMES`]
/// does — `--in-diff` reaches `$REACHED`, `--file` the files named, and the
/// `-F` filters select within that scope — except for the mutants of the
/// genre `$LEAKS` (`StructField` when unset, none when empty), which it lists
/// **and runs** whatever the filters say, as 27.1.0 does. It writes its own
/// `mutants.json` and `outcomes.json`, with each mutant's `genre` and the
/// seconds it took (`took`, 1 by default); a mutant whose name holds
/// "missed" survives, one whose name holds "timeout" times out, and one whose
/// name holds "unviable" does not build. With `STUB_LIST_DROPS` set, a filter selects nothing
/// but the leak. Every call is written to `$CALLS`, and the name of
/// every mutant it runs to `$CALLS.ran`.
#[cfg(unix)]
const CARGO_THAT_LEAKS: &str = r#"#!/bin/sh
printf '%s\n' "$*" >> "$CALLS"
out=""
list=0
diffed=0
filters="$CALLS.filters"
scope="$CALLS.scope"
: > "$filters"
: > "$scope"
while [ $# -gt 0 ]; do
  case "$1" in
    --output) out=$2; shift ;;
    -F) printf '%s\n' "$2" >> "$filters"; shift ;;
    --file) printf '%s\n' "$2" >> "$scope"; shift ;;
    --in-diff) diffed=1; shift ;;
    --list) list=1 ;;
  esac
  shift
done
files=$(jq -R -s -c 'split("\n") | map(select(. != ""))' < "$scope")
res=$(jq -R -s -c 'split("\n") | map(select(. != ""))' < "$filters")
sel=$(jq -c --argjson files "$files" --argjson res "$res" --argjson diffed "$diffed" \
  --argjson reached "${REACHED:-[]}" --arg leaks "${LEAKS-StructField}" \
  --arg drops "${STUB_LIST_DROPS:-}" '
  [ .[]
    | .name as $n
    | select(if $diffed == 1 then any($reached[]; . == $n)
             elif ($files | length) > 0 then (.file as $f | any($files[]; . == $f))
             else true end)
    | select(($res | length) == 0 or .genre == $leaks
             or ($drops == "" and any($res[]; . as $re | $n | test($re)))) ]' "$LISTING")
if [ "$diffed" = 1 ] && [ "$(printf '%s' "$sel" | jq 'length')" = 0 ]; then
  echo ' INFO No mutants to filter' >&2
  exit 0
fi
if [ "$list" = 1 ]; then
  printf '%s\n' "$sel" | jq -c 'map(del(.took))'
  exit 0
fi
mkdir -p "$out/mutants.out"
printf '%s' "$sel" | jq -r '.[].name' >> "$CALLS.ran"
printf '%s' "$sel" | jq 'map(del(.took))' > "$out/mutants.out/mutants.json"
printf '%s' "$sel" | jq '
  def summary:
    if (.name | test("missed")) then "MissedMutant"
    elif (.name | test("timeout")) then "Timeout"
    elif (.name | test("unviable")) then "Unviable"
    else "CaughtMutant" end;
  def n(s): [.[] | select(summary == s)] | length;
  {
    outcomes: ([{scenario: "Baseline", summary: "Success", phase_results: [{duration: 500}]}]
      + map({scenario: {Mutant: del(.took)}, summary: summary,
             phase_results: [{duration: (.took // 1)}]})),
    total_mutants: length,
    missed: n("MissedMutant"),
    caught: n("CaughtMutant"),
    timeout: n("Timeout"),
    unviable: n("Unviable"),
    success: 0
  }' > "$out/mutants.out/outcomes.json"
if [ -n "${STUB_EMPTY_OUTCOMES:-}" ]; then
  : > "$out/mutants.out/outcomes.json"
fi
if printf '%s' "$sel" | jq -e 'any(.[]; .name | test("missed"))' > /dev/null; then
  exit 2
fi
exit 0
"#;

/// A mutant as `--list --json` gives it, of `genre`.
#[cfg(unix)]
fn of_genre(file: &str, line: u32, description: &str, genre: &str) -> serde_json::Value {
    let mut mutant = listed(file, line, description);
    mutant["genre"] = serde_json::json!(genre);
    mutant
}

/// A `StructField` mutant, as 27.1.0 names one.
#[cfg(unix)]
fn struct_field(file: &str, line: u32, description: &str) -> serde_json::Value {
    of_genre(file, line, description, "StructField")
}

/// [`of_genre`], taking `took` seconds to run.
#[cfg(unix)]
fn taking(mut mutant: serde_json::Value, took: u32) -> serde_json::Value {
    mutant["took"] = serde_json::json!(took);
    mutant
}

/// The description of a `StructField` mutant in `file` whose key the sample
/// of 1/`k` chooses, or does not, as `chosen` says: "delete field f<i> from
/// struct P expression in origin", the first `i` that does, with `suffix`.
#[cfg(unix)]
fn struct_field_description(file: &str, k: u64, chosen: bool, suffix: &str) -> String {
    (0..1000)
        .map(|i| format!("delete field f{i} from struct P expression in origin{suffix}"))
        .find(|d| key_hash(file, d).is_multiple_of(k) == chosen)
        .expect("some field's key falls each way")
}

/// What a campaign handed `paths`, from the branch [`forked_tree`] makes and
/// with its fork point, said against [`CARGO_THAT_LEAKS`]: its stdout, its
/// stderr, its status, every call it made to the tool, and the names of the
/// mutants the tool ran.
#[cfg(unix)]
fn leaky_campaign(
    listing: &[serde_json::Value],
    reached: &[&str],
    paths: &[&str],
    env: &[(&str, &str)],
) -> (String, String, Option<i32>, String, Vec<String>) {
    let (dir, root, nunki) = fresh();
    init(&root, &nunki, &["rust".to_string()]).unwrap();
    let script = home(&root).join("stacks/rust/mutation.sh");
    let (tree, base) = forked_tree(&root);
    let file = dir.path().join("listing.json");
    std::fs::write(&file, serde_json::to_string(listing).unwrap()).unwrap();
    let calls = dir.path().join("calls");
    let path = stubs(&dir.path().join("stub-bin"), &[("cargo", CARGO_THAT_LEAKS)]);
    let out = sh()
        .arg(&script)
        .arg("abc123")
        .args(paths)
        .env("PATH", path)
        .env("LISTING", &file)
        .env("CALLS", &calls)
        .env("REACHED", serde_json::to_string(reached).unwrap())
        .env(nunki::mutants::BASE_ENV, &base)
        .envs(env.iter().copied())
        .current_dir(&tree)
        .output()
        .expect("sh runs the campaign");
    let ran = std::fs::read_to_string(dir.path().join("calls.ran"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code(),
        std::fs::read_to_string(&calls).unwrap_or_default(),
        ran,
    )
}

/// The terminal line's tallies: `tried`, `found` and `missed`.
#[cfg(unix)]
fn tallies(said: &str) -> (u64, u64, u64) {
    let line: serde_json::Value = serde_json::from_str(
        said.lines()
            .rfind(|l| l.contains("\"campaign\""))
            .expect("a terminal line"),
    )
    .unwrap();
    (
        line["tried"].as_u64().unwrap(),
        line["found"].as_u64().unwrap(),
        line["missed"].as_u64().unwrap(),
    )
}

/// Each file's counts, as `(file, tried, found)`.
#[cfg(unix)]
fn counts_by_file(said: &str) -> Vec<(String, u64, u64)> {
    said.lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| {
            Some((
                v.get("measured")?.as_str()?.to_string(),
                v["tried"].as_u64()?,
                v["found"].as_u64()?,
            ))
        })
        .collect()
}

/// The line that says what the campaign ran at.
#[cfg(unix)]
fn said_ran_at(said: &str) -> serde_json::Value {
    serde_json::from_str(
        said.lines()
            .find(|l| l.contains("\"sampled\""))
            .expect("the campaign says what it ran at"),
    )
    .unwrap()
}

/// The recheck that blocked `followup-fixes`, in small: handed names, with
/// `StructField` mutants in the crate outside them — in a file of the
/// campaign and in a file outside it. The tool adds those of the campaign's
/// files against the filter, and they run; they are neither printed nor
/// counted, nor in the pace, and the line that says what the campaign ran at
/// says how many ran. The one in a file outside the campaign's never runs:
/// the run is bounded by a `--file` for the file its diff reaches and the
/// file of the mutants handed by name.
#[cfg(unix)]
#[test]
fn a_campaign_handed_names_judges_them_alone_and_runs_no_extra_outside_its_files() {
    let named = "src/named.rs:4:5: replace > with == in keep";
    let missed = "src/named.rs:5:5: replace > with < in keep, missed";
    let own = "src/lib.rs:3:5: replace + with - in other";
    let listing = vec![
        taking(
            of_genre(
                "src/named.rs",
                4,
                "replace > with == in keep",
                "BinaryOperator",
            ),
            2,
        ),
        taking(
            of_genre(
                "src/named.rs",
                5,
                "replace > with < in keep, missed",
                "BinaryOperator",
            ),
            2,
        ),
        taking(
            of_genre(
                "src/lib.rs",
                3,
                "replace + with - in other",
                "BinaryOperator",
            ),
            2,
        ),
        taking(
            struct_field(
                "src/named.rs",
                9,
                "delete field x from struct P expression in origin, missed",
            ),
            100,
        ),
        taking(
            struct_field(
                "src/lib.rs",
                12,
                "delete field y from struct Q expression in make, missed",
            ),
            100,
        ),
        struct_field(
            "src/named.rs",
            10,
            "delete field t from struct P expression in origin, timeout",
        ),
        struct_field(
            "src/named.rs",
            11,
            "delete field u from struct P expression in origin, unviable",
        ),
        taking(
            struct_field(
                "src/far.rs",
                7,
                "delete field z from struct R expression in far, missed",
            ),
            100,
        ),
    ];
    let names = serde_json::to_string(&[named, missed]).unwrap();
    let (said, why, status, calls, ran) = leaky_campaign(
        &listing,
        &[own],
        &["src/lib.rs"],
        &[(nunki::mutants::NAMES_ENV, names.as_str())],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");
    one_filter_each(&calls);
    assert_eq!(
        survivors_of(&said),
        std::collections::BTreeSet::from([missed.to_string()]),
        "{said}"
    );
    assert_eq!(tallies(&said), (3, 3, 1), "{said}");
    let mut counts = counts_by_file(&said);
    counts.sort();
    assert_eq!(
        counts,
        vec![
            ("src/lib.rs".to_string(), 1, 1),
            ("src/named.rs".to_string(), 2, 2)
        ],
        "{said}"
    );
    let line = said_ran_at(&said);
    assert_eq!(line["listed"].as_u64(), Some(3), "{said}");
    assert_eq!(line["extras"].as_u64(), Some(4), "{said}");
    assert_eq!(line["pace"].as_u64(), Some(2), "{said}");
    assert!(
        !ran.iter().any(|r| r.starts_with("src/far.rs")),
        "a StructField mutant outside the campaign's files ran: {ran:?}"
    );
    assert_eq!(ran.len(), 7, "{ran:?}");
    let run = calls.lines().last().unwrap();
    assert!(
        run.contains("--file src/lib.rs") && run.contains("--file src/named.rs"),
        "{run}"
    );
    // And nunki reads the line: the extras are on the campaign's record.
    let sampled = nunki::mutants::sampled(&said).unwrap().unwrap();
    assert_eq!((sampled.extras, sampled.pace), (Some(4), Some(2)));
}

/// A sampled campaign whose diff reaches a `StructField` mutant the sample
/// did not choose: the tool lists it under the sample's filter, the check
/// lets it through for its genre alone, it runs — it would survive — and the
/// campaign judges the sample alone.
#[cfg(unix)]
#[test]
fn a_sampled_campaign_whose_diff_reaches_an_unchosen_struct_field_judges_the_sample_alone() {
    let unchosen = struct_field_description("src/lib.rs", 2, false, ", missed");
    let mut listing: Vec<serde_json::Value> = (0..8)
        .map(|i| {
            let description = if i % 3 == 0 {
                format!("replace + with - in f{i}, missed")
            } else {
                format!("replace + with - in f{i}")
            };
            of_genre("src/lib.rs", 3 + i, &description, "BinaryOperator")
        })
        .collect();
    listing.push(struct_field("src/lib.rs", 20, &unchosen));
    let names: Vec<String> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let reached: Vec<&str> = names.iter().map(String::as_str).collect();
    let chosen: std::collections::BTreeSet<String> = listing
        .iter()
        .filter(|m| {
            let name = m["name"].as_str().unwrap();
            let description = name.splitn(4, ':').nth(3).unwrap().trim_start();
            key_hash(m["file"].as_str().unwrap(), description).is_multiple_of(2)
        })
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    assert!(!chosen.is_empty() && chosen.len() < 8, "{chosen:?}");
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &reached,
        &["src/lib.rs"],
        &[(nunki::mutants::SAMPLE_ENV, "2")],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");
    let unchosen_name = format!("src/lib.rs:20:5: {unchosen}");
    assert!(ran.contains(&unchosen_name), "{ran:?}");
    let survivors = survivors_of(&said);
    assert!(survivors.is_subset(&chosen), "{said}");
    let expected_missed = chosen.iter().filter(|c| c.contains("missed")).count();
    assert_eq!(survivors.len(), expected_missed, "{said}");
    let n = chosen.len() as u64;
    assert_eq!(tallies(&said), (n, n, expected_missed as u64), "{said}");
    assert_eq!(
        counts_by_file(&said),
        vec![("src/lib.rs".to_string(), n, n)]
    );
    let line = said_ran_at(&said);
    assert_eq!(
        (line["sampled"].as_u64(), line["listed"].as_u64()),
        (Some(2), Some(9))
    );
    assert_eq!(line["extras"].as_u64(), Some(1), "{said}");
}

/// A `StructField` mutant is drawn like any other, by the same hash: one the
/// sample chooses is run, and, surviving, printed and counted — not set
/// aside for its genre.
#[cfg(unix)]
#[test]
fn a_struct_field_mutant_the_sample_chooses_is_printed_and_counted() {
    let description = struct_field_description("src/lib.rs", 2, true, ", missed");
    let other = struct_field_description("src/lib.rs", 2, false, "");
    let listing = vec![
        struct_field("src/lib.rs", 20, &description),
        struct_field("src/lib.rs", 21, &other),
    ];
    let names: Vec<String> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let reached: Vec<&str> = names.iter().map(String::as_str).collect();
    let (said, why, status, _calls, _ran) = leaky_campaign(
        &listing,
        &reached,
        &["src/lib.rs"],
        &[(nunki::mutants::SAMPLE_ENV, "2")],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(
        survivors_of(&said),
        std::collections::BTreeSet::from([names[0].clone()]),
        "{said}"
    );
    assert_eq!(tallies(&said), (1, 1, 1), "{said}");
    assert_eq!(said_ran_at(&said)["extras"].as_u64(), Some(1), "{said}");
}

/// A `StructField` mutant handed by name runs, and, surviving, is printed
/// and counted: it is set aside only when it was not chosen.
#[cfg(unix)]
#[test]
fn a_struct_field_mutant_handed_by_name_is_printed_and_counted() {
    let named = "src/lib.rs:9:5: delete field x from struct P expression in origin, missed";
    let listing = vec![
        struct_field(
            "src/lib.rs",
            9,
            "delete field x from struct P expression in origin, missed",
        ),
        struct_field(
            "src/lib.rs",
            10,
            "delete field y from struct P expression in origin, missed",
        ),
        of_genre(
            "src/lib.rs",
            3,
            "replace + with - in other",
            "BinaryOperator",
        ),
    ];
    let names = serde_json::to_string(&[named]).unwrap();
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &[],
        &[],
        &[(nunki::mutants::NAMES_ENV, names.as_str())],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(ran.iter().any(|r| r == named), "{ran:?}");
    assert_eq!(
        survivors_of(&said),
        std::collections::BTreeSet::from([named.to_string()]),
        "{said}"
    );
    assert_eq!(tallies(&said), (1, 1, 1), "{said}");
    let line = said_ran_at(&said);
    assert_eq!(line["listed"].as_u64(), Some(1), "{said}");
    assert_eq!(line["extras"].as_u64(), Some(1), "{said}");
}

/// A campaign with no filter judges every mutant its scope reaches: a
/// surviving `StructField` mutant its diff reaches is reported, as before.
#[cfg(unix)]
#[test]
fn a_full_campaign_reports_a_surviving_struct_field_mutant_its_diff_reaches() {
    let name = "src/lib.rs:9:5: delete field x from struct P expression in origin, missed";
    let listing = vec![
        struct_field(
            "src/lib.rs",
            9,
            "delete field x from struct P expression in origin, missed",
        ),
        of_genre(
            "src/lib.rs",
            3,
            "replace + with - in other",
            "BinaryOperator",
        ),
    ];
    let reached = [name, "src/lib.rs:3:5: replace + with - in other"];
    let (said, why, status, calls, _ran) = leaky_campaign(&listing, &reached, &["src/lib.rs"], &[]);
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(
        survivors_of(&said),
        std::collections::BTreeSet::from([name.to_string()]),
        "{said}"
    );
    assert_eq!(tallies(&said), (2, 2, 1), "{said}");
    assert!(!said.contains("\"sampled\""), "{said}");
    assert!(!calls.contains(" -F "), "{calls}");
}

/// The tool is known to add one genre against a filter. One that adds a
/// mutant of any other genre read the filter otherwise, and the campaign
/// measured nothing — under a sample, and handed names.
#[cfg(unix)]
#[test]
fn a_tool_that_adds_a_mutant_of_another_genre_against_the_filter_measured_nothing() {
    let listing: Vec<serde_json::Value> = (0..6)
        .map(|i| {
            let genre = if i == 5 { "FnValue" } else { "BinaryOperator" };
            of_genre(
                "src/lib.rs",
                3 + i,
                &format!("replace + with - in f{i}"),
                genre,
            )
        })
        .collect();
    let names: Vec<String> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let reached: Vec<&str> = names.iter().map(String::as_str).collect();
    // The `FnValue` mutant is not chosen by the sample — if it were, it would
    // not be an extra — so the fake leaks it past a filter that left it out.
    let description = names[5].splitn(4, ':').nth(3).unwrap().trim_start();
    let k = if key_hash("src/lib.rs", description).is_multiple_of(2) {
        "3"
    } else {
        "2"
    };
    assert!(
        !key_hash("src/lib.rs", description).is_multiple_of(k.parse().unwrap()),
        "pick another description"
    );
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &reached,
        &["src/lib.rs"],
        &[(nunki::mutants::SAMPLE_ENV, k), ("LEAKS", "FnValue")],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("did not select the") && why.contains("of a genre other than StructField"),
        "{why}"
    );
    assert!(ran.is_empty(), "{ran:?}");

    let handed = serde_json::to_string(&[&names[0]]).unwrap();
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &[],
        &[],
        &[
            (nunki::mutants::NAMES_ENV, handed.as_str()),
            ("LEAKS", "FnValue"),
        ],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("listed under the filter of the 1 name(s) it was handed")
            && why.contains("a genre other than StructField"),
        "{why}"
    );
    assert!(ran.is_empty(), "{ran:?}");
}

/// A chosen mutant the check's listing does not name still makes the
/// campaign measure nothing, whatever the tool adds beside it: the leak is
/// tolerated as an extra, never in place of a mutant chosen.
#[cfg(unix)]
#[test]
fn a_chosen_mutant_the_filter_does_not_list_still_measured_nothing() {
    let listing: Vec<serde_json::Value> = (0..4)
        .map(|i| {
            of_genre(
                "src/lib.rs",
                3 + i,
                &format!("replace + with - in f{i}"),
                "BinaryOperator",
            )
        })
        .chain([struct_field(
            "src/lib.rs",
            9,
            "delete field x from struct P expression in origin",
        )])
        .collect();
    let names: Vec<String> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let reached: Vec<&str> = names.iter().map(String::as_str).collect();
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &reached,
        &["src/lib.rs"],
        &[(nunki::mutants::SAMPLE_ENV, "2"), ("STUB_LIST_DROPS", "1")],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("did not select the") && why.contains("a mutant chosen is not listed"),
        "{why}"
    );
    assert!(ran.is_empty(), "{ran:?}");
}
/// With a tool that applies the filter to every genre — #634's behaviour —
/// the script runs as it did before the workaround: no `--file` bounds a
/// campaign handed names, nothing is set aside, no `extras` is said, and
/// what it prints is what the leaking tool's campaign prints once the extras
/// are set aside, but for the `extras` it says.
#[cfg(unix)]
#[test]
fn a_tool_that_filters_every_genre_runs_the_campaign_as_before() {
    let named = "src/named.rs:4:5: replace > with == in keep, missed";
    let listing = vec![
        of_genre(
            "src/named.rs",
            4,
            "replace > with == in keep, missed",
            "BinaryOperator",
        ),
        of_genre(
            "src/lib.rs",
            3,
            "replace + with - in other",
            "BinaryOperator",
        ),
        struct_field(
            "src/named.rs",
            9,
            "delete field x from struct P expression in origin, missed",
        ),
        struct_field(
            "src/far.rs",
            7,
            "delete field z from struct R expression in far, missed",
        ),
    ];
    let own = "src/lib.rs:3:5: replace + with - in other";
    let names = serde_json::to_string(&[named]).unwrap();
    let env = |leaks: &'static str| {
        vec![
            (nunki::mutants::NAMES_ENV, names.clone()),
            ("LEAKS", leaks.to_string()),
        ]
    };
    let run = |leaks: &'static str| {
        let env = env(leaks);
        let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
        leaky_campaign(&listing, &[own], &["src/lib.rs"], &env)
    };
    let (filtered, why, status, calls, ran) = run("");
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&filtered), "{filtered}\n{why}");
    assert!(!filtered.contains("extras"), "{filtered}");
    assert!(!calls.contains("--file"), "{calls}");
    assert_eq!(ran.len(), 2, "{ran:?}");
    assert!(!why.contains("did not choose"), "{why}");

    let (leaked, why, status, _calls, ran) = run("StructField");
    assert_eq!(status, Some(0), "{why}");
    assert_eq!(ran.len(), 3, "{ran:?}");
    let lines = |said: &str| -> Vec<serde_json::Value> {
        said.lines()
            .map(|l| match serde_json::from_str::<serde_json::Value>(l) {
                Ok(mut v) => {
                    if v.get("sampled").is_some() {
                        v.as_object_mut().unwrap().remove("extras");
                    }
                    v
                }
                Err(_) => serde_json::Value::String(l.to_string()),
            })
            .collect()
    };
    assert_eq!(lines(&leaked), lines(&filtered));
}

/// The tar version the step tests below pin.
const TAR_PIN: &str = nunki::init::PNPM_TAR;

/// A pnpm install directory, as corepack lays it out, in a temporary home:
/// the root, and pnpm's `dist`.
#[cfg(unix)]
fn pnpm_dist() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let dist = dir.path().join("corepack/v1/pnpm/12.16.1/dist");
    std::fs::create_dir_all(dist.join("node_modules")).unwrap();
    (dir, dist)
}

/// A package directory at `dir`, named `name`, at `version`.
#[cfg(unix)]
fn npm_package(dir: &Path, name: &str, version: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(
        dir.join("package.json"),
        format!("{{\n  \"name\": \"{name}\",\n  \"version\": \"{version}\",\n  \"main\": \"index.js\"\n}}\n"),
    )
    .unwrap();
    std::fs::write(dir.join("index.js"), format!("// {name} {version}\n")).unwrap();
}

/// The version a package directory's `package.json` declares.
#[cfg(unix)]
fn npm_version(dir: &Path) -> String {
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("package.json")).unwrap()).unwrap();
    json["version"].as_str().unwrap().to_string()
}

/// tar `version`'s tarball, laid out as the npm registry serves one (under
/// `package/`), and its SHA-512 in hex.
#[cfg(unix)]
fn tar_tarball(root: &Path, version: &str) -> (std::path::PathBuf, String) {
    let staging = root.join("staging");
    npm_package(&staging.join("package"), "tar", version);
    // Owner-only, so that a step that forgot to hand the copy to every user
    // is seen: the agent runs pnpm under another uid than the one that built.
    {
        use std::os::unix::fs::PermissionsExt;
        for name in ["package.json", "index.js"] {
            let path = staging.join("package").join(name);
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        std::fs::set_permissions(
            staging.join("package"),
            std::fs::Permissions::from_mode(0o700),
        )
        .unwrap();
    }
    let tarball = root.join(format!("tar-{version}.tgz"));
    let status = std::process::Command::new("tar")
        .arg("-czf")
        .arg(&tarball)
        .arg("-C")
        .arg(&staging)
        .arg("package")
        .status()
        .unwrap();
    assert!(status.success());
    let bytes = std::fs::read(&tarball).unwrap();
    let hex = ring::digest::digest(&ring::digest::SHA512, &bytes)
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    (tarball, hex)
}

/// What the pnpm tar step said, and what it called `curl` with.
#[cfg(unix)]
struct Played {
    status: Option<i32>,
    stdout: String,
    stderr: String,
    curl: String,
}

/// Plays `step` the way Docker plays a `RUN`: its comments dropped, its
/// continued lines joined, and the rest handed to `sh -c`, as root would run
/// it after `corepack prepare` with `COREPACK_HOME` under `root` and
/// `PNPM=12.16.1`. `curl` hands back `tarball`; `node` says it is
/// `v<node>`, and loads a package only when `loads`. Everything it writes
/// stays under `root`, `mktemp` included.
#[cfg(unix)]
fn play_tar_step(root: &Path, step: &str, tarball: &Path, node: &str, loads: bool) -> Played {
    use std::os::unix::fs::PermissionsExt;
    let stubs = root.join("stubs");
    std::fs::create_dir_all(&stubs).unwrap();
    let calls = root.join("curl.calls");
    let mut scripts = vec![
        (
            "curl",
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$STUB_CURL_CALLS\"\n\
             while [ $# -gt 0 ]; do case \"$1\" in -o) out=\"$2\"; shift ;; esac; shift; done\n\
             cp \"$STUB_TARBALL\" \"$out\"\n"
                .to_string(),
        ),
        (
            "node",
            "#!/bin/sh\ncase \"$1\" in\n\
             --version) echo \"v$STUB_NODE\" ;;\n\
             -e) [ \"$STUB_NODE_LOADS\" = yes ] && [ -f \"$3/package.json\" ] ;;\n\
             *) exit 2 ;;\nesac\n"
                .to_string(),
        ),
    ];
    // macOS ships `shasum`, and `sha512sum` only on recent releases.
    let has_sha512sum = std::process::Command::new("sh")
        .arg("-c")
        .arg("command -v sha512sum")
        .output()
        .unwrap()
        .status
        .success();
    if !has_sha512sum {
        scripts.push((
            "sha512sum",
            "#!/bin/sh\nexec shasum -a 512 \"$@\"\n".to_string(),
        ));
    }
    for (name, body) in scripts {
        let path = stubs.join(name);
        std::fs::write(&path, body).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let joined = step
        .lines()
        .filter(|line| !line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
        .replace("\\\n", "");
    let script = joined
        .trim()
        .strip_prefix("RUN ")
        .expect("the step is one RUN")
        .to_string();
    let tmp = root.join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let path = format!(
        "{}:{}",
        stubs.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = sh()
        .arg("-c")
        .arg(&script)
        .env("PATH", path)
        .env("TMPDIR", &tmp)
        .env("COREPACK_HOME", root.join("corepack"))
        .env("PNPM", "12.16.1")
        .env("STUB_CURL_CALLS", &calls)
        .env("STUB_TARBALL", tarball)
        .env("STUB_NODE", node)
        .env("STUB_NODE_LOADS", if loads { "yes" } else { "no" })
        .output()
        .unwrap();
    Played {
        status: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        curl: std::fs::read_to_string(&calls).unwrap_or_default(),
    }
}

/// The step names the version it pins, the checksum it holds, and the
/// node-gyp releases measured with it — and nothing it was not given.
#[test]
fn the_pnpm_tar_step_carries_its_pin_its_checksum_and_the_measured_node_gyps() {
    let step = nunki::init::pnpm_tar_step("8.4.6", "abc123");
    assert!(step.contains("pin='8.4.6'"), "{step}");
    assert!(step.contains("sum='abc123'"), "{step}");
    assert!(step.contains("gyps=' 11.5.0 12.3.0 '"), "{step}");
    assert!(!step.contains('@'), "a placeholder was left: {step}");
    assert_eq!(nunki::init::PNPM_TAR_NODE_GYPS, &["11.5.0", "12.3.0"]);
}

/// The case the step exists for: pnpm 12.16.1's tar 7.5.22, under its
/// node-gyp 12.3.0, on Node 22. It is replaced with the pinned tarball,
/// fetched by its exact name, and left readable by the agent, who runs pnpm
/// under another uid than the root who built it.
#[cfg(unix)]
#[test]
fn pnpm_s_bundled_tar_below_the_pin_is_replaced_with_the_pinned_one() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "7.5.22");
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    let bundled = dist.join("node_modules/tar");
    assert_eq!(npm_version(&bundled), TAR_PIN);
    let fetched: Vec<&str> = played.curl.lines().collect();
    assert_eq!(fetched.len(), 1, "{}", played.curl);
    assert!(fetched[0].starts_with("-fsSL -o "), "{}", played.curl);
    assert!(
        fetched[0].ends_with(" https://registry.npmjs.org/tar/-/tar-8.0.2.tgz"),
        "{}",
        played.curl
    );
    assert!(
        played.stdout.contains("tar 7.5.22 replaced with 8.0.2"),
        "{}",
        played.stdout
    );
    for path in [
        bundled.clone(),
        bundled.join("package.json"),
        bundled.join("index.js"),
    ] {
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(
            mode & 0o004,
            0o004,
            "{} is not readable by all",
            path.display()
        );
    }
    let mode = std::fs::metadata(&bundled).unwrap().permissions().mode();
    assert_eq!(
        mode & 0o001,
        0o001,
        "{} cannot be entered by all",
        bundled.display()
    );
    assert_eq!(
        std::fs::read_dir(dir.path().join("tmp")).unwrap().count(),
        0,
        "the step left its work behind"
    );
}

/// The pin is worth what its checksum is worth: a tarball that is not the
/// one the code names fails the build, and pnpm's tar is left as it was.
#[cfg(unix)]
#[test]
fn a_tarball_whose_checksum_does_not_match_fails_the_build_and_keeps_pnpm_s_tar() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "7.5.22");
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let wrong: String = sum.chars().rev().collect();
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &wrong);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_ne!(played.status, Some(0), "{}", played.stdout);
    assert_eq!(npm_version(&dist.join("node_modules/tar")), "7.5.22");
}

/// A tar at or above the pin is left alone, never downgraded, and nothing
/// is fetched. 8.0.10 is above 8.0.2 although it sorts below it as text.
#[cfg(unix)]
#[test]
fn a_bundled_tar_at_or_above_the_pin_is_never_downgraded() {
    for version in [TAR_PIN, "8.0.10", "8.1.2", "9.0.0"] {
        let (dir, dist) = pnpm_dist();
        npm_package(&dist.join("node_modules/tar"), "tar", version);
        npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
        let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
        let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

        let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

        assert_eq!(played.status, Some(0), "{version}: {}", played.stderr);
        assert_eq!(npm_version(&dist.join("node_modules/tar")), version);
        assert!(played.curl.is_empty(), "{version}: fetched {}", played.curl);
        assert!(
            played.stdout.contains("left alone"),
            "{version}: {}",
            played.stdout
        );
    }
}

/// corepack's layout changed, or pnpm went elsewhere: a step that found
/// nothing and passed would be a scan of nothing, so the build fails, and
/// says where it looked.
#[cfg(unix)]
#[test]
fn a_missing_pnpm_install_directory_fails_the_build_and_names_it() {
    let (dir, dist) = pnpm_dist();
    std::fs::remove_dir_all(&dist).unwrap();
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_eq!(played.status, Some(1), "{}", played.stdout);
    assert!(
        played.stderr.contains(&dist.display().to_string()),
        "{}",
        played.stderr
    );
    assert!(
        played.stderr.contains("corepack's layout changed"),
        "{}",
        played.stderr
    );
    assert!(played.curl.is_empty(), "{}", played.curl);
}

/// A pnpm that bundles no tar has nothing to replace: the build says so and
/// goes on.
#[cfg(unix)]
#[test]
fn a_pnpm_that_bundles_no_tar_is_said_to_need_nothing() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    assert!(
        played.stdout.contains("bundles no tar"),
        "{}",
        played.stdout
    );
    assert!(!dist.join("node_modules/tar").exists());
    assert!(played.curl.is_empty(), "{}", played.curl);
}

/// pnpm 9's tar 6, under a node-gyp nobody measured with tar 8, is kept:
/// the build goes on, and warns with the advisories it stays open to and
/// what clears them.
#[cfg(unix)]
#[test]
fn a_tar_under_an_unmeasured_node_gyp_is_kept_with_a_warning_naming_the_advisories() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "6.2.1");
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "10.3.1");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    assert_eq!(npm_version(&dist.join("node_modules/tar")), "6.2.1");
    assert!(played.curl.is_empty(), "{}", played.curl);
    for needle in [
        "WARNING",
        "tar 6.2.1",
        "node-gyp 10.3.1",
        "GHSA-gvrf-jx37-rjv5",
        "GHSA-mhqm-9wj8-w7r4",
        "GHSA-7c32-79xj-j3jp",
        "A pnpm that bundles tar 8.0.2 or later clears them",
    ] {
        assert!(
            played.stderr.contains(needle),
            "{needle}: {}",
            played.stderr
        );
    }
}

/// A pnpm whose node-gyp is missing has nothing measured to stand on
/// either: kept, with the warning.
#[cfg(unix)]
#[test]
fn a_tar_with_no_node_gyp_beside_it_is_kept_with_a_warning() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "7.5.22");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    assert_eq!(npm_version(&dist.join("node_modules/tar")), "7.5.22");
    assert!(
        played.stderr.contains("node-gyp (none found)"),
        "{}",
        played.stderr
    );
    assert!(played.curl.is_empty(), "{}", played.curl);
}

/// tar 8 declares `node: >=22`, and a project may pin an older Node: its
/// image keeps pnpm's tar, with the warning.
#[cfg(unix)]
#[test]
fn on_a_node_older_than_22_the_bundled_tar_is_kept_with_a_warning() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "7.5.22");
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "20.19.1", true);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    assert_eq!(npm_version(&dist.join("node_modules/tar")), "7.5.22");
    assert!(
        played.stderr.contains("needs Node 22 or later"),
        "{}",
        played.stderr
    );
    assert!(played.curl.is_empty(), "{}", played.curl);
}

/// A tar 8 that does not load where pnpm would load it is not put in
/// place: the bundled one stays, and the build warns rather than breaking.
#[cfg(unix)]
#[test]
fn a_pinned_tar_that_does_not_load_leaves_the_bundled_one_with_a_warning() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "7.5.22");
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", false);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    assert_eq!(npm_version(&dist.join("node_modules/tar")), "7.5.22");
    assert!(played.stderr.contains("does not load"), "{}", played.stderr);
    assert_eq!(
        std::fs::read_dir(dir.path().join("tmp")).unwrap().count(),
        0
    );
}

/// A bundled tar whose version cannot be read is kept, with the warning:
/// nobody can say whether replacing it would be a downgrade.
#[cfg(unix)]
#[test]
fn a_bundled_tar_whose_version_cannot_be_read_is_kept_with_a_warning() {
    let (dir, dist) = pnpm_dist();
    npm_package(&dist.join("node_modules/tar"), "tar", "8.0.0-rc.1");
    npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
    let (tarball, sum) = tar_tarball(dir.path(), TAR_PIN);
    let step = nunki::init::pnpm_tar_step(TAR_PIN, &sum);

    let played = play_tar_step(dir.path(), &step, &tarball, "22.12.0", true);

    assert_eq!(played.status, Some(0), "{}", played.stderr);
    assert_eq!(npm_version(&dist.join("node_modules/tar")), "8.0.0-rc.1");
    assert!(
        played.stderr.contains("cannot be read"),
        "{}",
        played.stderr
    );
    assert!(played.curl.is_empty(), "{}", played.curl);
}

/// The Dockerfiles of the `next` fragment that carry `NEXT_TOOLS`: the
/// image's own and the add-on another stack's image takes.
fn next_dockerfiles() -> Vec<(&'static str, String)> {
    nunki::init::fragment("next")
        .into_iter()
        .filter(|(name, _, _)| *name == "Dockerfile" || *name == nunki::project::ADDON_FILE)
        .map(|(name, body, _)| (name, body))
        .collect()
}

/// The pnpm tar step as `dockerfile` carries it: from its comment to the
/// last continued line of its `RUN`.
fn tar_step_in(dockerfile: &str) -> String {
    let start = dockerfile
        .find("# pnpm's bundled node-tar")
        .expect("the Dockerfile carries the pnpm tar step");
    let mut step = String::new();
    let mut in_run = false;
    for line in dockerfile[start..].lines() {
        step.push_str(line);
        step.push('\n');
        in_run |= line.starts_with("RUN ");
        if in_run && !line.ends_with('\\') {
            break;
        }
    }
    step
}

/// `text`, standard base64 with its padding, decoded.
fn base64_decoded(text: &str) -> Vec<u8> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut held = 0;
    let mut out = Vec::new();
    for c in text.trim_end_matches('=').bytes() {
        let value = ALPHABET
            .iter()
            .position(|&a| a == c)
            .expect("standard base64") as u32;
        bits = (bits << 6) | value;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
            bits &= (1 << held) - 1;
        }
    }
    out
}

/// Both Next.js Dockerfiles replace pnpm's tar, with the pinned release and
/// its checksum, once corepack has prepared pnpm and handed it to every
/// user, and before anything else runs: one step, the same in both.
#[test]
fn the_next_image_and_its_add_on_replace_pnpm_s_tar_right_after_corepack_prepares_it() {
    let expected = nunki::init::pnpm_tar_step(nunki::init::PNPM_TAR, nunki::init::PNPM_TAR_SHA512);
    let dockerfiles = next_dockerfiles();
    assert_eq!(dockerfiles.len(), 2, "{dockerfiles:?}");
    for (name, text) in dockerfiles {
        assert_eq!(
            text.matches("# pnpm's bundled node-tar").count(),
            1,
            "{name}: {text}"
        );
        let step = tar_step_in(&text);
        assert_eq!(step.trim_end(), expected.trim_end(), "{name}");
        let at = text.find(&step).unwrap();
        let prepared = text
            .find(" && chmod -R a+rX /opt/corepack \\\n && pnpm --version\n")
            .unwrap_or_else(|| panic!("{name}: corepack prepares no pnpm: {text}"));
        let browser = text
            .find("# Chromium for the integrator's battery")
            .unwrap();
        assert!(prepared < at, "{name}: the step runs before pnpm exists");
        assert!(
            at < browser,
            "{name}: the step comes after something it should precede"
        );
        // As root: no `USER` before it, or `USER root` the last one.
        if let Some(user) = text[..at].rfind("\nUSER ") {
            assert!(
                text[user + 1..].starts_with("USER root\n"),
                "{name}: the step does not run as root"
            );
        }
    }
}

/// The pin is tar 8.0.2, the oldest release that clears every advisory the
/// image scan reports on pnpm's tar, and its checksum is the npm registry's
/// `dist.integrity` for that tarball, as the owner measured it on
/// 2026-12-04, decoded from base64.
#[test]
fn the_pinned_tar_is_8_0_2_and_its_checksum_is_the_registry_s_integrity() {
    assert_eq!(nunki::init::PNPM_TAR, "8.0.2");
    let integrity =
        "1keL/dBVXwzliTinVjILeV/qZ2K3NNVFpg4JM1h3REOUJFamSLZmzVbCJXS6mF91//NwSaCbQ0gqmNwzE+ExCA==";
    let hex: String = base64_decoded(integrity)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(hex.len(), 128);
    assert_eq!(nunki::init::PNPM_TAR_SHA512, hex);
}

/// Played from the Next.js Dockerfile as it ships: a pnpm whose install
/// directory is not where corepack puts it fails the build, loudly.
#[cfg(unix)]
#[test]
fn the_next_image_fails_its_build_when_pnpm_is_not_where_corepack_puts_it() {
    for (name, text) in next_dockerfiles() {
        let (dir, dist) = pnpm_dist();
        std::fs::remove_dir_all(dist.parent().unwrap()).unwrap();
        let (tarball, _) = tar_tarball(dir.path(), TAR_PIN);

        let played = play_tar_step(dir.path(), &tar_step_in(&text), &tarball, "22.12.0", true);

        assert_eq!(played.status, Some(1), "{name}: {}", played.stdout);
        assert!(
            played.stderr.contains("corepack's layout changed"),
            "{name}: {}",
            played.stderr
        );
    }
}

/// Played from the Next.js Dockerfile as it ships: a pnpm that already
/// bundles a tar above the pin keeps it.
#[cfg(unix)]
#[test]
fn the_next_image_never_downgrades_a_tar_above_the_pin() {
    for (name, text) in next_dockerfiles() {
        let (dir, dist) = pnpm_dist();
        npm_package(&dist.join("node_modules/tar"), "tar", "8.0.10");
        npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
        let (tarball, _) = tar_tarball(dir.path(), TAR_PIN);

        let played = play_tar_step(dir.path(), &tar_step_in(&text), &tarball, "22.12.0", true);

        assert_eq!(played.status, Some(0), "{name}: {}", played.stderr);
        assert_eq!(npm_version(&dist.join("node_modules/tar")), "8.0.10");
        assert!(played.curl.is_empty(), "{name}: {}", played.curl);
    }
}

/// Played from the Next.js Dockerfile as it ships, on pnpm 12.16.1's tar
/// 7.5.22: it fetches tar 8.0.2 by its exact name, and a tarball that is not
/// the registry's — this test's stand-in — fails the build and leaves pnpm's
/// tar as it was. The checksum the image holds is the one it checks.
#[cfg(unix)]
#[test]
fn the_next_image_fetches_the_pinned_tar_and_refuses_one_whose_checksum_differs() {
    for (name, text) in next_dockerfiles() {
        let (dir, dist) = pnpm_dist();
        npm_package(&dist.join("node_modules/tar"), "tar", "7.5.22");
        npm_package(&dist.join("node_modules/node-gyp"), "node-gyp", "12.3.0");
        let (tarball, stand_in) = tar_tarball(dir.path(), TAR_PIN);
        assert_ne!(stand_in, nunki::init::PNPM_TAR_SHA512);

        let played = play_tar_step(dir.path(), &tar_step_in(&text), &tarball, "22.12.0", true);

        assert_ne!(played.status, Some(0), "{name}: {}", played.stdout);
        assert!(
            played
                .curl
                .trim_end()
                .ends_with(" https://registry.npmjs.org/tar/-/tar-8.0.2.tgz"),
            "{name}: {}",
            played.curl
        );
        assert_eq!(npm_version(&dist.join("node_modules/tar")), "7.5.22");
    }
}

/// A campaign run under a filter whose outcomes cannot be read for the
/// mutants it chose — here, an `outcomes.json` the tool left empty — measured
/// nothing, and says it could not tell the mutants chosen from the others,
/// rather than reading an empty count as none added.
#[cfg(unix)]
#[test]
fn a_filtered_campaign_whose_outcomes_cannot_be_read_measured_nothing() {
    let name = "src/lib.rs:3:5: replace + with - in other";
    let listing = vec![of_genre(
        "src/lib.rs",
        3,
        "replace + with - in other",
        "BinaryOperator",
    )];
    let names = serde_json::to_string(&[name]).unwrap();
    let (said, why, status, _calls, _ran) = leaky_campaign(
        &listing,
        &[],
        &[],
        &[
            (nunki::mutants::NAMES_ENV, names.as_str()),
            ("STUB_EMPTY_OUTCOMES", "1"),
        ],
    );
    assert_eq!(status, Some(1), "{why}");
    assert!(!nunki::mutants::completed(&said), "{said}");
    assert!(
        why.contains("cannot tell the mutants this campaign chose from the others"),
        "{why}"
    );
}

/// `count` descriptions of mutants of `file`, "replace f<i> -> u8 with 1,
/// missed", whose key the sample of 1/`k` chooses, or does not.
#[cfg(unix)]
fn drawn_at(file: &str, k: u64, chosen: bool, count: usize) -> Vec<String> {
    (0..10_000)
        .map(|i| format!("replace f{i} -> u8 with 1, missed"))
        .filter(|d| key_hash(file, d).is_multiple_of(k) == chosen)
        .take(count)
        .collect()
}

/// The recheck that blocked `followup-fixes`, after the leak: three
/// survivors drawn at 1/8, handed by name with the chain's fraction of 1/8
/// over paths that reach no mutant. The scope lists 3 mutants, fewer than
/// 8, and the draw is still modulo 8: all three are chosen, run and judged,
/// and the campaign says it ran at 1/8 — the fraction its chain's record
/// requires (SPEC 4.4: a recheck runs at the fraction of the campaign it
/// continues). Lowered to 1/3, as it was, the draw held none of them.
#[cfg(unix)]
#[test]
fn survivors_drawn_at_one_in_eight_are_rechecked_at_one_in_eight_though_fewer_than_eight() {
    let descriptions = drawn_at("src/lib.rs", 8, true, 3);
    // At least one of them is off a draw modulo 3: what made the lowered
    // fraction lose it.
    assert!(
        descriptions
            .iter()
            .any(|d| !key_hash("src/lib.rs", d).is_multiple_of(3)),
        "{descriptions:?}"
    );
    let listing: Vec<serde_json::Value> = descriptions
        .iter()
        .enumerate()
        .map(|(i, d)| of_genre("src/lib.rs", 3 + i as u32, d, "FnValue"))
        .collect();
    let names: Vec<String> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let json = serde_json::to_string(&names).unwrap();
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &[],
        &["tests/engine.rs"],
        &[
            (nunki::mutants::NAMES_ENV, json.as_str()),
            (nunki::mutants::SAMPLE_ENV, "8"),
        ],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert_eq!(nunki::mutants::unmeasured(&said), None, "{said}");
    let line = said_ran_at(&said);
    assert_eq!(
        (line["sampled"].as_u64(), line["listed"].as_u64()),
        (Some(8), Some(3)),
        "{said}"
    );
    assert_eq!(ran.len(), 3, "{ran:?}");
    assert_eq!(
        survivors_of(&said),
        names.iter().cloned().collect(),
        "{said}"
    );
    assert_eq!(tallies(&said), (3, 3, 3), "{said}");
}

/// A mutant handed by name that the draw at a handed fraction leaves out is
/// chosen anyway: it is run and judged, and, surviving, printed and
/// counted — never left out to read as one the recheck killed.
#[cfg(unix)]
#[test]
fn a_name_the_draw_at_a_handed_fraction_leaves_out_is_still_run_and_judged() {
    let drawn = drawn_at("src/lib.rs", 8, true, 1);
    let left = drawn_at("src/lib.rs", 8, false, 1);
    let listing = vec![
        of_genre("src/lib.rs", 3, &drawn[0], "FnValue"),
        of_genre("src/lib.rs", 4, &left[0], "FnValue"),
    ];
    let names: Vec<String> = listing
        .iter()
        .map(|m| m["name"].as_str().unwrap().to_string())
        .collect();
    let json = serde_json::to_string(&names).unwrap();
    let (said, why, status, _calls, ran) = leaky_campaign(
        &listing,
        &[],
        &[],
        &[
            (nunki::mutants::NAMES_ENV, json.as_str()),
            (nunki::mutants::SAMPLE_ENV, "8"),
        ],
    );
    assert_eq!(status, Some(0), "{why}");
    assert!(nunki::mutants::completed(&said), "{said}\n{why}");
    assert!(ran.contains(&names[1]), "{ran:?}");
    assert_eq!(
        survivors_of(&said),
        names.iter().cloned().collect(),
        "{said}"
    );
    assert_eq!(tallies(&said), (2, 2, 2), "{said}");
    assert_eq!(said_ran_at(&said)["sampled"].as_u64(), Some(8), "{said}");
}
