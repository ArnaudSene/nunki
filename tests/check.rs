//! `nunki check` (SPEC 4.2): red when a restriction is not held, and always
//! explicit about what it could not establish.

use std::path::{Path, PathBuf};

use nunki::check::{Report, Verdict, collisions, run};
use nunki::project::{Config, Project, ProjectError, ProtectedPaths};

mod common;
use common::serve;

fn config() -> Config {
    Config {
        root: None,
        harness: "claude-code".to_string(),
        forge: vec!["github.com".to_string()],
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
    }
}

/// A project on disk that holds everything, so a test can break one thing.
fn sound(dir: &Path) -> Project {
    let root = dir.join("repo");
    let home = dir.join("nunki");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(home.join(nunki::project::HQ_DIR)).unwrap();
    std::fs::write(root.join(".gitattributes"), "* text=auto eol=lf\n").unwrap();
    // The rules of the place, and the file the harness actually reads.
    std::fs::write(root.join("AGENTS.md"), "# rules\n").unwrap();
    std::fs::write(root.join("CLAUDE.md"), "@AGENTS.md\n").unwrap();
    // And a human who said who they are — otherwise the fixture would read
    // this machine's global git configuration, and be green here and amber
    // on a runner that has none.
    std::fs::write(dir.join("me.yaml"), "name: Alex Martin\n").unwrap();
    Project::at(root, config(), home)
}

fn verdict(report: &Report, what: &str) -> Verdict {
    report
        .checks
        .iter()
        .find(|c| c.what.contains(what))
        .unwrap_or_else(|| panic!("no check about {what:?} in {:?}", report.checks))
        .verdict
        .clone()
}

fn is_red(v: &Verdict) -> bool {
    matches!(v, Verdict::Red(_))
}

fn is_green(v: &Verdict) -> bool {
    matches!(v, Verdict::Green(_))
}

#[test]
fn a_sound_project_is_green_and_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let report = run(&sound(dir.path()));
    assert!(!report.is_red(), "{}", report.render());
    // Named rather than counted: a count says "two" and a name says which,
    // and only the second survives a check being added.
    let unchecked: Vec<&str> = report
        .checks
        .iter()
        .filter(|c| matches!(c.verdict, Verdict::NotChecked(_)))
        .map(|c| c.what.as_str())
        .collect();
    assert_eq!(
        unchecked,
        vec![
            "the account this project spends can authenticate",
            "the coder's allowlist names no forge domain",
        ],
        "{}",
        report.render()
    );
    assert!(report.render().contains("2 could not be checked"));
}

#[test]
fn a_project_without_git_is_red_because_a_slot_is_a_clone() {
    let dir = tempfile::tempdir().unwrap();
    let project = sound(dir.path());
    std::fs::remove_dir_all(project.root.join(".git")).unwrap();
    assert!(is_red(&verdict(&run(&project), "git repository")));
}

#[test]
fn a_missing_hq_is_red_because_the_state_lives_there() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.hq_root = dir.path().join("nowhere");
    assert!(is_red(&verdict(&run(&project), "HQ exists")));
}

#[test]
fn a_windows_drive_under_wsl_is_red() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.root = PathBuf::from("/mnt/c/code/demo");
    let v = verdict(&run(&project), "a container can mount");
    assert!(is_red(&v), "{v:?}");
    match v {
        Verdict::Red(why) => assert!(why.contains("permissions git needs"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_harness_without_an_adapter_is_red() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.config.harness = "some-future-agent".to_string();
    let v = verdict(&run(&project), "harness has an adapter");
    assert!(is_red(&v), "{v:?}");
}

#[test]
fn credentials_inside_the_tree_are_red_because_the_coder_would_read_them() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.config.credentials = Some(project.root.join("secrets"));
    assert!(is_red(&verdict(&run(&project), "credentials live outside")));

    project.config.credentials = Some(dir.path().join("elsewhere"));
    assert!(!is_red(&verdict(
        &run(&project),
        "credentials live outside"
    )));
}

#[test]
fn line_endings_are_red_when_pinned_wrongly_and_unchecked_when_not_pinned() {
    let dir = tempfile::tempdir().unwrap();
    let project = sound(dir.path());

    std::fs::write(project.root.join(".gitattributes"), "*.png binary\n").unwrap();
    assert!(is_red(&verdict(&run(&project), "line endings")));

    // Absent is not a violation: it is something this machine cannot answer
    // for, and saying so is the point.
    std::fs::remove_file(project.root.join(".gitattributes")).unwrap();
    assert!(matches!(
        verdict(&run(&project), "line endings"),
        Verdict::NotChecked(_)
    ));
}

#[test]
fn a_stack_that_names_the_forge_is_red_and_one_that_does_not_is_green() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.config.stacks = vec!["rust".into()];
    let fragment = project.fragment("rust");
    std::fs::create_dir_all(&fragment).unwrap();

    std::fs::write(fragment.join("allow.txt"), "index.crates.io\ngithub.com\n").unwrap();
    let v = verdict(&run(&project), "allowlist for rust");
    assert!(is_red(&v), "{v:?}");

    std::fs::write(
        fragment.join("allow.txt"),
        "# what a build needs\nindex.crates.io\nstatic.crates.io\n",
    )
    .unwrap();
    assert!(!is_red(&verdict(&run(&project), "allowlist for rust")));
}

#[test]
fn a_stack_without_an_allowlist_is_unchecked_not_green() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.config.stacks = vec!["python".into()];
    assert!(matches!(
        verdict(&run(&project), "allowlist for python"),
        Verdict::NotChecked(_)
    ));
}

#[test]
fn paths_that_differ_only_by_case_are_found() {
    // Hand-written names: on a case-insensitive filesystem such a pair
    // cannot be created, which is exactly why it survives a commit made on
    // Linux and breaks the next clone.
    let clashes = collisions(&[
        "src/Main.rs".to_string(),
        "src/lib.rs".to_string(),
        "src/main.rs".to_string(),
    ]);
    assert_eq!(clashes, vec!["src/Main.rs and src/main.rs"]);
    assert!(collisions(&["a".to_string(), "b".to_string()]).is_empty());
}

#[test]
fn an_unchecked_thing_is_never_reported_as_a_pass() {
    let mut report = Report::default();
    report.checks.push(nunki::check::Check {
        what: "something".to_string(),
        verdict: Verdict::NotChecked("no engine here".to_string()),
    });
    let text = report.render();
    assert!(!report.is_red(), "unchecked is not a violation");
    assert!(
        !text.contains("everything checked is held.\n"),
        "it must not read as a clean pass: {text}"
    );
    assert!(text.contains("1 could not be checked"), "{text}");
}

#[test]
fn a_project_is_found_from_anywhere_in_its_repository_and_read_from_its_home() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(
        &root,
        dir.path(),
        "harness: claude-code\nforge: [github.com]\nstacks: [rust]\n",
    );
    let deep = root.join("src").join("engine");
    std::fs::create_dir_all(&deep).unwrap();

    // The repository's top level, the way git finds it.
    let found = Project::find_root(&deep).unwrap();
    assert_eq!(found, std::fs::canonicalize(&root).unwrap());

    let project = Project::open_at(found, home.clone()).unwrap();
    assert_eq!(project.config.harness, "claude-code");
    assert_eq!(project.config.stacks, vec!["rust".to_string()]);
    // Defaulted rather than demanded: a short file is a readable file.
    assert!(
        project
            .config
            .protected_branches
            .contains(&"main".to_string())
    );
    assert_eq!(project.config.bounds.max_volets, 3);
    // Nothing of nunki's is inside the repository: the HQ and the fragments
    // are in the home, and the accounts one level above it.
    assert!(!project.hq_root.starts_with(&project.root));
    assert_eq!(project.hq_root, home.join("hq"));
    assert_eq!(project.fragment("rust"), home.join("stacks/rust"));
    assert_eq!(project.nunki_home(), dir.path().join(".nunki"));
}

