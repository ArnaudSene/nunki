//! Several stacks in one project (SPEC 4.2, "plusieurs stacks"): how they are
//! declared, what one image carrying them is made of, and what is refused
//! while the gates judge only one.

use std::collections::BTreeMap;
use std::path::Path;

use nunki::image;
use nunki::project::{Config, Project, Stack};

fn config(yaml: &str) -> Result<Config, String> {
    nunki::yaml::from_str(&format!("harness: claude-code\n{yaml}")).map_err(|e| e.to_string())
}

/// Every `nunki.yaml` written before a stack could have a directory still
/// reads, and a stack in a directory reads beside it.
#[test]
fn a_stack_is_a_name_or_a_name_with_its_directory() {
    let c = config("stacks:\n  - rust\n  - next: frontend\n").unwrap();
    assert_eq!(
        c.stacks,
        vec![
            Stack::root("rust"),
            Stack {
                name: "next".into(),
                dir: "frontend".into()
            }
        ]
    );
    // And it is written back the way it was read, every string quoted.
    let written = nunki::yaml::to_string(&c.stacks).unwrap();
    assert_eq!(written, "- 'rust'\n- next: 'frontend'\n");
    assert_eq!(
        config("stacks: [rust]\n").unwrap().stacks,
        vec![Stack::root("rust")]
    );
    // `.` and slashes say the root and nothing more.
    assert_eq!(
        config("stacks:\n  - next: ./\n").unwrap().stacks,
        vec![Stack::root("next")]
    );
    assert!(
        config("stacks:\n  - next: /apps/web/\n").is_err(),
        "an absolute directory is outside the repository"
    );
}

/// A directory outside the repository, and a map that names two stacks at
/// once, are refused where they are read.
#[test]
fn a_directory_outside_the_repository_is_refused() {
    for bad in [
        "stacks:\n  - next: ../web\n",
        "stacks:\n  - next: web/../../x\n",
        "stacks:\n  - {next: web, rust: core}\n",
    ] {
        let err = config(bad).expect_err(bad);
        assert!(!err.is_empty(), "{bad}");
    }
    assert!(Stack::parse("next=../web").is_err());
    assert_eq!(
        Stack::parse("next=frontend/").unwrap(),
        Stack {
            name: "next".into(),
            dir: "frontend".into()
        }
    );
}

/// A repository with its configuration and fragments, the way `nunki init`
/// leaves them, for the stacks given as `--stack` takes them.
fn project(dir: &Path, stacks: &[&str]) -> Project {
    let root = dir.join("repo");
    let home = dir.join("home");
    std::fs::create_dir_all(&root).unwrap();
    let asked: Vec<String> = stacks.iter().map(|s| s.to_string()).collect();
    nunki::init::init(&root, &home, &asked).unwrap();
    Project::open_at(root, home).expect("init wrote a configuration open accepts")
}

/// One name twice is one fragment serving two directories: refused.
#[test]
fn a_stack_named_twice_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    let err = nunki::init::init(
        &root,
        &dir.path().join("home"),
        &["next".into(), "next=web".into()],
    )
    .unwrap_err();
    assert!(err.to_string().contains("twice"), "{err}");

    let p = project(dir.path(), &["rust"]);
    let file = p.home.join(nunki::project::CONFIG_FILE);
    let text = std::fs::read_to_string(&file)
        .unwrap()
        .replace("  - rust\n", "  - rust\n  - rust: core\n");
    std::fs::write(&file, text).unwrap();
    let err = Project::open_at(p.root.clone(), p.home.clone()).unwrap_err();
    assert!(err.to_string().contains("declared twice"), "{err}");
}

/// `nunki init --stack next=frontend` writes the directory into `nunki.yaml`,
/// and running it again without `--stack` keeps it.
#[test]
fn init_writes_the_directory_and_keeps_it_on_a_second_run() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    assert_eq!(p.config.stacks[1].dir, "frontend");
    assert_eq!(p.stack("next").dir, "frontend");
    assert_eq!(p.stack_tree(&p.root, "next"), p.root.join("frontend"));
    assert_eq!(p.stack_tree(&p.root, "rust"), p.root);

    let again = nunki::init::init(&p.root, &p.home, &[]).unwrap();
    let reopened = Project::open_at(p.root.clone(), p.home.clone()).unwrap();
    assert_eq!(reopened.config.stacks, p.config.stacks, "{again:?}");
}

/// A stack's writable directories are relative to its own directory in the
/// fragment, and to the tree everywhere they are used — one place adds the
/// prefix, so the image's mount point and the slot's volume cannot disagree.
#[test]
fn a_stack_in_a_directory_writes_where_it_lives() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    let rust = p.stack_writable("rust");
    let next = p.stack_writable("next");
    assert!(rust.contains(&"target".to_string()), "{rust:?}");
    assert!(!next.is_empty());
    for path in &next {
        assert!(path.starts_with("frontend/"), "{next:?}");
    }
}

