//! nunki's own image layer (SPEC 4.1, 4.2): the harness, and the mount points
//! nunki needs that a stack fragment has no reason to know about.
//!
//! Building it is a live matter; what it *says* is not, and what it says is
//! where the defects have been.

use nunki::harness::Provisioning;
use nunki::image;

fn provisioning() -> Provisioning {
    Provisioning {
        install: vec!["curl -fsSL https://example.invalid/install.sh | bash".into()],
        binary: "claude".into(),
        path: vec!["/home/agent/.local/bin".into()],
        config_dir: None,
        domains: vec!["api.anthropic.com".into()],
    }
}

#[test]
fn the_layer_creates_the_copy_of_head_as_the_agent_and_not_as_root() {
    let layer = image::harness_layer("nunki/demo:base", &provisioning(), &[]);
    assert!(layer.contains("FROM nunki/demo:base"), "{layer}");
    // A named volume mounted over a root-owned directory is born root-owned,
    // and nothing in the container can fix that afterwards (SPEC 4.2 bis).
    // The base image ends on `USER agent`, so this layer must not take root
    // back before creating the directory.
    assert!(
        layer.contains(&format!("RUN mkdir -p {}", nunki::exec::PROOF_AT)),
        "the copy of HEAD has nowhere to live: {layer}"
    );
    assert!(
        !layer.contains("USER root"),
        "root would own the copy, and the agent could not write in it: {layer}"
    );
}

#[test]
fn the_layer_fails_the_build_when_the_harness_is_not_on_path() {
    let layer = image::harness_layer("nunki/demo:base", &provisioning(), &[]);
    // Loudly, at build time. A layer whose PATH points at nothing once
    // shipped, and the failure surfaced much later as `claude: not found`
    // inside a run nobody was watching.
    assert!(layer.contains("command -v claude"), "{layer}");
    assert!(layer.contains("exit 1"), "{layer}");
    // The PATH is absolute: a Dockerfile's ENV does not expand $HOME, and
    // the first version of this shipped `PATH=/.local/bin`.
    assert!(
        layer.contains("ENV PATH=/home/agent/.local/bin:${PATH}"),
        "{layer}"
    );
    assert!(!layer.contains("$HOME"), "{layer}");
}

/// The harness is installed at **every** build, and the layer says so.
///
/// It used to be skipped when the image already carried the binary, on the
/// reasoning that a stack image may ship its own pinned harness. The
/// reasoning was sound; the consequence was not. The layer cached, so the
/// version in an image never moved again, and nothing said which version it
/// was or that it was frozen.
///
/// A mission pinned to a model the image's harness does not know comes back
/// `API Error: 400 Claude Code 2.1.278 does not support this model; version
/// 2.1.280 or newer is required`: two patch versions, and a held mission,
/// for an image built weeks earlier.
#[test]
fn the_harness_is_installed_at_every_build_and_never_served_from_cache() {
    let layer = image::harness_layer("nunki/demo:base", &provisioning(), &[]);

    // The install no longer asks whether the binary is already there — that
    // question froze every image that answered yes.
    assert!(
        !layer.contains("RUN command -v claude > /dev/null || (curl"),
        "the install must not be skipped because the binary happens to exist: {layer}"
    );
    // What it asks instead is whether the build **said** to keep what the
    // image carries. Declared, and defaulting to installing.
    assert!(
        layer.contains("ARG NUNKI_HARNESS_KEEP"),
        "keeping a substitute harness has to be sayable: {layer}"
    );
    assert!(
        layer.contains("RUN [ -n \"${NUNKI_HARNESS_KEEP:-}\" ] || (curl"),
        "{layer}"
    );

    // And the cache is broken above it, or "unconditional" is a word in a
    // Dockerfile that Docker never reads again.
    assert!(layer.contains("ARG NUNKI_HARNESS_BUILD"), "{layer}");
    let arg = layer.find("ARG NUNKI_HARNESS_BUILD").unwrap();
    let install = layer.find("|| (curl").unwrap();
    assert!(
        arg < install,
        "the argument has to come before the install it invalidates: {layer}"
    );

    // What feeds it is `image::build`, with `state::now_rfc3339()` -- a value
    // that differs at every build, which is what makes Docker invalidate from
    // this line down. Asserting that here would mean sleeping a second to
    // watch a clock move, and a test that waits is a test that waits for
    // ever, on every machine.

    // The verification afterwards stays conditional in shape and absolute in
    // effect: whichever way the binary got there, the build fails without it.
    assert!(
        layer.contains("RUN command -v claude > /dev/null || (echo"),
        "{layer}"
    );
}