#[test]
fn a_directory_outside_any_repository_is_not_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let err = Project::find_root(dir.path()).unwrap_err();
    assert!(matches!(err, ProjectError::NotARepository(_)), "{err}");
    assert!(err.to_string().contains("git repository"), "{err}");
}

/// "git says there is no repository here" and "git could not run at all" are
/// different sentences, and they send a human to different places.
///
/// When macOS refuses git the right to read its working directory, reporting
/// "not inside a git repository" sends a human hunting for a problem that is
/// not there: the repository exists, git simply could not look at it.
#[test]
fn a_git_that_could_not_answer_is_not_a_missing_repository() {
    let err = Project::find_root(Path::new("/nonexistent-for-nunki/deeper")).unwrap_err();
    match &err {
        ProjectError::GitSilent { said, .. } => {
            assert!(!said.is_empty(), "git's own words are carried: {err}")
        }
        other => panic!("git could not run here, and that is what it must say: {other:?}"),
    }
    assert!(err.to_string().contains("git could not answer"), "{err}");
}

#[test]
fn a_repository_nunki_was_never_given_says_which_file_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, dir.path(), "harness: claude-code\n");
    std::fs::remove_file(home.join("nunki.yaml")).unwrap();

    let err = Project::open_at(root, home).unwrap_err();
    assert!(matches!(err, ProjectError::NotAProject { .. }), "{err}");
    assert!(err.to_string().contains("nunki.yaml"), "{err}");
    assert!(err.to_string().contains("nunki init"), "{err}");
}

#[test]
fn a_malformed_config_names_the_file_and_the_reason() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, dir.path(), "harness: [not, a, string]\n");
    let err = Project::open_at(root, home).unwrap_err();
    assert!(matches!(err, ProjectError::Invalid(..)), "{err}");
    assert!(err.to_string().contains("nunki.yaml"), "{err}");
}

/// `mutation_threshold` is a whole percentage from 1 to 100, refused outside
/// it when `nunki.yaml` is read rather than clamped: 0 would pass a campaign
/// that killed nothing, and above 100 nothing could pass. Both edges are
/// accepted, and an absent value is 80.
#[test]
fn a_mutation_threshold_outside_one_to_a_hundred_is_refused_when_the_config_is_read() {
    let open = |body: &str| {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        let home = common::project_home(&root, dir.path(), body);
        Project::open_at(root, home)
    };
    for bad in ["0", "101", "-5"] {
        let err = open(&format!(
            "harness: claude-code\nmutation_threshold: {bad}\n"
        ))
        .unwrap_err();
        assert!(matches!(err, ProjectError::Invalid(..)), "{bad}: {err}");
        assert!(err.to_string().contains("nunki.yaml"), "{bad}: {err}");
        assert!(
            err.to_string().contains("mutation_threshold"),
            "{bad}: {err}"
        );
    }
    for edge in [1, 100] {
        let project = open(&format!(
            "harness: claude-code\nmutation_threshold: {edge}\n"
        ))
        .unwrap();
        assert_eq!(project.config.mutation_threshold, edge);
    }
    let project = open("harness: claude-code\n").unwrap();
    assert_eq!(project.config.mutation_threshold, 80);
    assert_eq!(project.config.rigor, None);
}

/// `mutation_jobs` is a whole number of at least 1, refused otherwise when
/// `nunki.yaml` is read, with the rule in the message: 0 would be a campaign
/// that runs nothing, and a fraction or a word is not a number of jobs.
/// Absent, it is the measured default.
#[test]
fn mutation_jobs_other_than_a_whole_number_of_at_least_one_is_refused_when_the_config_is_read() {
    let open = |body: &str| {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        let home = common::project_home(&root, dir.path(), body);
        Project::open_at(root, home)
    };
    for bad in ["0", "-2", "1.5", "four", "\"4\"", "4294967296", "[4]", "~"] {
        let err = open(&format!("harness: claude-code\nmutation_jobs: {bad}\n")).unwrap_err();
        assert!(matches!(err, ProjectError::Invalid(..)), "{bad}: {err}");
        assert!(err.to_string().contains("nunki.yaml"), "{bad}: {err}");
        assert!(
            err.to_string()
                .contains("mutation_jobs is a whole number of at least 1")
                || err
                    .to_string()
                    .contains("mutation_jobs as a whole number of at least 1"),
            "{bad}: {err}"
        );
    }
    for good in [1, 2, 64] {
        let project = open(&format!("harness: claude-code\nmutation_jobs: {good}\n")).unwrap();
        assert_eq!(project.config.mutation_jobs, Some(good));
        assert_eq!(project.config.jobs(), good);
    }
    let project = open("harness: claude-code\n").unwrap();
    assert_eq!(project.config.mutation_jobs, None);
    assert_eq!(project.config.jobs(), nunki::project::DEFAULT_MUTATION_JOBS);
    // The measured default: one mutant at a time, in place.
    assert_eq!(nunki::project::DEFAULT_MUTATION_JOBS, 1);
}

/// The home is named after the repository's directory, so two repositories
/// with the same name reach the same home. The second is refused rather than
/// handed the first one's configuration, HQ and missions.
#[test]
fn a_home_belongs_to_one_repository_and_refuses_another_of_the_same_name() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("a").join("repo");
    let home = common::project_home(&first, dir.path(), "harness: claude-code\n");
    let second = dir.path().join("b").join("repo");
    std::fs::create_dir_all(&second).unwrap();

    assert!(Project::open_at(first, home.clone()).is_ok());
    let err = Project::open_at(second, home).unwrap_err();
    assert!(matches!(err, ProjectError::ClaimedBy { .. }), "{err}");
    assert!(err.to_string().contains("rename"), "{err}");

    // And a file that names no repository at all is not taken as anyone's.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, dir.path(), "harness: claude-code\n");
    std::fs::write(home.join("nunki.yaml"), "harness: claude-code\n").unwrap();
    let err = Project::open_at(root, home).unwrap_err();
    assert!(matches!(err, ProjectError::Unclaimed { .. }), "{err}");
    assert!(err.to_string().contains("root:"), "{err}");
}

/// A project set up before the configuration left the repository is said to
/// be one, with the moves to make, and nothing is moved for the human.
#[test]
fn the_old_layout_is_named_with_the_moves_to_make() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    let home = common::project_home(&root, dir.path(), "harness: claude-code\n");

    // The configuration still in the tree.
    std::fs::rename(home.join("nunki.yaml"), root.join("nunki.yaml")).unwrap();
    let err = Project::open_at(root.clone(), home.clone()).unwrap_err();
    assert!(matches!(err, ProjectError::ConfigInTheTree { .. }), "{err}");
    assert!(err.to_string().contains(".nunki/stacks/"), "{err}");
    assert!(root.join("nunki.yaml").is_file(), "nothing was moved");

    // The HQ at the top of the home.
    std::fs::rename(root.join("nunki.yaml"), home.join("nunki.yaml")).unwrap();
    std::fs::remove_dir_all(home.join("hq")).unwrap();
    std::fs::create_dir_all(home.join("state")).unwrap();
    let err = Project::open_at(root, home.clone()).unwrap_err();
    assert!(matches!(err, ProjectError::FlatHq { .. }), "{err}");
    assert!(home.join("state").is_dir(), "nothing was moved");
}