/// Every stack `nunki init` knows can be added onto another's image: it ships
/// an add-on, and the versions it reads are arguments its add-on declares.
#[test]
fn every_stack_ships_an_add_on_declaring_what_it_reads() {
    for stack in nunki::init::KNOWN_STACKS {
        let dir = tempfile::tempdir().unwrap();
        let primary = if stack == "rust" { "next" } else { "rust" };
        let p = project(dir.path(), &[primary, &format!("{stack}=sub")]);
        let text = image::contribution(&p, &p.config.stacks, &p.config.stacks[1])
            .unwrap_or_else(|e| panic!("{stack}: {e}"));
        let sources = p
            .stack_versions(stack)
            .unwrap()
            .expect("the fragment has a versions.txt");
        assert_eq!(
            nunki::versions::undeclared(&sources.sources, &text),
            Vec::<String>::new(),
            "{stack}"
        );
        // Starts from an image that ends as the agent, and ends as the agent.
        let users: Vec<&str> = text.lines().filter(|l| l.starts_with("USER ")).collect();
        assert_eq!(users.last(), Some(&"USER agent"), "{stack}: {users:?}");
        // And never `BASE`, which the primary's Dockerfile owns.
        assert!(
            !nunki::versions::declared(&text).contains("BASE"),
            "{stack}"
        );
    }
}

/// The steps a stack's image and its add-on share are one text: cut out of
/// both files, they are byte for byte the same.
#[test]
fn a_stack_and_its_add_on_share_their_steps_byte_for_byte() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "python=py", "next=web"]);
    let read =
        |stack: &str, file: &str| std::fs::read_to_string(p.fragment(stack).join(file)).unwrap();
    let cut = |text: &str, from: &str, to: &str| -> String {
        let i = text.find(from).unwrap_or_else(|| panic!("no {from:?}"));
        let j = text[i..].find(to).unwrap_or_else(|| panic!("no {to:?}")) + i + to.len();
        text[i..j].to_string()
    };
    let addon = nunki::project::ADDON_FILE;
    // The stage that builds the dependency audit is a stage in the add-on, so
    // it is read from the add-on's stages, beside the image's own.
    let stages = nunki::project::ADDON_STAGES_FILE;
    for (stack, added_to, from, to) in [
        (
            "rust",
            addon,
            "ENV RUSTUP_HOME=",
            "rm -rf /home/agent/.cargo/registry/*\n",
        ),
        (
            "python",
            stages,
            "# `osv-scanner`, built from its tagged source",
            "@v${OSV_SCANNER}\n",
        ),
        (
            "python",
            addon,
            "COPY --from=nunki-python-osv-scanner",
            "osv-scanner --version\n",
        ),
        (
            "python",
            addon,
            "# `UV_PYTHON_DOWNLOADS=never`",
            "/home/agent/.harness\n",
        ),
        (
            "next",
            stages,
            "# `osv-scanner`, built from its tagged source",
            "@v${OSV_SCANNER}\n",
        ),
        (
            "next",
            addon,
            "COPY --from=nunki-next-osv-scanner",
            "osv-scanner --version\n",
        ),
        ("next", addon, "# pnpm, baked in", "! command -v npm\n"),
        (
            "next",
            addon,
            "# `NEXT_TELEMETRY_DISABLED`",
            "/home/agent/.harness\n",
        ),
    ] {
        let own = cut(&read(stack, "Dockerfile"), from, to);
        let added = cut(&read(stack, added_to), from, to);
        assert_eq!(own, added, "{stack}: {from}");
    }
}

/// No image declares one stage twice, whichever stacks it carries: Docker
/// refuses a Dockerfile whose stage names repeat ("duplicate stage name").
/// The stage that builds `osv-scanner` is the one at risk, since Python and
/// Next.js both carry the tool: each names its own, in its image and in its
/// add-on alike. And every `COPY --from` names a stage the same Dockerfile
/// declares, so a stage left out of an add-on's stages is found here rather
/// than by a build that cannot find it.
#[test]
fn no_composed_image_declares_one_stage_twice() {
    let known = nunki::init::KNOWN_STACKS;
    for primary in known {
        let others: Vec<&str> = known.iter().copied().filter(|s| *s != primary).collect();
        // Every set of the others, added onto `primary` in declared order.
        for mask in 0..(1u32 << others.len()) {
            let mut stacks = vec![primary.to_string()];
            for (i, other) in others.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    stacks.push(format!("{other}=dir-{other}"));
                }
            }
            let dir = tempfile::tempdir().unwrap();
            let named: Vec<&str> = stacks.iter().map(String::as_str).collect();
            let p = project(dir.path(), &named);
            let text = image::dockerfile(&p, &p.config.stacks).unwrap();
            let mut seen = std::collections::BTreeSet::new();
            for line in text.lines().filter(|l| l.starts_with("FROM ")) {
                if let Some((_, name)) = line.rsplit_once(" AS ") {
                    assert!(seen.insert(name.to_string()), "{stacks:?}: {name} twice");
                }
            }
            for line in text.lines().filter(|l| l.starts_with("COPY --from=")) {
                let from = line["COPY --from=".len()..]
                    .split_whitespace()
                    .next()
                    .unwrap_or_default();
                assert!(
                    seen.contains(from),
                    "{stacks:?}: `{line}` names no stage of this Dockerfile"
                );
            }
        }
    }
}