#[test]
fn a_harness_that_needs_nothing_still_gets_the_mount_points() {
    let layer = image::harness_layer("nunki/demo:base", &Provisioning::default(), &[]);
    assert!(layer.contains("RUN mkdir -p"), "{layer}");
    assert!(
        !layer.contains("command -v "),
        "nothing to check for: {layer}"
    );
}

/// The directories a read-only tree still has to write are created **in the
/// image**, because that is where a named volume takes its ownership from:
/// measured, a volume mounted at a path the image does not carry
/// is born owned by root, and a container with no capability cannot repair
/// it. Depth makes no difference — `packages/web/node_modules` behaves as
/// `target` does.
#[test]
fn the_layer_creates_the_directories_a_read_only_tree_must_write() {
    let layer = image::harness_layer(
        "nunki/demo:base",
        &provisioning(),
        &[
            "target".to_string(),
            "packages/web/node_modules".to_string(),
        ],
    );
    for path in ["target", "packages/web/node_modules"] {
        assert!(
            layer.contains(&format!("RUN mkdir -p /work/tree/{path}\n")),
            "{path} has nowhere to live: {layer}"
        );
    }
    // As the agent: the base image ends on `USER agent`, and this layer must
    // not take root back before creating them.
    assert!(!layer.contains("USER root"), "{layer}");
}

/// A stack that declares none gets none: what is not declared stays closed
/// (SPEC 4.2, rule 3).
#[test]
fn a_stack_that_declares_no_writable_directory_gets_none() {
    let layer = image::harness_layer("nunki/demo:base", &provisioning(), &[]);
    assert!(!layer.contains("/work/tree/"), "{layer}");
}

/// A stack image that ends as root is one this layer cannot serve: the
/// harness keeps its state under the home of whoever installs it, so
/// installed as root it lands in root's home and the only user that runs it
/// cannot read it. Measured on a fixture that had no `agent` user at all —
/// the failure surfaced two steps later as "claude is not on PATH after the
/// install", which sends the reader to the installer instead of to the
/// missing `USER`.
#[test]
fn the_layer_refuses_a_stack_image_that_ends_as_root_and_says_why() {
    let layer = image::harness_layer("nunki/demo:base", &provisioning(), &[]);
    let check = layer
        .find("id -u")
        .unwrap_or_else(|| panic!("nothing checks the user: {layer}"));
    let install = layer
        .find("install.sh")
        .unwrap_or_else(|| panic!("{layer}"));
    assert!(
        check < install,
        "the cause is named before the symptom can happen: {layer}"
    );
    assert!(layer.contains("SPEC 4.2 bis"), "{layer}");
    assert!(
        layer.contains("USER"),
        "it names what is missing, not what broke: {layer}"
    );
}

/// A harness that installs nothing has no home to land in, so there is
/// nothing for the user to be wrong about — and a check that cannot fail is
/// a check worth removing.
#[test]
fn a_harness_that_installs_nothing_is_not_asked_about_the_user() {
    let layer = image::harness_layer("nunki/demo:base", &Provisioning::default(), &[]);
    assert!(!layer.contains("id -u"), "{layer}");
}

/// A project whose rust fragment reads its toolchain from the repository.
fn pinning(dir: &std::path::Path, dockerfile: &str) -> nunki::project::Project {
    let root = dir.join("repo");
    let home = dir.join("home");
    let fragment = home.join("stacks/rust");
    std::fs::create_dir_all(&root).unwrap();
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
        root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.98.0\"\ntargets = [\"wasm32-unknown-unknown\"]\n",
    )
    .unwrap();
    let config = nunki::yaml::from_str("harness: claude-code\nstacks: [rust]\n").unwrap();
    nunki::project::Project::at(root, config, home)
}

const DECLARING: &str = "ARG RUST_VERSION=stable\nARG RUST_TARGETS=\nFROM debian\n";

/// What reaches the engine: the repository's toolchain as build arguments,
/// and the same values on the label a launch reads back.
#[test]
fn the_image_is_built_with_what_the_repository_pins_and_says_so_on_its_label() {
    let dir = tempfile::tempdir().unwrap();
    let project = pinning(dir.path(), DECLARING);
    let build = image::stack_build(&project, "rust", 501, 20).unwrap();
    assert_eq!(
        build.args,
        [
            "UID=501",
            "GID=20",
            "RUST_TARGETS=wasm32-unknown-unknown",
            "RUST_VERSION=1.98.0"
        ]
    );
    assert_eq!(
        build.label,
        "nunki.versions=RUST_TARGETS=wasm32-unknown-unknown;RUST_VERSION=1.98.0"
    );
}