#[test]
fn a_report_holding_a_violation_is_red_and_says_how_many() {
    let mut report = Report::default();
    report.checks.push(nunki::check::Check {
        what: "something".to_string(),
        verdict: Verdict::Green("fine".to_string()),
    });
    assert!(!report.is_red());

    report.checks.push(nunki::check::Check {
        what: "something else".to_string(),
        verdict: Verdict::Red("not held".to_string()),
    });
    assert!(report.is_red(), "a Red must make the whole report red");
    assert!(
        report.render().contains("1 restriction(s) not held"),
        "{}",
        report.render()
    );
}

/// The verb itself, through the binary: what a human runs, and what a script
/// reads — the exit code.
#[test]
fn the_verb_exits_non_zero_when_a_restriction_is_not_held() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    // A project whose rules Claude Code would not read: a CLAUDE.md of its
    // own in front of AGENTS.md, with no import.
    common::project_home(&root, dir.path(), "harness: claude-code\n");
    std::fs::write(root.join("AGENTS.md"), "# rules\n").unwrap();
    std::fs::write(root.join("CLAUDE.md"), "# my own\n").unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_nunki"))
        .env("HOME", dir.path())
        .args(["-C"])
        .arg(&root)
        .arg("check")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("RED"), "{text}");
    assert_eq!(
        out.status.code(),
        Some(1),
        "a red check must fail a script, not just print: {text}"
    );

    // And a directory that is no project at all says so on stderr, without
    // pretending to have checked anything.
    let elsewhere = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_nunki"))
        .env("HOME", dir.path())
        .args(["-C"])
        .arg(elsewhere.path())
        .arg("check")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        out.stdout.is_empty(),
        "nothing was checked, so nothing is reported"
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("git repository"),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// nunki orchestrates nunki: the first project the tool checks is the
/// one whose rules it enforces.
///
/// With a home of its own. The first version of this test read the
/// developer's, where the HQ happens to exist — so it was green here and red
/// on both CI runners, having asserted something about the machine rather
/// than about the repository.
#[test]
fn the_verb_is_green_on_this_very_repository_but_for_the_forge_token_of_a_home_of_its_own() {
    let root = std::fs::canonicalize(env!("CARGO_MANIFEST_DIR")).unwrap();
    let home = tempfile::tempdir().unwrap();
    // This repository's configuration is not in it, like any project's: the
    // test opens a session for it and gives it one, in the home that session
    // names.
    let id = nunki::sessions::open(&home.path().join(".nunki"), &root).unwrap();
    let project_home = home.path().join(".nunki").join(id);
    std::fs::create_dir_all(project_home.join("hq")).unwrap();
    std::fs::create_dir_all(project_home.join("stacks/rust")).unwrap();
    std::fs::write(
        project_home.join("nunki.yaml"),
        format!(
            "root: {}\n\
             harness: claude-code\n\
             forge: [github.com]\n\
             stacks: [rust]\n\
             protected_branches: [main, dev]\n\
             forge_protection: forge\n",
            root.display()
        ),
    )
    .unwrap();
    // The whole fragment, as `nunki init` writes it today: a fragment
    // missing its files, or holding an older nunki's, is red.
    for (name, body, _) in nunki::init::fragment("rust") {
        std::fs::write(project_home.join("stacks/rust").join(name), body).unwrap();
    }
    // And a machine that has filled the stack's advisory database, which no
    // `init` can do for it: without it the check is red, and rightly (#165).
    std::fs::create_dir_all(home.path().join(".cargo/advisory-db")).unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_nunki"))
        .env("HOME", home.path())
        .args(["-C"])
        .arg(&root)
        .arg("check")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // A home of its own holds no forge token, and the project's token is a
    // prerequisite (SPEC 4.2, `nunki push`): that line is red, rightly, and
    // a made-up one would send this test to the real forge. That line, and
    // the toolchain's while the repository pins none — no other.
    let red: Vec<&str> = text.lines().filter(|l| l.starts_with("RED ")).collect();
    if root.join("rust-toolchain.toml").is_file() {
        assert_eq!(red, ["RED the project's forge token"], "{text}");
    } else {
        assert_eq!(
            red,
            [
                "RED the project's forge token",
                "RED the rust image follows the versions the repository pins"
            ],
            "{text}"
        );
        assert!(
            text.contains("RUST_VERSION: nothing exact")
                && text.contains("pin an exact version in one of rust-toolchain.toml"),
            "{text}"
        );
    }
    assert!(text.contains("the coder's allowlist for rust"), "{text}");
    // The container probes are named as not run, never silently skipped.
    assert!(text.contains("could not be checked"), "{text}");
    // And the forge is part of the verb, not only of the library. This
    // repository lets the forge hold the rule, and a home of its own has no
    // token to ask it with: every protected branch is named as not
    // checked, and why — never read off the forge from a test, never red on its own lines.
    assert!(
        text.contains("--  main is protected on the forge"),
        "not checked, and said so: {text}"
    );
    // Why it was not checked depends on the clone this runs in, and the
    // test must not assume one. A clone of GitHub — a developer's, CI's —
    // has a forge to ask and no token to ask it with. A nunki slot's
    // `origin` is the path it was cloned from, which no adapter speaks for.
    // Asserting the first everywhere was asserting something about the
    // machine again, and it was red in every slot nunki gates this
    // repository in.
    let why = match std::process::Command::new("git")
        .arg("-C")
        .arg(env!("CARGO_MANIFEST_DIR"))
        .args(["remote", "get-url", "origin"])
        .output()
    {
        Ok(out) if out.status.success() => {
            if String::from_utf8_lossy(&out.stdout).contains("github.com") {
                "there is no forge token at"
            } else {
                "the remote is on a forge nunki has no adapter for"
            }
        }
        _ => "has no `origin` remote",
    };
    assert!(text.contains(why), "expected {why:?}: {text}");
}

/// A home is one directory under `~/.nunki/`, named by the session's
/// identifier, and the HQ is a directory of that home rather than its top.
#[test]
fn the_home_holds_the_hq_and_sits_under_nunkis_own_directory() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("some-project");
    let home = common::project_home(&root, dir.path(), "harness: claude-code\n");

    assert_eq!(home.parent(), Some(dir.path().join(".nunki").as_path()));
    assert_ne!(
        home.file_name().unwrap(),
        "some-project",
        "a home is named by its session, not by the repository's directory"
    );

    let project = Project::at(root, config(), home.clone());
    assert_eq!(project.hq_root, home.join("hq"));
    assert_eq!(project.nunki_home(), dir.path().join(".nunki"));
}