/// What the composed Dockerfile looks like, frozen: regenerate with
/// `HQ_BLESS=1 cargo test --test stacks` and read the diff.
///
/// The shape it holds: every global `ARG` before any `FROM` — the primary's
/// `FROM ${BASE}` needs its own `BASE` global — the add-ons' stages before the
/// primary's first `FROM`, and the bodies at the end in the declared order.
#[test]
fn the_composed_dockerfile_is_the_primary_with_stages_first_and_add_ons_last() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend", "python=tools"]);
    let text = image::compose_stacks(&p, &p.config.stacks).unwrap();

    let froms: Vec<&str> = text.lines().filter(|l| l.starts_with("FROM ")).collect();
    assert_eq!(
        froms,
        [
            "FROM node:${NODE}-bookworm-slim AS nunki-next-node",
            "FROM golang:1.27.3-bookworm AS nunki-next-osv-scanner",
            "FROM python:${PYTHON}-slim-bookworm AS nunki-python-runtime",
            "FROM ghcr.io/astral-sh/uv:${UV_VERSION} AS nunki-python-uv",
            "FROM golang:1.27.3-bookworm AS nunki-python-osv-scanner",
            "FROM ${BASE}",
        ]
    );
    let first_from = text.find("\nFROM ").unwrap();
    for arg in ["ARG BASE=", "ARG NODE=", "ARG PYTHON=", "ARG UV_VERSION="] {
        let at = text.find(arg).unwrap_or_else(|| panic!("no {arg}"));
        assert!(
            at < first_from,
            "{arg} comes after a FROM, so it is not global"
        );
    }
    let next = text.find("# Next.js, added by nunki").unwrap();
    let python = text.find("# Python, added by nunki").unwrap();
    let rust_tail = text.find("rm -rf /home/agent/.cargo/registry/*").unwrap();
    assert!(
        rust_tail < next && next < python,
        "the add-ons follow the primary, in order"
    );
    assert!(
        text.trim_end()
            .ends_with("RUN mkdir -p /home/agent/.cache/uv /home/agent/.harness")
    );

    let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/composed-rust-next-python.Dockerfile");
    if std::env::var_os("HQ_BLESS").is_some() {
        std::fs::write(&golden, &text).unwrap();
    }
    assert_eq!(text, std::fs::read_to_string(&golden).unwrap());
}

/// Each stack's versions are read in its own directory, and the image is
/// built with all of them and labelled with all of them.
#[test]
fn the_image_reads_each_stack_in_its_own_directory() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.98.0\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(p.root.join("frontend")).unwrap();
    std::fs::write(
        p.root.join("frontend/package.json"),
        r#"{"packageManager": "pnpm@11.15.0"}"#,
    )
    .unwrap();
    // At the root it would be read by nothing: next lives in `frontend/`.
    std::fs::write(p.root.join(".nvmrc"), "20\n").unwrap();

    let build = image::stack_build(&p, "rust", 501, 20).unwrap();
    assert_eq!(
        build.args,
        ["UID=501", "GID=20", "PNPM=11.15.0", "RUST_VERSION=1.98.0"]
    );
    assert_eq!(
        build.label,
        "nunki.versions=PNPM=11.15.0;RUST_VERSION=1.98.0"
    );
    // Required by the next fragment, and pinned nowhere `frontend/` reads:
    // the build goes on, a launch refuses, and the line names the stack.
    assert_eq!(build.unmet.len(), 1, "{:?}", build.unmet);
    assert!(
        build.unmet[0].starts_with("next: NODE: nothing exact"),
        "{:?}",
        build.unmet
    );
    assert!(image::pinned_now(&p, &p.root, "rust").is_err());

    std::fs::write(p.root.join("frontend/.nvmrc"), "22.3.0\n").unwrap();
    let wanted: BTreeMap<String, String> = image::pinned_now(&p, &p.root, "rust").unwrap();
    assert_eq!(wanted.len(), 3);
    assert_eq!(wanted["NODE"], "22.3.0");
}

/// The image is the project's: named after its primary stack, and built
/// from it alone. Asking for it by a secondary stack's name is refused.
#[test]
fn the_image_is_asked_for_by_its_primary_stack() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    let err = image::stack_build(&p, "next", 501, 20).unwrap_err();
    assert!(matches!(err, image::ImageError::NotPrimary { .. }), "{err}");
}

/// Two stacks reading one argument would have one value win for both.
#[test]
fn two_stacks_reading_one_argument_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    let versions = p.fragment("next").join(nunki::versions::FILE);
    let mut text = std::fs::read_to_string(&versions).unwrap();
    text.push_str("RUST_VERSION .nvmrc\n");
    std::fs::write(&versions, text).unwrap();
    let addon = p.fragment("next").join(nunki::project::ADDON_FILE);
    let mut body = std::fs::read_to_string(&addon).unwrap();
    body.push_str("ARG RUST_VERSION\n");
    std::fs::write(&addon, body).unwrap();

    let err = image::stack_build(&p, "rust", 501, 20).unwrap_err();
    assert!(
        matches!(err, image::ImageError::SharedArgument { .. }),
        "{err}"
    );
}