/// Built for a slot, the image carries what the slot's branch pins, not what
/// the repository does. A launch compares the image with the slot's branch, so
/// a branch that changed a pin could otherwise never be served, and neither
/// could the run meant to change it back.
#[test]
fn an_image_built_for_a_slot_carries_what_its_branch_pins() {
    let dir = tempfile::tempdir().unwrap();
    let project = pinning(dir.path(), DECLARING);
    let slot = dir.path().join("slots/two");
    std::fs::create_dir_all(&slot).unwrap();
    std::fs::write(
        slot.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.99.0\"\ntargets = [\"wasm32-unknown-unknown\"]\n",
    )
    .unwrap();

    let build = image::stack_build_from(&project, &slot, "rust", 501, 20).unwrap();
    assert!(
        build.args.contains(&"RUST_VERSION=1.99.0".to_string()),
        "{:?}",
        build.args
    );
    assert!(
        build.label.contains("RUST_VERSION=1.99.0"),
        "{}",
        build.label
    );
    // And the repository's reading is unchanged.
    let repo = image::stack_build(&project, "rust", 501, 20).unwrap();
    assert!(repo.label.contains("RUST_VERSION=1.98.0"), "{}", repo.label);
}

/// A launch refused on a stale image names the command that builds it for
/// that slot, with that slot's name.
#[test]
fn a_stale_image_names_the_rebuild_for_its_slot() {
    let err = nunki::run::RunError::StaleImage {
        image: "nunki/demo-rust:latest".into(),
        slot: "two".into(),
        drift: vec!["RUST_VERSION: the image has \"1.98.0\", the branch pins \"1.99.0\"".into()],
    };
    assert!(
        err.to_string().contains("nunki slot rebuild --slot two"),
        "{err}"
    );
}

/// An argument the Dockerfile does not declare would be dropped by the
/// engine, and the image built on its default as if nothing were wrong.
#[test]
fn a_build_whose_dockerfile_would_drop_a_version_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let project = pinning(dir.path(), "ARG RUST_VERSION=stable\nFROM debian\n");
    let err = image::stack_build(&project, "rust", 501, 20).unwrap_err();
    assert!(matches!(err, image::ImageError::Undeclared { .. }), "{err}");
    assert!(err.to_string().contains("RUST_TARGETS"), "{err}");
}