/// The harness starts outside the tree, where nunki links the tree's
/// AGENTS.md and nothing else (SPEC 4.1, 4.3): the rules reach it whatever
/// CLAUDE.md the tree holds, and a CLAUDE.md can no longer stand in front of
/// them. What such a file says beyond the import never reaches an agent,
/// and that is amber — held, and something to look at — never red.
#[test]
fn the_rules_reach_the_harness_from_where_it_starts_whatever_claude_md_says() {
    let dir = tempfile::tempdir().unwrap();
    let project = sound(dir.path());
    let root = project.root.clone();
    let rules = || verdict(&run(&project), "rules of the place");

    // The import nunki init writes: nothing is lost, and the rules reach the
    // harness through its start directory.
    let green = rules();
    assert!(is_green(&green), "{green:?}");
    assert!(format!("{green:?}").contains("/nunki/start"), "{green:?}");

    // A CLAUDE.md of the project's own: no agent reads it, and the rules
    // still reach the harness.
    std::fs::write(root.join("CLAUDE.md"), "# my own\n").unwrap();
    let amber = rules();
    assert!(matches!(amber, Verdict::Amber(_)), "{amber:?}");
    assert!(format!("{amber:?}").contains("CLAUDE.md"), "{amber:?}");
    assert!(format!("{amber:?}").contains("/nunki/start"), "{amber:?}");
    // Importing it and saying more: what it says more is still unread.
    std::fs::write(root.join("CLAUDE.md"), "# my own\n@AGENTS.md\n").unwrap();
    assert!(matches!(rules(), Verdict::Amber(_)), "{:?}", rules());
    std::fs::remove_file(root.join("CLAUDE.md")).unwrap();
    assert!(is_green(&rules()), "{:?}", rules());

    // The one under `.claude/`, and the personal one, tracked or not: no
    // agent reads either.
    std::fs::create_dir_all(root.join(".claude")).unwrap();
    std::fs::write(root.join(".claude/CLAUDE.md"), "# my own\n").unwrap();
    let amber = rules();
    assert!(matches!(amber, Verdict::Amber(_)), "{amber:?}");
    assert!(
        format!("{amber:?}").contains(".claude/CLAUDE.md"),
        "{amber:?}"
    );
    std::fs::write(root.join(".claude/CLAUDE.md"), "@../AGENTS.md\n").unwrap();
    assert!(is_green(&rules()), "{:?}", rules());
    std::fs::remove_dir_all(root.join(".claude")).unwrap();
    std::fs::write(root.join("CLAUDE.local.md"), "# mine\n").unwrap();
    let amber = rules();
    assert!(matches!(amber, Verdict::Amber(_)), "{amber:?}");
    assert!(
        format!("{amber:?}").contains("CLAUDE.local.md"),
        "{amber:?}"
    );
    std::fs::remove_file(root.join("CLAUDE.local.md")).unwrap();

    // A link to AGENTS.md says nothing more; a link to anything else does.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("AGENTS.md", root.join("CLAUDE.md")).unwrap();
        assert!(is_green(&rules()), "{:?}", rules());
        std::fs::remove_file(root.join("CLAUDE.md")).unwrap();
        std::fs::write(root.join("OTHER.md"), "# elsewhere\n").unwrap();
        std::os::unix::fs::symlink("OTHER.md", root.join("CLAUDE.md")).unwrap();
        assert!(matches!(rules(), Verdict::Amber(_)), "{:?}", rules());
        std::fs::remove_file(root.join("CLAUDE.md")).unwrap();
    }

    // No AGENTS.md: the project states no rules of its own, and what nunki
    // asks of its agents reaches them in their role prompt — unless a
    // CLAUDE.md says something, which no agent reads.
    std::fs::remove_file(root.join("AGENTS.md")).unwrap();
    let green = rules();
    assert!(is_green(&green), "{green:?}");
    assert!(format!("{green:?}").contains("role prompt"), "{green:?}");
    std::fs::write(root.join("CLAUDE.md"), "# my own\n").unwrap();
    assert!(matches!(rules(), Verdict::Amber(_)), "{:?}", rules());
}

/// A harness nunki has no adapter for: whether the rules reach it is not
/// known, and said so.
#[test]
fn the_rules_of_a_harness_without_an_adapter_are_not_checked() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = sound(dir.path());
    project.config.harness = "codex".to_string();
    let verdict = verdict(&run(&project), "rules of the place");
    assert!(matches!(verdict, Verdict::NotChecked(_)), "{verdict:?}");
}

#[test]
fn the_account_a_project_spends_is_checked_not_assumed() {
    use nunki::account::{Account, Accounts};

    let dir = tempfile::tempdir().unwrap();
    let project = sound(dir.path());
    let nunki_home = project.nunki_home();

    // Nothing declared: something to do, not something broken.
    let v = verdict(&run(&project), "can authenticate");
    assert!(matches!(v, Verdict::NotChecked(_)), "{v:?}");

    let write_index = |index: &Accounts| {
        std::fs::write(
            nunki_home.join("accounts.yaml"),
            nunki::yaml::to_string(index).unwrap(),
        )
        .unwrap()
    };
    let account = |harness: &str, file: &str| Account {
        harness: harness.to_string(),
        token_file: std::path::PathBuf::from(file),
        note: None,
    };

    // Declared, but no token yet: still something to do, with the command.
    write_index(&Accounts {
        accounts: [(
            "perso".to_string(),
            account("claude-code", "accounts/perso"),
        )]
        .into_iter()
        .collect(),
        default: None,
    });
    match verdict(&run(&project), "can authenticate") {
        Verdict::NotChecked(why) => assert!(why.contains("claude setup-token"), "{why}"),
        other => panic!("{other:?}"),
    }

    // A token that authenticates another harness is refused rather than
    // passed along to fail inside a container.
    write_index(&Accounts {
        accounts: [("openai".to_string(), account("codex", "accounts/openai"))]
            .into_iter()
            .collect(),
        default: None,
    });
    assert!(is_red(&verdict(&run(&project), "can authenticate")));

    // The real thing, with the right harness and a private file.
    write_index(&Accounts {
        accounts: [(
            "perso".to_string(),
            account("claude-code", "accounts/perso"),
        )]
        .into_iter()
        .collect(),
        default: None,
    });
    std::fs::create_dir_all(nunki_home.join("accounts")).unwrap();
    let token = nunki_home.join("accounts/perso");
    std::fs::write(&token, "sk-ant-oat-example\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Readable by others is not good enough for a secret.
        std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(is_red(&verdict(&run(&project), "can authenticate")));
        std::fs::set_permissions(&token, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    assert!(!is_red(&verdict(&run(&project), "can authenticate")));
}

// --- the forge's own protection (SPEC 4.1 bis) ------------------------------

/// A real repository whose `origin` reads as GitHub, protecting two branches.
fn on_github(dir: &Path, remote: &str) -> Project {
    let root = dir.join("repo");
    let home = dir.join("nunki");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(home.join(nunki::project::HQ_DIR)).unwrap();
    for args in [vec!["init", "-q"], vec!["remote", "add", "origin", remote]] {
        assert!(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(&args)
                .status()
                .unwrap()
                .success()
        );
    }
    Project::at(
        root,
        Config {
            protected_branches: vec!["main".to_string(), "dev".to_string()],
            ..config()
        },
        home,
    )
}

/// The project's own token, in its home (`~/.nunki/<id>/forge-token`).
fn with_token(project: &Project) {
    std::fs::create_dir_all(&project.home).unwrap();
    common::write_token(
        &project.home.join(nunki::forge::TOKEN_FILE),
        "tok-project\n",
    );
}

/// The machine-wide file every project used to share, `~/.nunki/forge-token`.
fn with_retired_token(project: &Project) -> std::path::PathBuf {
    let at = project.nunki_home().join(nunki::forge::TOKEN_FILE);
    std::fs::write(&at, "tok-retired\n").unwrap();
    at
}

/// What the check says on its forge-token line.
fn token_line(report: &Report) -> Verdict {
    let lines: Vec<&Verdict> = report
        .checks
        .iter()
        .filter(|c| c.what == nunki::check::FORGE_TOKEN)
        .map(|c| &c.verdict)
        .collect();
    assert_eq!(lines.len(), 1, "one line for the token: {lines:?}");
    lines[0].clone()
}

fn red_reason(verdict: Verdict) -> String {
    match verdict {
        Verdict::Red(why) => why,
        other => panic!("the token line is not red: {other:?}"),
    }
}

/// Every protected branch is named as not checked, for want of a token, and
/// none is asked: the api here is unreachable, and an asked forge would
/// have answered "the forge did not say".
fn branches_not_asked_for_want_of_a_token(report: &Report, at: &Path) {
    let verdicts = forge_verdicts(report);
    assert_eq!(verdicts.len(), 2, "{verdicts:?}");
    for (what, verdict) in verdicts {
        match verdict {
            Verdict::NotChecked(why) => {
                assert!(
                    why.contains(&format!("there is no forge token at {}", at.display())),
                    "{what}: {why}"
                );
                assert!(!why.contains("did not say"), "the forge was asked: {why}");
            }
            other => panic!("{what}: {other:?}"),
        }
    }
}

/// The project's token is a prerequisite (SPEC 4.2, `nunki push`): with no
/// file, or an empty one, the check is red on its token line with the
/// refusal `nunki push` gives — the project's path, the permissions, a file
/// readable by its owner only — and names no retired file it has not seen.
#[test]
fn without_the_projects_token_the_check_is_red_and_names_the_projects_path() {
    let dir = tempfile::tempdir().unwrap();
    let project = on_github(dir.path(), "https://github.com/o/r.git");
    let ours = project.home.join(nunki::forge::TOKEN_FILE);

    for contents in [None, Some(" \n")] {
        if let Some(text) = contents {
            common::write_token(&ours, text);
        }
        let mut report = Report::default();
        nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);

        let why = red_reason(token_line(&report));
        assert!(
            why.contains(&format!("no forge token at {}", ours.display())),
            "{contents:?}: {why}"
        );
        assert!(
            why.contains(nunki::forge::PERMISSIONS),
            "{contents:?}: {why}"
        );
        assert!(
            why.contains("readable by its owner only"),
            "{contents:?}: {why}"
        );
        assert!(!why.contains("no longer read"), "{contents:?}: {why}");
        assert!(report.is_red());
        branches_not_asked_for_want_of_a_token(&report, &ours);
    }
}

/// With only the machine-wide `~/.nunki/forge-token` — holding a token — the
/// check is red all the same: that token is not read, the forge is not asked,
/// and the line names the file as no longer read, never what it holds. One
/// left in the project's HQ is not read either.
#[test]
fn with_the_machine_wide_token_alone_the_check_is_red_and_names_that_file() {
    let dir = tempfile::tempdir().unwrap();
    let project = on_github(dir.path(), "https://github.com/o/r.git");
    let retired = with_retired_token(&project);
    std::fs::write(
        project.hq_root.join(nunki::forge::TOKEN_FILE),
        "tok-in-the-hq\n",
    )
    .unwrap();
    let ours = project.home.join(nunki::forge::TOKEN_FILE);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);

    let why = red_reason(token_line(&report));
    assert!(
        why.contains(&format!("no forge token at {}", ours.display())),
        "{why}"
    );
    assert!(
        why.contains(&format!("{} is no longer read", retired.display())),
        "{why}"
    );
    assert!(!why.contains("tok-"), "a token reached the report: {why}");
    branches_not_asked_for_want_of_a_token(&report, &ours);
}