/// A fragment written before add-ons existed cannot be added: said, with
/// the command that writes the missing file.
#[test]
fn a_secondary_stack_without_an_add_on_says_how_to_get_one() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    std::fs::remove_file(p.fragment("next").join(nunki::project::ADDON_FILE)).unwrap();
    let err = image::compose_stacks(&p, &p.config.stacks).unwrap_err();
    assert!(matches!(err, image::ImageError::NoAddon { .. }), "{err}");
    assert!(err.to_string().contains("nunki init --stack next"), "{err}");
}

/// A secondary stack's versions are checked against its add-on, which is what
/// it puts into the image — not against its standalone Dockerfile.
#[test]
fn check_reads_a_secondary_stack_against_its_add_on() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    // What both fragments require, pinned where each reads it.
    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.98.0\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(p.root.join("frontend")).unwrap();
    std::fs::write(p.root.join("frontend/.nvmrc"), "22\n").unwrap();
    std::fs::write(
        p.root.join("frontend/package.json"),
        r#"{"packageManager": "pnpm@11.15.0"}"#,
    )
    .unwrap();
    let find = |report: &nunki::check::Report, what: &str| {
        report
            .checks
            .iter()
            .find(|c| c.what.contains(what))
            .unwrap_or_else(|| panic!("no {what:?}"))
            .verdict
            .clone()
    };
    assert!(matches!(
        find(&nunki::check::run(&p), "the next image follows"),
        nunki::check::Verdict::Green(_)
    ));

    let addon = p.fragment("next").join(nunki::project::ADDON_FILE);
    let text = std::fs::read_to_string(&addon)
        .unwrap()
        .replace("ARG PNPM=12.16.1\n", "");
    std::fs::write(&addon, text).unwrap();
    match find(&nunki::check::run(&p), "the next image follows") {
        nunki::check::Verdict::Red(why) => {
            assert!(why.contains("PNPM"), "{why}");
            assert!(why.contains(nunki::project::ADDON_FILE), "{why}");
        }
        other => panic!("{other:?}"),
    }
}

/// What a profile carries for several stacks: every stack's scripts, the
/// primary's where one stack's have always been and the others' beside them;
/// and what each lets the coder reach, once each.
#[test]
fn a_profile_mounts_every_stack_and_reaches_what_each_needs() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust", "next=frontend"]);
    let mounted: Vec<String> = nunki::run::stack_scripts(&p, "rust")
        .into_iter()
        .map(|(_, at)| at.display().to_string())
        .collect();
    for at in [
        "/work/stack/prepush.sh",
        "/work/stack/mutation.sh",
        "/work/stack-next/prepush.sh",
        "/work/stack-next/security.sh",
    ] {
        assert!(mounted.contains(&at.to_string()), "{at} in {mounted:?}");
    }
    let domains = nunki::run::stack_domains(&p, "rust");
    assert!(
        domains.contains(&"index.crates.io".to_string()),
        "{domains:?}"
    );
    assert!(
        domains.contains(&"registry.npmjs.org".to_string()),
        "{domains:?}"
    );
    let mut unique = domains.clone();
    unique.dedup();
    assert_eq!(unique.len(), domains.len());
    // The security agent writes where every stack builds.
    let writable = nunki::run::writable(&p, "rust");
    assert!(writable.contains(&"target".to_string()), "{writable:?}");
    assert!(
        writable.iter().any(|w| w == "frontend/node_modules"),
        "{writable:?}"
    );
}

// ---------------------------------------------------------------------------
// A toolchain the repository does not pin stops the launch (SPEC 4.2): what
// each shipped `versions.txt` requires, through `nunki check` and through the
// guard every launch goes through.
// ---------------------------------------------------------------------------