/// A stand-in engine whose image carries `label`.
fn engine_with(dir: &std::path::Path, label: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let bin = dir.join("engine");
    std::fs::write(
        &bin,
        format!("#!/bin/sh\necho '{{\"nunki.versions\":\"{label}\"}}'\n"),
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    bin.to_string_lossy().into_owned()
}

/// A launch reads what the **slot's** tree pins, on the mission's branch —
/// not the repository as it stood at the last rebuild. The image was built
/// for 1.98.0; the branch moved to 1.99.0, and no agent may start on it.
#[test]
fn a_launch_refuses_an_image_the_branch_has_moved_away_from() {
    let dir = tempfile::tempdir().unwrap();
    let project = pinning(dir.path(), DECLARING);
    let engine = engine_with(
        dir.path(),
        "RUST_TARGETS=wasm32-unknown-unknown;RUST_VERSION=1.98.0",
    );
    let tree = dir.path().join("slot");
    std::fs::create_dir_all(&tree).unwrap();
    std::fs::copy(
        project.root.join("rust-toolchain.toml"),
        tree.join("rust-toolchain.toml"),
    )
    .unwrap();

    nunki::run::image_serves(&project, &tree, "rust", &engine, "nunki/x-rust:latest")
        .expect("the same toolchain serves");

    std::fs::write(
        tree.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.99.0\"\ntargets = [\"wasm32-unknown-unknown\"]\n",
    )
    .unwrap();
    let err = nunki::run::image_serves(&project, &tree, "rust", &engine, "nunki/x-rust:latest")
        .unwrap_err();
    match &err {
        nunki::run::RunError::StaleImage { drift, .. } => {
            assert_eq!(drift.len(), 1, "{drift:?}");
            assert!(drift[0].contains("\"1.98.0\"") && drift[0].contains("\"1.99.0\""));
        }
        other => panic!("{other}"),
    }
    assert!(err.to_string().contains("nunki slot rebuild"), "{err}");
}

/// Runs `script` with `sh -c` in `image`, as the user the image ends on and
/// with no network at all.
fn offline_in(engine: &str, image: &str, script: &str) -> std::process::Output {
    std::process::Command::new(engine)
        .args([
            "run",
            "--rm",
            "--network",
            "none",
            image,
            "sh",
            "-c",
            script,
        ])
        .output()
        .expect("the engine runs")
}

/// pnpm's bundled tar in a Next.js image nunki builds is the pinned tar 8,
/// and what uses pnpm still works (SPEC 4.2): the image is built the way
/// `nunki slot rebuild` builds it, for the default pnpm (12.16.1) on Node
/// 22, then, as the agent's uid and with `--network none`:
///
/// - the tar under pnpm's `dist/node_modules` is [`nunki::init::PNPM_TAR`],
///   and it is the one node-gyp resolves;
/// - `pnpm --version` answers, and an install of a project with no
///   dependency succeeds offline;
/// - node-gyp, through that tar, extracts a headers tarball this test
///   builds from the image's own headers.
///
/// It needs a container engine and the network at build time (the base
/// image, pnpm, Playwright, the pinned tar, the harness):
///
/// ```text
/// cargo test --test image -- --ignored --nocapture
/// ```
#[test]
#[ignore = "builds the Next.js image and runs containers; run by hand"]
fn live_pnpm_s_bundled_tar_is_the_pinned_one_and_pnpm_and_node_gyp_still_work() {
    let engine_bin = std::env::var("HQ_ENGINE").unwrap_or_else(|_| "docker".to_string());
    let has_engine = std::process::Command::new(&engine_bin)
        .arg("version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !has_engine {
        eprintln!("no container engine ({engine_bin}): skipped");
        return;
    }

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("pnpmtar");
    let home = dir.path().join("nunki");
    std::fs::create_dir_all(&root).unwrap();
    for args in [
        &["init", "-q", "-b", "dev"][..],
        &["config", "user.email", "t@example.com"],
        &["config", "user.name", "Test"],
    ] {
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }
    nunki::init::init(&root, &home, &["next".to_string()]).unwrap();
    std::fs::write(
        root.join("package.json"),
        r#"{"name": "pnpm-tar", "private": true, "packageManager": "pnpm@12.16.1"}"#,
    )
    .unwrap();
    std::fs::write(root.join(".nvmrc"), "22\n").unwrap();

    let project = nunki::project::Project::open_at(root.clone(), home.clone()).unwrap();
    image::build(&project, "next", &engine_bin, image::Harness::Install)
        .expect("the Next.js image builds");
    let built = image::base_tag(&project, "next");
    let dist = "/opt/corepack/v1/pnpm/12.16.1/dist";
    let (uid, _) = image::host_ids();

    // The bundled tar, and the one node-gyp's `require('tar')` resolves.
    let out = offline_in(
        &engine_bin,
        &built,
        &format!(
            "set -eu; id -u; \
             node -p \"require('{dist}/node_modules/tar/package.json').version\"; \
             node -p \"require.resolve('tar', {{paths: ['{dist}/node_modules/node-gyp/lib']}})\""
        ),
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], uid.to_string(), "not the agent's uid: {said}");
    assert_eq!(lines[1], nunki::init::PNPM_TAR, "{said}");
    assert!(
        lines[2].starts_with(&format!("{dist}/node_modules/tar/")),
        "node-gyp loads another tar: {said}"
    );

    // pnpm, as the agent, with no network.
    let out = offline_in(
        &engine_bin,
        &built,
        "set -eu; pnpm --version; \
         cd \"$(mktemp -d)\"; \
         printf '%s' '{\"name\":\"probe\",\"version\":\"1.0.0\",\"private\":true}' > package.json; \
         pnpm install --offline; echo installed",
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(said.lines().next(), Some("12.16.1"), "{said}");
    assert!(said.contains("installed"), "{said}");

    // node-gyp's own use of tar: a headers tarball laid out as nodejs.org
    // serves one, built from the headers the image carries, extracted by
    // `node-gyp install --tarball` into a dev dir of its own.
    let out = offline_in(
        &engine_bin,
        &built,
        &format!(
            "set -eu; v=\"$(node -p process.versions.node)\"; work=\"$(mktemp -d)\"; \
             mkdir -p \"$work/src/node-v$v/include\"; \
             cp -R /usr/local/include/node \"$work/src/node-v$v/include/node\"; \
             test -f \"$work/src/node-v$v/include/node/common.gypi\" \
               || printf '{{}}\\n' > \"$work/src/node-v$v/include/node/common.gypi\"; \
             tar -czf \"$work/headers.tgz\" -C \"$work/src\" \"node-v$v\"; \
             node {dist}/node_modules/node-gyp/bin/node-gyp.js install \
               --tarball=\"$work/headers.tgz\" --devdir=\"$work/gyp\"; \
             test -f \"$work/gyp/$v/include/node/node.h\"; \
             test -f \"$work/gyp/$v/include/node/common.gypi\"; \
             echo extracted"
        ),
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success() && said.contains("extracted"),
        "{said}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