/// A token file others can read makes the check red on its token line with
/// the reason `nunki push` refuses with, and the forge is not asked with it.
/// 0600 is green (`the_projects_token_is_green_and_never_shown`).
#[cfg(unix)]
#[test]
fn a_token_others_can_read_makes_the_check_red_with_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    for mode in [0o640, 0o604, 0o644] {
        let dir = tempfile::tempdir().unwrap();
        let project = on_github(dir.path(), "https://github.com/o/r.git");
        with_token(&project);
        let at = project.home.join(nunki::forge::TOKEN_FILE);
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(mode)).unwrap();

        let mut report = Report::default();
        nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);

        let why = red_reason(token_line(&report));
        assert!(
            why.contains(&format!("{} has mode {mode:04o}", at.display())),
            "{why}"
        );
        assert!(why.contains("others can read"), "{why}");
        assert!(
            why.contains(&format!("`chmod 600 {}`", at.display())),
            "{why}"
        );
        assert!(!why.contains("tok-"), "{why}");
        for (what, verdict) in forge_verdicts(&report) {
            match verdict {
                Verdict::NotChecked(said) => assert!(
                    said.contains(&format!("the forge token at {} is refused", at.display())),
                    "{what}: {said}"
                ),
                other => panic!("{what}: {other:?}"),
            }
        }
    }
}

/// `by_hand` is about who keeps the branches, not about the token: a push
/// needs one all the same, so its absence is red there too.
#[test]
fn by_hand_does_not_excuse_a_missing_token() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = on_github(dir.path(), "https://github.com/o/r.git");
    project.config.forge_protection = nunki::project::ForgeProtection::ByHand;

    let mut report = Report::default();
    nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);

    let why = red_reason(token_line(&report));
    assert!(why.contains("no forge token at"), "{why}");
}

/// With the project's token, the line is green and says where it is — never
/// what it holds.
#[test]
fn the_projects_token_is_green_and_never_shown() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = on_github(dir.path(), "https://github.com/o/r.git");
    project.config.forge_protection = nunki::project::ForgeProtection::ByHand;
    with_token(&project);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);

    match token_line(&report) {
        Verdict::Green(said) => {
            let at = project.home.join(nunki::forge::TOKEN_FILE);
            assert!(said.contains(&at.display().to_string()), "{said}");
            assert!(!said.contains("tok-"), "{said}");
        }
        other => panic!("{other:?}"),
    }
    assert!(!report.is_red());
}

fn forge_verdicts(report: &Report) -> Vec<(String, Verdict)> {
    report
        .checks
        .iter()
        .filter(|c| c.what.ends_with("is protected on the forge"))
        .map(|c| (c.what.clone(), c.verdict.clone()))
        .collect()
}