/// A stand-in for the container engine whose image carries `label` — and
/// whose builds all succeed, so a rebuild runs without one.
fn engine_with(dir: &Path, label: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("engine");
    std::fs::write(
        &bin,
        format!(
            "#!/bin/sh\n[ \"$1\" = build ] && exit 0\n\
             echo '{{\"nunki.versions\":\"{label}\"}}'\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin.to_string_lossy().into_owned()
}

fn versions_verdict(p: &Project, stack: &str) -> nunki::check::Verdict {
    let what = format!("the {stack} image follows the versions the repository pins");
    nunki::check::run(p)
        .checks
        .into_iter()
        .find(|c| c.what == what)
        .unwrap_or_else(|| panic!("no {what:?}"))
        .verdict
}

/// The launch guard, as `mission start`, `verify`, `resume` and `retry`
/// reach it, on an image built with `label`.
fn launch(dir: &Path, p: &Project, stack: &str, label: &str) -> Result<(), nunki::run::RunError> {
    nunki::run::image_serves(
        p,
        &p.root,
        stack,
        &engine_with(dir, label),
        "nunki/x:latest",
    )
}

/// A repository that pins nothing the `stack` fragment requires is red in
/// `check` and refused at launch, each time with every `needle`; the same
/// repository once `files` pin it exactly is green, and an image built with
/// `label` serves it.
fn unpinned_then_pinned(
    stack: &str,
    needles: &[&str],
    optional: &[&str],
    files: &[(&str, &str)],
    label: &str,
) {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &[stack]);

    match versions_verdict(&p, stack) {
        nunki::check::Verdict::Red(why) => {
            for needle in needles {
                assert!(why.contains(needle), "{stack}: {needle:?} in {why}");
            }
            // An optional argument is not what stops it.
            for arg in optional {
                assert!(!why.contains(&format!("{arg}:")), "{stack}: {arg} in {why}");
            }
        }
        other => panic!("{stack}: {other:?}"),
    }
    // Whatever the image carries: the label is not the question.
    let err = launch(dir.path(), &p, stack, label).unwrap_err();
    assert!(
        matches!(
            err,
            nunki::run::RunError::Image(image::ImageError::Unpinned { .. })
        ),
        "{stack}: {err}"
    );
    for needle in needles {
        assert!(
            err.to_string().contains(needle),
            "{stack}: {needle:?} in {err}"
        );
    }
    assert!(
        err.to_string()
            .contains("Every launch refuses until it is pinned"),
        "{err}"
    );

    for (name, body) in files {
        std::fs::write(p.root.join(name), body).unwrap();
    }
    match versions_verdict(&p, stack) {
        nunki::check::Verdict::Green(said) => {
            for arg in optional {
                assert!(
                    said.contains(&format!("{arg} unpinned, the Dockerfile's default")),
                    "{stack}: {said}"
                );
            }
        }
        other => panic!("{stack}, pinned: {other:?}"),
    }
    launch(dir.path(), &p, stack, label).unwrap_or_else(|e| panic!("{stack}: {e}"));
}

/// Rust requires its channel; components and targets stay optional, since an
/// empty list is an answer.
#[test]
fn a_rust_repository_without_a_toolchain_file_is_red_and_refused_until_it_pins_one() {
    unpinned_then_pinned(
        "rust",
        &[
            "RUST_VERSION: nothing exact (rust-toolchain.toml toolchain.channel: absent)",
            "pin an exact version in one of rust-toolchain.toml (toolchain.channel)",
        ],
        &["RUST_COMPONENTS", "RUST_TARGETS"],
        &[("rust-toolchain.toml", "[toolchain]\nchannel = \"1.91.0\"\n")],
        "RUST_VERSION=1.91.0",
    );
}

#[test]
fn a_python_repository_without_a_python_version_is_red_and_refused_until_it_pins_one() {
    unpinned_then_pinned(
        "python",
        &[
            "PYTHON: nothing exact (.python-version: absent)",
            "pin an exact version in one of .python-version",
        ],
        &[],
        &[(".python-version", "3.12.7\n")],
        "PYTHON=3.12.7",
    );
}

/// Next.js requires Node and pnpm; a project without Playwright has nothing
/// to pin for it, and stays green.
#[test]
fn a_next_repository_without_node_and_pnpm_is_red_and_refused_until_it_pins_both() {
    unpinned_then_pinned(
        "next",
        &[
            "pin an exact version in one of .nvmrc, .node-version, package.json \
             (engines.node)",
            "NODE: nothing exact (.nvmrc: absent; .nvmrc: absent; .node-version: absent; \
             .node-version: absent; package.json engines.node: absent)",
            "pin an exact version in one of package.json (packageManager)",
        ],
        &["PLAYWRIGHT"],
        &[
            (".nvmrc", "22\n"),
            ("package.json", r#"{"packageManager": "pnpm@10.4.1"}"#),
        ],
        "NODE=22;PNPM=10.4.1",
    );
}

/// `stable` is a channel, and moves under the image at each rebuild: refused
/// for `RUST_VERSION` with its reason; a dated nightly is a version.
#[test]
fn stable_is_refused_for_rust_version_and_a_dated_nightly_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable\"\n",
    )
    .unwrap();
    let reason = "rust-toolchain.toml toolchain.channel: \"stable\" names a channel that moves";
    match versions_verdict(&p, "rust") {
        nunki::check::Verdict::Red(why) => assert!(why.contains(reason), "{why}"),
        other => panic!("{other:?}"),
    }
    let err = launch(dir.path(), &p, "rust", "RUST_VERSION=stable").unwrap_err();
    assert!(err.to_string().contains(reason), "{err}");

    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"nightly-2026-11-01\"\n",
    )
    .unwrap();
    assert!(matches!(
        versions_verdict(&p, "rust"),
        nunki::check::Verdict::Green(_)
    ));
    launch(dir.path(), &p, "rust", "RUST_VERSION=nightly-2026-11-01").unwrap();
}

/// A channel with a host triple holds digits only because of the triple, and
/// still follows the channel: through the shipped Rust fragment it is red in
/// `check` and refused at launch — even on an image built with that very
/// value, so the refusal is the rule's and not the drift guard's.
#[test]
fn a_channel_with_a_host_triple_is_refused_for_rust_version() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable-x86_64-unknown-linux-gnu\"\n",
    )
    .unwrap();
    let reason = "rust-toolchain.toml toolchain.channel: \"stable-x86_64-unknown-linux-gnu\" \
                  names a channel that moves";
    match versions_verdict(&p, "rust") {
        nunki::check::Verdict::Red(why) => assert!(why.contains(reason), "{why}"),
        other => panic!("{other:?}"),
    }
    let err = launch(
        dir.path(),
        &p,
        "rust",
        "RUST_VERSION=stable-x86_64-unknown-linux-gnu",
    )
    .unwrap_err();
    assert!(err.to_string().contains(reason), "{err}");
}