/// A protected branch is green, an unprotected one is red — the forge would
/// take the push, and gate 2 is left alone — and each question goes to the
/// branch itself, with the project's token.
#[test]
fn the_forge_is_asked_branch_by_branch_and_an_unprotected_one_is_red() {
    let dir = tempfile::tempdir().unwrap();
    let project = on_github(dir.path(), "https://github.com/o/r.git");
    with_token(&project);
    let (api, server) = serve(vec![
        (200, r#"{"name":"main","protected":true}"#),
        (200, r#"{"name":"dev","protected":false}"#),
    ]);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, &api, &mut report);
    let verdicts = forge_verdicts(&report);

    assert!(matches!(&verdicts[0].1, Verdict::Green(_)), "{verdicts:?}");
    match &verdicts[1].1 {
        Verdict::Red(why) => assert!(why.contains("gate 2"), "{why}"),
        other => panic!("{other:?}"),
    }
    assert!(report.is_red());

    let seen = server.join().unwrap();
    assert!(
        seen[0].starts_with("GET /repos/o/r/branches/main "),
        "{}",
        seen[0]
    );
    assert!(
        seen[1].starts_with("GET /repos/o/r/branches/dev "),
        "{}",
        seen[1]
    );
    assert!(
        seen.iter().all(|r| r
            .to_ascii_lowercase()
            .contains("authorization: bearer tok-project")),
        "{seen:?}"
    );
}

/// Measured on GitHub: a missing branch answers 404 "Branch not found", and a
/// repository the token cannot see answers 404 "Not Found". The first is
/// about the branch; the second is the forge declining to say — and reading
/// it as either green or red would be inventing an answer.
#[test]
fn a_404_is_an_absent_branch_only_when_the_forge_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let project = on_github(dir.path(), "https://github.com/o/r.git");
    with_token(&project);
    let (api, server) = serve(vec![
        (404, r#"{"message":"Branch not found","status":"404"}"#),
        (404, r#"{"message":"Not Found","status":"404"}"#),
    ]);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, &api, &mut report);
    server.join().unwrap();
    let verdicts = forge_verdicts(&report);

    match &verdicts[0].1 {
        Verdict::NotChecked(why) => assert!(why.contains("does not exist"), "{why}"),
        other => panic!("{other:?}"),
    }
    match &verdicts[1].1 {
        Verdict::NotChecked(why) => {
            assert!(why.contains("404") && why.contains("Not Found"), "{why}");
            assert!(!why.contains("does not exist"), "{why}");
        }
        other => panic!("{other:?}"),
    }
    assert!(!report.is_red());
}

/// `by_hand` asks nothing, even with a credential on a GitHub remote: every
/// branch is named as held by hand, and the check is not red. The api here
/// is unreachable, so a forge actually asked would answer "the forge did not
/// say" instead.
#[test]
fn by_hand_asks_no_forge_and_names_every_branch_as_held_by_hand() {
    let dir = tempfile::tempdir().unwrap();
    let mut project = on_github(dir.path(), "https://github.com/o/r.git");
    project.config.forge_protection = nunki::project::ForgeProtection::ByHand;
    with_token(&project);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);
    let verdicts = forge_verdicts(&report);

    assert_eq!(verdicts.len(), 2, "{verdicts:?}");
    for (_, verdict) in &verdicts {
        match verdict {
            Verdict::NotChecked(why) => assert!(why.contains("by_hand"), "{why}"),
            other => panic!("{other:?}"),
        }
    }
    assert!(!report.is_red());
}

/// The field reads from `nunki.yaml` as written there, and is `forge` when
/// absent — the default asks the forge.
#[test]
fn forge_protection_reads_from_the_file_and_defaults_to_the_forge() {
    use nunki::project::ForgeProtection;
    let base = "harness: claude-code\n";
    let absent: Config = nunki::yaml::from_str(base).unwrap();
    assert_eq!(absent.forge_protection, ForgeProtection::Forge);
    let by_hand: Config =
        nunki::yaml::from_str(&format!("{base}forge_protection: by_hand\n")).unwrap();
    assert_eq!(by_hand.forge_protection, ForgeProtection::ByHand);
}

/// A remote on a forge nunki has no adapter for is named as such, and no
/// forge is asked.
#[test]
fn a_remote_off_github_is_not_asked_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let project = on_github(dir.path(), "git@gitlab.com:team/thing.git");
    with_token(&project);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);
    for (_, verdict) in forge_verdicts(&report) {
        match verdict {
            Verdict::NotChecked(why) => {
                assert!(why.contains("no adapter for"), "{why}");
                assert!(why.contains("git@gitlab.com:team/thing.git"), "{why}");
            }
            other => panic!("{other:?}"),
        }
    }
}

/// A remote off GitHub whose URL carries a credential is named without it:
/// `nunki check` prints what it says, and the human's token is not for
/// their terminal.
#[test]
fn a_remote_off_github_is_named_without_its_credential() {
    let dir = tempfile::tempdir().unwrap();
    let project = on_github(
        dir.path(),
        &common::with_userinfo("https", "user:ghp_secret", "github.com.example.org/o/r.git"),
    );
    with_token(&project);

    let mut report = Report::default();
    nunki::check::forge_protection(&project, "http://127.0.0.1:9", &mut report);
    let verdicts = forge_verdicts(&report);
    assert!(!verdicts.is_empty(), "{report:?}");
    for (_, verdict) in verdicts {
        match verdict {
            Verdict::NotChecked(why) => {
                assert!(why.contains("no adapter for"), "{why}");
                assert!(
                    why.contains("(https://github.com.example.org/o/r.git)"),
                    "{why}"
                );
                assert!(!why.contains("ghp_secret"), "{why}");
            }
            other => panic!("{other:?}"),
        }
    }
}

/// A project whose rust fragment reads its versions, with a Dockerfile to
/// read them into.
fn with_versions(dir: &Path, dockerfile: &str) -> Project {
    let mut project = sound(dir);
    project.config.stacks = vec!["rust".into()];
    let fragment = project.fragment("rust");
    std::fs::create_dir_all(&fragment).unwrap();
    std::fs::write(
        fragment.join(nunki::versions::FILE),
        "require: RUST_VERSION\n\
         RUST_VERSION rust-toolchain.toml toolchain.channel\n\
         RUST_TARGETS rust-toolchain.toml toolchain.targets\n",
    )
    .unwrap();
    std::fs::write(fragment.join("Dockerfile"), dockerfile).unwrap();
    std::fs::write(
        project.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.98.0\"\n",
    )
    .unwrap();
    project
}

/// A fragment written before nunki read versions reads one its Dockerfile
/// does not declare: the image would keep its default while the repository
/// pins another, and that is red, with the way out named.
#[test]
fn a_version_the_dockerfile_does_not_declare_is_red() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_versions(dir.path(), "FROM debian\nARG RUST_VERSION=stable\n");
    match verdict(&run(&project), "follows the versions") {
        Verdict::Red(why) => {
            assert!(why.contains("RUST_TARGETS"), "{why}");
            assert!(!why.contains("RUST_VERSION,"), "{why}");
            assert!(why.contains("nunki init --refresh"), "{why}");
        }
        other => panic!("{other:?}"),
    }
}

/// Declared, it is green and says what it read — and what it left to the
/// Dockerfile, which is not the same thing as reading it.
#[test]
fn a_declared_version_is_green_and_says_what_it_read() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_versions(
        dir.path(),
        "ARG RUST_VERSION=stable\nARG RUST_TARGETS=\nFROM debian\n",
    );
    match verdict(&run(&project), "follows the versions") {
        Verdict::Green(said) => {
            assert!(said.contains("RUST_VERSION=1.98.0"), "{said}");
            assert!(said.contains("RUST_TARGETS unpinned"), "{said}");
        }
        other => panic!("{other:?}"),
    }
}

/// A fragment with no `versions.txt` is not a pass: nobody asked the
/// repository what it pins, and nothing says what it must. Red, with the
/// procedure that brings the fragment up to date — no longer "not checked",
/// which let a launch go on a toolchain nobody chose.
#[test]
fn a_fragment_without_versions_is_red_and_names_the_refresh() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_versions(dir.path(), "ARG RUST_VERSION\nARG RUST_TARGETS\n");
    std::fs::remove_file(project.fragment("rust").join(nunki::versions::FILE)).unwrap();
    match verdict(&run(&project), "follows the versions") {
        Verdict::Red(why) => {
            assert!(why.contains("versions.txt is missing"), "{why}");
            assert!(why.contains("nunki init --refresh"), "{why}");
        }
        other => panic!("{other:?}"),
    }
}