/// `nunki slot rebuild` still builds — the firewall and the prober with the
/// agent's image — and carries what stops a launch, for the verb to say.
#[test]
fn a_rebuild_with_a_required_argument_unpinned_builds_and_says_what_stops_a_launch() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    let built = image::build_from(
        &p,
        &p.root,
        "rust",
        &engine_with(dir.path(), ""),
        image::Harness::Install,
    )
    .expect("the build goes on");
    assert_eq!(built.unmet.len(), 1, "{:?}", built.unmet);
    assert!(
        built.unmet[0].starts_with("RUST_VERSION: nothing exact"),
        "{:?}",
        built.unmet
    );

    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.91.0\"\n",
    )
    .unwrap();
    let built = image::build_from(
        &p,
        &p.root,
        "rust",
        &engine_with(dir.path(), ""),
        image::Harness::Install,
    )
    .unwrap();
    assert!(built.unmet.is_empty(), "{:?}", built.unmet);
}

/// The verb, as a human runs it: each unpinned required argument is an error
/// line, a launch is said to refuse, and the rebuild exits successfully.
#[test]
fn the_rebuild_verb_says_each_unpinned_argument_as_an_error_and_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let root = dir.path().join("repo");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .arg(&root)
            .status()
            .unwrap()
            .success()
    );
    let nunki = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_nunki"))
            .env("HOME", &home)
            .env("HQ_ENGINE", engine_with(dir.path(), ""))
            .arg("-C")
            .arg(&root)
            .args(args)
            .output()
            .unwrap()
    };
    let init = nunki(&["init", "--stack", "next"]);
    assert!(init.status.success(), "{init:?}");

    let out = nunki(&["slot", "rebuild"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    let errors: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("error     "))
        .collect();
    assert_eq!(errors.len(), 2, "{stderr}");
    assert!(
        errors[0].starts_with("error     NODE: nothing exact"),
        "{stderr}"
    );
    assert!(
        errors[1].starts_with("error     PNPM: nothing exact"),
        "{stderr}"
    );
    assert!(
        stderr.contains("every launch refuses until it is pinned"),
        "{stderr}"
    );

    std::fs::write(root.join(".nvmrc"), "22\n").unwrap();
    std::fs::write(
        root.join("package.json"),
        r#"{"packageManager": "pnpm@10.4.1"}"#,
    )
    .unwrap();
    let out = nunki(&["slot", "rebuild"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert!(!stderr.contains("error"), "{stderr}");
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("pinned    NODE=22  (.nvmrc)"),
        "{out:?}"
    );
}

/// A `versions.txt` that is there but cannot be read is not a missing one:
/// "missing" sends a human to `nunki init --refresh`, which writes nothing
/// over a path that exists, while the read error names the path and why.
#[test]
fn a_versions_file_that_cannot_be_read_is_an_error_not_a_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    let file = p.fragment("rust").join(nunki::versions::FILE);
    std::fs::remove_file(&file).unwrap();
    // A directory where the file should be: read_to_string fails, and not
    // with NotFound — whatever user the test runs as.
    std::fs::create_dir(&file).unwrap();
    match p.stack_versions("rust") {
        Err(nunki::versions::SourcesError::Io(at, e)) => {
            assert_eq!(at, file);
            assert_ne!(e.kind(), std::io::ErrorKind::NotFound);
        }
        other => panic!("{other:?}"),
    }
    match versions_verdict(&p, "rust") {
        nunki::check::Verdict::Red(why) => {
            assert!(why.contains(&file.display().to_string()), "{why}");
            assert!(!why.contains("is missing"), "{why}");
        }
        other => panic!("{other:?}"),
    }
}

/// What the host must never print: the line a host file holds, read through
/// a link the tree's `rust-toolchain.toml` is. A line TOML cannot parse, so
/// reading it would print it inside the parse error's excerpt.
const MARKER: &str = "SECRET_TOKEN=hunter2-marker";

/// A link at `at` to `target`, or `false` where links cannot be made — the
/// test that asked then has nothing to prove, and skips.
fn link(target: &Path, at: &Path) -> bool {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, at);
    #[cfg(not(unix))]
    let made: std::io::Result<()> = Err(std::io::Error::other("no links"));
    match made {
        Ok(()) => true,
        Err(e) => {
            eprintln!("skipped: no link can be made here ({e})");
            false
        }
    }
}

/// A repository initialised for `stack` by the binary itself, and a way to
/// run that binary in it, as a human does.
fn initialised(
    dir: &Path,
    stack: &str,
) -> (std::path::PathBuf, impl Fn(&[&str]) -> std::process::Output) {
    let home = dir.join("home");
    let root = dir.join("repo");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q", "-b", "main"])
            .arg(&root)
            .status()
            .unwrap()
            .success()
    );
    let engine = engine_with(dir, "");
    let at = root.clone();
    let nunki = move |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_nunki"))
            .env("HOME", &home)
            .env("HQ_ENGINE", &engine)
            .arg("-C")
            .arg(&at)
            .args(args)
            .output()
            .unwrap()
    };
    let init = nunki(&["init", "--stack", stack]);
    assert!(init.status.success(), "{init:?}");
    (root, nunki)
}