/// A stand-in for the container engine that answers `image inspect` the way
/// Docker does, so what nunki reads off an image is tested without one.
fn engine(dir: &Path, answer: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("engine");
    std::fs::write(&bin, format!("#!/bin/sh\n{answer}\n")).unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin.to_string_lossy().into_owned()
}

/// What the image was built with against what the repository pins now: the
/// check a human runs, and the one a launch refuses on.
#[test]
fn an_image_built_for_another_toolchain_is_red_and_the_same_one_green() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_versions(
        dir.path(),
        "ARG RUST_VERSION=stable\nARG RUST_TARGETS=\nFROM debian\n",
    );
    let cases = [
        (
            r#"echo '{"nunki.versions":"RUST_VERSION=1.97.0"}'"#,
            Some("\"1.97.0\""),
        ),
        (r#"echo '{"nunki.versions":"RUST_VERSION=1.98.0"}'"#, None),
        // Built before nunki recorded anything: what it carries is unknown.
        (
            r#"echo '{"maintainer":"someone"}'"#,
            Some("before nunki recorded"),
        ),
        (r#"echo null"#, Some("before nunki recorded")),
    ];
    for (answer, red) in cases {
        let mut report = Report::default();
        nunki::check::image_versions(&project, &engine(dir.path(), answer), &mut report);
        let v = verdict(&report, "carries what the repository pins");
        match (red, &v) {
            (Some(needle), Verdict::Red(why)) => assert!(why.contains(needle), "{why}"),
            (None, Verdict::Green(_)) => {}
            _ => panic!("{answer}: {v:?}"),
        }
    }
}

/// An image that is not there, and an engine that cannot answer, are two
/// different things and neither is a pass.
#[test]
fn no_image_and_no_answer_are_not_checked_and_said_apart() {
    let dir = tempfile::tempdir().unwrap();
    let project = with_versions(
        dir.path(),
        "ARG RUST_VERSION=stable\nARG RUST_TARGETS=\nFROM debian\n",
    );
    for (answer, needle) in [
        (
            "echo 'Error response from daemon: No such image: x' >&2; exit 1",
            "not built yet",
        ),
        (
            "echo 'Cannot connect to the Docker daemon' >&2; exit 1",
            "Cannot connect",
        ),
    ] {
        let mut report = Report::default();
        nunki::check::image_versions(&project, &engine(dir.path(), answer), &mut report);
        match verdict(&report, "carries what the repository pins") {
            Verdict::NotChecked(why) => assert!(why.contains(needle), "{why}"),
            other => panic!("{answer}: {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------------
// The campaign copy's build cache (SPEC 4.4, gate 7): `nunki check --slot`
// says when what the mutants build is no longer being removed.
// ---------------------------------------------------------------------------

fn measured(stdout: &str) -> Result<nunki::engine::ExecOutput, nunki::engine::EngineError> {
    Ok(nunki::engine::ExecOutput {
        status: 0,
        stdout: stdout.to_string(),
        stderr: String::new(),
    })
}

const GIB: u64 = 1024 * 1024;

/// Green up to the thresholds, amber past either of them — the file count
/// or the size — and the edges are the thresholds' own: at the limit is
/// still clean.
#[test]
fn a_campaign_cache_past_its_file_count_or_its_size_is_amber() {
    use nunki::check::{CACHE_FILES_AMBER, CACHE_GIB_AMBER, cache_verdict};
    let healthy = cache_verdict(measured("11010 1923304\n"));
    assert!(
        matches!(&healthy, Verdict::Green(d) if d.contains("11010 files")),
        "{healthy:?}"
    );

    let at_files = format!("{CACHE_FILES_AMBER} 1000\n");
    assert!(matches!(
        cache_verdict(measured(&at_files)),
        Verdict::Green(_)
    ));
    let past_files = format!("{} 1000\n", CACHE_FILES_AMBER + 1);
    match cache_verdict(measured(&past_files)) {
        Verdict::Amber(d) => {
            assert!(
                d.contains(&format!("{} files", CACHE_FILES_AMBER + 1)),
                "{d}"
            );
            assert!(d.contains("mutation.sh"), "it says what to do: {d}");
        }
        other => panic!("{other:?}"),
    }

    let at_size = format!("10 {}\n", (CACHE_GIB_AMBER + 1) * GIB - 1);
    assert!(matches!(
        cache_verdict(measured(&at_size)),
        Verdict::Green(_)
    ));
    let past_size = format!("10 {}\n", (CACHE_GIB_AMBER + 1) * GIB);
    assert!(
        matches!(cache_verdict(measured(&past_size)), Verdict::Amber(_)),
        "{past_size}"
    );

    // The measured thresholds, pinned: a change to either is a decision.
    assert_eq!(CACHE_FILES_AMBER, 250_000);
    assert_eq!(CACHE_GIB_AMBER, 50);
}

/// A copy with no `target/` yet is clean; a measurement that failed or said
/// something else is not checked, never green.
#[test]
fn a_campaign_cache_nobody_could_measure_is_not_checked() {
    use nunki::check::cache_verdict;
    assert!(matches!(
        cache_verdict(measured("none\n")),
        Verdict::Green(_)
    ));
    for text in ["", "12", "12 x", "12 34 56", "lots"] {
        assert!(
            matches!(cache_verdict(measured(text)), Verdict::NotChecked(_)),
            "{text:?}"
        );
    }
    let failed = cache_verdict(Ok(nunki::engine::ExecOutput {
        status: 1,
        stdout: "11010 1923304\n".into(),
        stderr: "du: cannot read".into(),
    }));
    assert!(
        matches!(&failed, Verdict::NotChecked(d) if d.contains("du: cannot read")),
        "{failed:?}"
    );
    let engine = cache_verdict(Err(nunki::engine::EngineError::Unreadable("gone".into())));
    assert!(matches!(engine, Verdict::NotChecked(_)), "{engine:?}");
}

/// The probe itself, run here on a directory standing in for the copy: it
/// counts the files and sizes `target/`, and says `none` without one.
#[cfg(unix)]
#[test]
fn the_cache_probe_counts_the_copys_files_and_its_size() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("proof");
    std::fs::create_dir_all(&copy).unwrap();
    let probe = || {
        let script =
            nunki::check::cache_probe().replace(nunki::exec::PROOF_AT, &copy.display().to_string());
        let out = std::process::Command::new("sh")
            .arg("-c")
            .arg(script)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    assert_eq!(probe(), "none");

    for (i, name) in [
        "debug/deps/a.rlib",
        "debug/deps/b.dwo",
        "debug/build/x/out",
        "CACHEDIR.TAG",
    ]
    .iter()
    .enumerate()
    {
        let at = copy.join("target").join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, vec![b'x'; 4096 * (i + 1)]).unwrap();
    }
    let said = probe();
    let (files, kib) = said.split_once(' ').expect("two numbers");
    assert_eq!(files, "4", "{said}");
    let kib: u64 = kib.parse().unwrap();
    assert!(kib >= 40, "4 + 8 + 12 + 16 KiB at least: {said}");
    assert!(matches!(
        nunki::check::cache_verdict(measured(&said)),
        Verdict::Green(_)
    ));
}

/// Measured in the slot's agent container when it is up, from the copy as
/// it stands; never lifted for this — a slot that is down, or has no
/// profile, is not checked.
#[test]
fn the_campaign_cache_is_measured_in_the_slots_container_and_never_lifts_it() {
    use nunki::engine::fake::{Call, FakeEngine};
    use std::sync::Arc;
    let dir = tempfile::tempdir().unwrap();
    let project = sound(dir.path());
    let slot = nunki::slot::Slot {
        name: "one".into(),
        tree: dir.path().join("tree"),
    };

    let none = Arc::new(FakeEngine::default());
    let check = nunki::check::campaign_cache(&project, &slot, none.clone());
    assert!(
        matches!(&check.verdict, Verdict::NotChecked(d) if d.contains("no profile")),
        "{check:?}"
    );

    let profile = nunki::run::profile_path(&project, &slot.name);
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let down = Arc::new(FakeEngine::default());
    let check = nunki::check::campaign_cache(&project, &slot, down.clone());
    assert!(
        matches!(&check.verdict, Verdict::NotChecked(d) if d.contains("down")),
        "{check:?}"
    );
    assert!(
        !down
            .calls()
            .iter()
            .any(|c| matches!(c, Call::Up(_) | Call::Exec(..))),
        "{:?}",
        down.calls()
    );

    let up = Arc::new(
        FakeEngine::default()
            .with_container(nunki::compose::PROOF_SERVICE, "cafe1234")
            .with_exec(nunki::engine::ExecOutput {
                status: 0,
                stdout: "6800000 400000000\n".into(),
                stderr: String::new(),
            }),
    );
    let check = nunki::check::campaign_cache(&project, &slot, up.clone());
    assert!(matches!(check.verdict, Verdict::Amber(_)), "{check:?}");
    let asked: Vec<Vec<String>> = up
        .calls()
        .into_iter()
        .filter_map(|c| match c {
            Call::Exec(_, service, argv) if service == nunki::compose::PROOF_SERVICE => Some(argv),
            _ => None,
        })
        .collect();
    assert_eq!(
        asked,
        vec![vec![
            "sh".to_string(),
            "-c".to_string(),
            nunki::check::cache_probe()
        ]]
    );
    assert!(!up.calls().iter().any(|c| matches!(c, Call::Up(_))));
    // Never in the agent's container, which no longer mounts the copy.
    assert!(
        !up.calls().iter().any(
            |c| matches!(c, Call::Exec(_, service, _) if service == nunki::compose::AGENT_SERVICE)
        ),
        "{:?}",
        up.calls()
    );
}

/// Amber is shown, counted, and never red: `nunki check` still exits as
/// held, and the summary says there is something to look at.
#[test]
fn an_amber_line_is_shown_and_counted_but_never_red() {
    let mut report = Report::default();
    report.checks.push(nunki::check::Check {
        what: "something".to_string(),
        verdict: Verdict::Green("fine".to_string()),
    });
    // Nothing amber, nothing said about it.
    let plain = report.render();
    assert!(!plain.contains("to look at"), "{plain}");
    report.checks.push(nunki::check::Check {
        what: "the cache".to_string(),
        verdict: Verdict::Amber("growing".to_string()),
    });
    assert!(!report.is_red());
    assert_eq!(report.unchecked(), 0);
    let text = report.render();
    assert!(text.contains("!!  the cache\n      growing\n"), "{text}");
    assert!(
        text.contains("everything checked is held. 1 to look at (!!)."),
        "{text}"
    );
}

/// Without `--slot`, the verb names the container probes as not run, rather
/// than leaving them out.
#[test]
fn without_a_slot_the_verb_names_its_container_probes_as_not_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    common::project_home(&root, dir.path(), "harness: claude-code\n");

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_nunki"))
        .env("HOME", dir.path())
        .args(["-C"])
        .arg(&root)
        .arg("check")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("--  the perimeter holds from inside the mission profile\n"),
        "{text}"
    );
    assert!(text.contains("no slot named"), "{text}");
}

/// A `me.yaml` that cannot be read is red, naming the file and why: nunki
/// names nobody rather than whoever git or the account would say.
#[test]
fn a_declaration_that_cannot_be_read_is_a_red_line_naming_the_file_and_why() {
    let dir = tempfile::tempdir().unwrap();
    let project = sound(dir.path());
    std::fs::write(
        project.nunki_home().join(nunki::human::ME_FILE),
        "name: [Alex\n",
    )
    .unwrap();
    match verdict(&run(&project), "who to hand a mission back to") {
        Verdict::Red(why) => {
            assert!(
                why.contains("me.yaml, which cannot be read: line 1"),
                "{why}"
            );
            assert!(why.ends_with("nunki names nobody until it reads"), "{why}");
        }
        other => panic!("{other:?}"),
    }
}

/// A project whose stack declares an advisory database, at `db` and filled
/// by `command`.
fn declaring_a_database(dir: &Path, db: &Path, command: Option<&str>) -> Project {
    let sound = sound(dir);
    let project = Project::at(
        sound.root.clone(),
        Config {
            stacks: vec!["python".into()],
            ..config()
        },
        dir.join("nunki"),
    );
    std::fs::create_dir_all(project.fragment("python")).unwrap();
    let mut file = format!("# where it lives\n{}\n", db.display());
    if let Some(command) = command {
        file.push_str(&format!("{command}\n"));
    }
    std::fs::write(
        project
            .fragment("python")
            .join(nunki::project::ADVISORIES_FILE),
        file,
    )
    .unwrap();
    project
}

/// An advisory database the stack declares and this machine lacks is red
/// before any mission starts, with the stack's own command (#165): found at
/// gate 8 instead, it costs the coder's whole first run, and the monitor
/// stops on it. Green once it is there. Never created by the check — an
/// empty directory would read as a database with nothing to report.
#[test]
fn an_advisory_database_this_machine_lacks_is_red_with_the_stacks_command() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("osv-scalibr");
    let command = "osv-scanner scan source --download-offline-databases --lockfile uv.lock";
    let project = declaring_a_database(dir.path(), &db, Some(command));

    let missing = verdict(&run(&project), "the python advisory database");
    let Verdict::Red(why) = &missing else {
        panic!("{missing:?}");
    };
    assert!(why.contains(&db.display().to_string()), "{why}");
    assert!(why.contains(&format!("`{command}`")), "{why}");
    assert!(
        !db.exists(),
        "the check made the directory it was asked about"
    );

    std::fs::create_dir_all(&db).unwrap();
    assert!(
        matches!(
            verdict(&run(&project), "the python advisory database"),
            Verdict::Green(_)
        ),
        "{}",
        run(&project).render()
    );
}

/// A fragment an older `nunki` wrote names the path and no command: the red
/// sends the human to the file rather than making a command up.
#[test]
fn an_older_fragment_without_a_command_sends_the_human_to_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let project = declaring_a_database(dir.path(), &dir.path().join("db"), None);

    let missing = verdict(&run(&project), "the python advisory database");
    let Verdict::Red(why) = &missing else {
        panic!("{missing:?}");
    };
    let file = project
        .fragment("python")
        .join(nunki::project::ADVISORIES_FILE);
    assert!(why.contains(&file.display().to_string()), "{why}");
}

/// A stack that declares no advisory database is not asked about one.
#[test]
fn a_stack_that_declares_no_advisory_database_is_not_asked_about_one() {
    let dir = tempfile::tempdir().unwrap();
    let project = declaring_a_database(dir.path(), &dir.path().join("db"), None);
    std::fs::remove_file(
        project
            .fragment("python")
            .join(nunki::project::ADVISORIES_FILE),
    )
    .unwrap();

    assert!(
        !run(&project)
            .checks
            .iter()
            .any(|c| c.what.contains("advisory database")),
        "{}",
        run(&project).render()
    );
}