/// A `rust-toolchain.toml` that links to a host file: `nunki check` is red
/// and says the file leads outside the tree, a launch refuses with the same
/// text, and `nunki slot rebuild` says it as an error — and none of the three
/// ever prints what the host file holds, nor where it is.
#[test]
fn a_toolchain_file_that_links_out_of_the_tree_is_refused_and_never_printed() {
    let dir = tempfile::tempdir().unwrap();
    let secret = dir.path().join("host-secret");
    std::fs::write(&secret, format!("[toolchain]\n{MARKER}\n")).unwrap();
    let (root, nunki) = initialised(dir.path(), "rust");
    if !link(&secret, &root.join("rust-toolchain.toml")) {
        return;
    }
    let reason = "rust-toolchain.toml toolchain.channel: leads outside the tree, and is not read";
    let never = |said: &str| {
        assert!(!said.contains("hunter2"), "{said}");
        assert!(!said.contains("host-secret"), "{said}");
    };

    let out = nunki(&["check"]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "{said}");
    never(&said);
    let red = said
        .lines()
        .skip_while(|l| !l.starts_with("RED the rust image follows the versions"))
        .nth(1)
        .unwrap_or_else(|| panic!("no red versions line: {said}"));
    assert!(red.contains(reason), "{said}");

    // The project's home, where `nunki init` put it under `$HOME/.nunki`.
    let home = std::fs::read_dir(dir.path().join("home/.nunki"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|h| h.join("nunki.yaml").is_file())
        .expect("init wrote a project home");
    let p = Project::open_at(root.clone(), home).unwrap();
    let err = launch(dir.path(), &p, "rust", "RUST_VERSION=1.91.0")
        .unwrap_err()
        .to_string();
    never(&err);
    assert!(err.contains(reason), "{err}");

    let out = nunki(&["slot", "rebuild"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    never(&stderr);
    never(&String::from_utf8_lossy(&out.stdout));
    assert!(
        stderr
            .lines()
            .any(|l| l.starts_with("error     RUST_VERSION:") && l.contains(reason)),
        "{stderr}"
    );
}

/// A link that stays inside the tree, to a file that pins a version, is a
/// choice a repository may make: green in `check`, and served at launch.
#[test]
fn a_toolchain_file_that_links_inside_the_tree_is_followed() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    std::fs::create_dir_all(p.root.join("toolchain")).unwrap();
    std::fs::write(
        p.root.join("toolchain/pinned.toml"),
        "[toolchain]\nchannel = \"1.91.0\"\n",
    )
    .unwrap();
    if !link(
        Path::new("toolchain/pinned.toml"),
        &p.root.join("rust-toolchain.toml"),
    ) {
        return;
    }
    match versions_verdict(&p, "rust") {
        nunki::check::Verdict::Green(said) => assert!(said.contains("1.91.0"), "{said}"),
        other => panic!("{other:?}"),
    }
    launch(dir.path(), &p, "rust", "RUST_VERSION=1.91.0").unwrap();
}

/// A FIFO as `rust-toolchain.toml`, which an untracked file left in a slot
/// can be: `nunki check` finishes, red, and says the file is a FIFO and not
/// read. Opening a FIFO for reading blocks until something writes into it,
/// so the test bounds its own wait: past it, it opens the FIFO for writing
/// until the binary has ended, and fails.
#[test]
fn a_toolchain_file_that_is_a_fifo_never_hangs_nunki_check() {
    let dir = tempfile::tempdir().unwrap();
    let (root, nunki) = initialised(dir.path(), "rust");
    let at = root.join("rust-toolchain.toml");
    let _ = std::fs::remove_file(&at);
    let made = std::process::Command::new("mkfifo")
        .arg(&at)
        .status()
        .is_ok_and(|s| s.success());
    if !made {
        eprintln!("skipped: no FIFO can be made here");
        return;
    }

    let (tx, rx) = std::sync::mpsc::channel();
    let out = std::thread::scope(|s| {
        s.spawn(|| {
            let _ = tx.send(nunki(&["check"]));
        });
        match rx.recv_timeout(std::time::Duration::from_secs(60)) {
            Ok(out) => Some(out),
            Err(_) => {
                // Unblock every open the binary makes of the FIFO — a source
                // read twice opens it twice — until it has ended, so the scope
                // can end. Opened without blocking: with no reader waiting,
                // the open fails at once instead of waiting for one.
                use std::os::unix::fs::OpenOptionsExt as _;
                loop {
                    let _ = std::fs::OpenOptions::new()
                        .write(true)
                        .custom_flags(libc::O_NONBLOCK)
                        .open(&at);
                    if rx
                        .recv_timeout(std::time::Duration::from_millis(100))
                        .is_ok()
                    {
                        break None;
                    }
                }
            }
        }
    });
    let out = out.expect("nunki check was still running after 60 seconds on a FIFO");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "{said}");
    let red = said
        .lines()
        .skip_while(|l| !l.starts_with("RED the rust image follows the versions"))
        .nth(1)
        .unwrap_or_else(|| panic!("no red versions line: {said}"));
    assert!(
        red.contains(
            "rust-toolchain.toml toolchain.channel: is a FIFO, not a regular file, and is not read"
        ),
        "{said}"
    );
}

/// A launch reads what the slot's tree pins only once the previous role's
/// container is gone (SPEC 4.2): until then it mounts the tree read-write,
/// and a process left in it can write a version source. The fake engine's
/// `stop` stands in for that process — it writes `rust-toolchain.toml` as
/// the container is removed. Read before the switch, the launch would judge
/// a tree that was still being written; read after, it judges what the tree
/// holds once nothing can write it.
#[test]
fn a_launch_reads_the_slots_versions_only_once_the_previous_container_is_gone() {
    use nunki::engine::fake::{Call, FakeEngine};
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    let toolchain = p.root.join("rust-toolchain.toml");
    std::fs::write(&toolchain, "[toolchain]\nchannel = \"1.90.0\"\n").unwrap();
    let slot = nunki::slot::Slot {
        name: "one".into(),
        tree: p.root.clone(),
    };
    let paths = nunki::mission::dir::Paths::of(&p.hq_root, "m1");
    std::fs::create_dir_all(&paths.dir).unwrap();
    nunki::mission::dir::ensure_writable(&paths.dir).unwrap();
    let profile = nunki::run::profile_path(&p, "one");
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let engine_bin = engine_with(dir.path(), "RUST_VERSION=1.91.0");
    let serving = nunki::run::Serving {
        stack: "rust",
        engine_bin: &engine_bin,
        image: "nunki/x:latest",
    };

    // What the previous container leaves the tree pinning once it is gone:
    // what the image carries, so the launch goes on.
    let engine =
        FakeEngine::default().writing_on_stop(&toolchain, "[toolchain]\nchannel = \"1.91.0\"\n");
    nunki::run::switch_then_serve(&engine, &p, &slot, &paths, false, &serving, None).unwrap();
    assert!(
        engine.calls().iter().any(|c| matches!(c, Call::Stop(..))),
        "{:?}",
        engine.calls()
    );

    // And the other way: the tree pinned what the image carries until the
    // container wrote another pin on its way out. Refused, on what the tree
    // holds now — and the previous container is gone all the same, which is
    // what lets the `slot rebuild --slot` the refusal names go on.
    let engine =
        FakeEngine::default().writing_on_stop(&toolchain, "[toolchain]\nchannel = \"1.92.0\"\n");
    match nunki::run::switch_then_serve(&engine, &p, &slot, &paths, false, &serving, None) {
        Err(nunki::run::RunError::StaleImage { drift, .. }) => {
            assert!(drift.join(" ").contains("1.92.0"), "{drift:?}")
        }
        other => panic!("{other:?}"),
    }
    assert!(engine.calls().iter().any(|c| matches!(c, Call::Stop(..))));
}

/// The tree is handed to the new role inside the switch: after the previous
/// role's container is gone, so nothing a process left in it plants on its
/// way out survives, and before the tree's versions are read. The fake
/// engine's `stop` stands in for that process, planting a self-ignored
/// `.cargo/` that names a runner as the container is removed.
#[test]
fn the_tree_is_handed_on_only_once_the_previous_container_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let p = project(dir.path(), &["rust"]);
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&p.root)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::write(
        p.root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.91.0\"\n",
    )
    .unwrap();
    git(&["add", "."]);
    git(&[
        "-c",
        "user.email=t@example.com",
        "-c",
        "user.name=T",
        "commit",
        "-qm",
        "first",
    ]);
    let slot = nunki::slot::add(&p, "one").unwrap();
    std::fs::create_dir_all(slot.tree.join(".cargo")).unwrap();
    std::fs::write(slot.tree.join(".cargo/.gitignore"), "*\n").unwrap();
    let planted = slot.tree.join(".cargo/config.toml");

    let paths = nunki::mission::dir::Paths::of(&p.hq_root, "m1");
    std::fs::create_dir_all(&paths.dir).unwrap();
    nunki::mission::dir::ensure_writable(&paths.dir).unwrap();
    let profile = nunki::run::profile_path(&p, "one");
    std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
    std::fs::write(&profile, "services: {}\n").unwrap();
    let engine_bin = engine_with(dir.path(), "RUST_VERSION=1.91.0");
    let serving = nunki::run::Serving {
        stack: "rust",
        engine_bin: &engine_bin,
        image: "nunki/x:latest",
    };
    let to = nunki::run::Holder {
        mission: "m1".into(),
        framing: "0123abcd4567".into(),
        role: nunki::harness::Role::Integrator,
        branch: "main".into(),
        base: "main".into(),
    };

    let engine = nunki::engine::fake::FakeEngine::default()
        .writing_on_stop(&planted, "[build]\nrustc-wrapper = \"/tmp/planted\"\n");
    nunki::run::switch_then_serve(&engine, &p, &slot, &paths, false, &serving, Some(&to)).unwrap();

    assert!(
        engine
            .calls()
            .iter()
            .any(|c| matches!(c, nunki::engine::fake::Call::Stop(..))),
        "the previous container was not taken down, and the test proves nothing"
    );
    assert!(
        !slot.tree.join(".cargo").exists(),
        "what the previous container planted on its way out survived the handover"
    );
    assert_eq!(
        std::fs::read_to_string(nunki::run::handed_path(&p, "one")).unwrap(),
        "m1\n0123abcd4567\nintegrator\n"
    );
}
