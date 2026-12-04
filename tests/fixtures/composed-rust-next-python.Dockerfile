# Composed by nunki from the fragments of rust, then next, python (SPEC 4.2,
# "plusieurs stacks"). Do not edit: `nunki slot rebuild` writes it again.
# The coder's image for a Rust project, built by `nunki slot rebuild`.
ARG BASE=debian:bookworm-slim
# Node's stage, for adding Next.js onto another stack's image (SPEC 4.2,
# "plusieurs stacks"). `COPY --from` does not expand a variable, hence a stage.
ARG NODE=22
# Python's stages, for adding it onto another stack's image (SPEC 4.2,
# "plusieurs stacks"): the interpreter comes from the official image rather
# than being reinstalled, so its OpenSSL stays the one Debian patches and the
# image scan sees. `COPY --from` does not expand a variable, hence a stage.
ARG PYTHON=3.12
ARG UV_VERSION=0.12.17
FROM node:${NODE}-bookworm-slim AS nunki-next-node

# `osv-scanner`, built from its tagged source rather than downloaded. A
# release carries the Go it was built with, and 2.7.0's is 1.27.0, whose
# standard library the image scan reports four high advisories against, each
# with a fix (CVE-2026-78667, -78669 and -97031 in 1.27.2, CVE-2026-111943
# in 1.27.3). Built with a Go that carries them, the binary carries none.
# 2.7.1 rather than 2.7.0 for a module: 2.7.0 carries golang.org/x/net
# v0.61.0 (CVE-2026-78661, fixed in v0.62.0). 2.7.1's go.mod, read from its
# tag, requires go 1.27.3 and carries golang.org/x/net v0.62.0.
#
# `go install` checks every module it fetches against Go's checksum
# database, which is what a release's SHA256SUMS were checked for.
# `GOTOOLCHAIN=local` keeps this image's Go: a module asking for a newer one
# would otherwise download it, advisories and all. `CGO_ENABLED=0` makes the
# binary static, so it runs on any base. Raising Go is raising the tag below;
# raising osv-scanner is raising `OSV_SCANNER`.
FROM golang:1.27.3-bookworm AS nunki-next-osv-scanner
ARG OSV_SCANNER=2.7.1
RUN CGO_ENABLED=0 GOTOOLCHAIN=local GOBIN=/out \
    go install -trimpath -ldflags='-s -w' \
      github.com/google/osv-scanner/v2/cmd/osv-scanner@v${OSV_SCANNER}
FROM python:${PYTHON}-slim-bookworm AS nunki-python-runtime
FROM ghcr.io/astral-sh/uv:${UV_VERSION} AS nunki-python-uv

# `osv-scanner`, built from its tagged source rather than downloaded. A
# release carries the Go it was built with, and 2.7.0's is 1.27.0, whose
# standard library the image scan reports four high advisories against, each
# with a fix (CVE-2026-78667, -78669 and -97031 in 1.27.2, CVE-2026-111943
# in 1.27.3). Built with a Go that carries them, the binary carries none.
# 2.7.1 rather than 2.7.0 for a module: 2.7.0 carries golang.org/x/net
# v0.61.0 (CVE-2026-78661, fixed in v0.62.0). 2.7.1's go.mod, read from its
# tag, requires go 1.27.3 and carries golang.org/x/net v0.62.0.
#
# `go install` checks every module it fetches against Go's checksum
# database, which is what a release's SHA256SUMS were checked for.
# `GOTOOLCHAIN=local` keeps this image's Go: a module asking for a newer one
# would otherwise download it, advisories and all. `CGO_ENABLED=0` makes the
# binary static, so it runs on any base. Raising Go is raising the tag below;
# raising osv-scanner is raising `OSV_SCANNER`.
FROM golang:1.27.3-bookworm AS nunki-python-osv-scanner
ARG OSV_SCANNER=2.7.1
RUN CGO_ENABLED=0 GOTOOLCHAIN=local GOBIN=/out \
    go install -trimpath -ldflags='-s -w' \
      github.com/google/osv-scanner/v2/cmd/osv-scanner@v${OSV_SCANNER}
FROM ${BASE}

# Passed by nunki at build time: the human's own ids, so that what the agent
# writes belongs to the human on the host.
ARG UID=1000
ARG GID=1000
# What the repository pins, passed by nunki at build time from `versions.txt`
# beside this file (SPEC 4.2). The defaults stand when the repository pins
# nothing: `stable`, and no component or target beyond the battery's own.
ARG RUST_VERSION=stable
ARG RUST_COMPONENTS=
ARG RUST_TARGETS=

# `upgrade`, and not only `update`. The packages inherited from the base tag
# keep the versions that tag was cut with, so a security fix Debian published
# since would never reach a freshly built image — pulling the tag again does
# not help while the tag itself has not been rebuilt.
#
# A package that arrives with the base image and is installed by no line
# here — `libpcre2-8-0` 10.42-1, for instance, carrying CVE-2026-86145 and
# CVE-2026-89161, both HIGH, both with a fix published — is moved by nothing
# but this one. `apt-get upgrade` takes that one to 10.42-1+deb12u1 in the
# base image itself.
RUN apt-get -qq update \
 && apt-get -qq -y upgrade \
 && apt-get -qq install --no-install-recommends -y \
      ca-certificates curl git build-essential pkg-config tmux jq \
 && rm -rf /var/lib/apt/lists/*

# `trufflehog` is what finds the secrets gate 8 reports (SPEC 4.4). It is not
# a stack fragment but a tool of the scan itself — the same for Rust, Python or
# Next.js, since a secret has no ecosystem — and it enters here, at build time
# on the host, never downloaded from inside an agent's container.
#
# Pinned and checked against the checksums its release publishes: a binary
# nobody verifies is a dependency nobody reviewed (section 7). Raising the
# version means raising the two sums with it, and the build fails loudly if
# they disagree.
#
# `gitleaks` is not the tool here because the image scan refuses it, rightly:
# its 8.30.1 binary carries 33 critical or high advisories **with fixes
# published**, from `golang.org/x/crypto v0.35.0` — thirteen months stale at
# its own release. This one is current at the pinned version, and being a Go
# binary the scan keeps looking inside it at every build. A tool the gate cannot inspect would not be safer,
# it would only stop being asked about.
ARG TRUFFLEHOG=3.97.5
RUN set -eu; \
    case "$(dpkg --print-architecture)" in \
      amd64) arch=amd64; sum=e3d97199c565c37ca6152750197f667e08ae6a1edf5911fbdec168622b28620c ;; \
      arm64) arch=arm64; sum=e5c8b2418b0a7c78cf4c47ac783c52c63f989e4e536cfe328b5271e819b6d52d ;; \
      *) echo "trufflehog ships no build for $(dpkg --print-architecture)" >&2; exit 1 ;; \
    esac; \
    curl -fsSL -o /tmp/trufflehog.tgz \
      "https://github.com/trufflesecurity/trufflehog/releases/download/v${TRUFFLEHOG}/trufflehog_${TRUFFLEHOG}_linux_${arch}.tar.gz"; \
    echo "${sum}  /tmp/trufflehog.tgz" | sha256sum -c -; \
    tar -xzf /tmp/trufflehog.tgz -C /usr/local/bin trufflehog; \
    rm /tmp/trufflehog.tgz; \
    trufflehog --version

# The group may already exist under that id (on macOS, gid 20 is `dialout`
# here); either way the agent ends up in it.
RUN groupadd -g ${GID} agent || true \
 && useradd -m -u ${UID} -g ${GID} -s /bin/bash agent

# Mount points, created by root because they sit at the filesystem root, then
# handed to the agent: a named volume mounted over a root-owned directory is
# born root-owned, and the toolchain cannot write in it (SPEC 4.2 bis). The
# agent cannot create them itself — it is not root, which is the point.
RUN mkdir -p /work/tree /work/mission /run/nunki \
 && chown -R ${UID}:${GID} /work /run/nunki

USER agent
ENV RUSTUP_HOME=/home/agent/.rustup \
    CARGO_HOME=/home/agent/.cargo \
    PATH=/home/agent/.cargo/bin:${PATH}

# The toolchain the repository's `rust-toolchain.toml` names, with its
# components and targets, installed here because inside a run rustup cannot
# fetch one: `static.rust-lang.org` is on no allowlist. `clippy` and `rustfmt`
# whatever the repository says, since the battery calls both. With
# `--network none`, an image built this way for `1.98.0` and
# `wasm32-unknown-unknown,x86_64-unknown-linux-musl` answers `rustc 1.98.0`
# under a `rust-toolchain.toml` pinning it, and lists all three targets.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
  | sh -s -- -y --no-modify-path --profile minimal \
      --default-toolchain ${RUST_VERSION} \
      --component clippy,rustfmt${RUST_COMPONENTS:+,${RUST_COMPONENTS}} \
      ${RUST_TARGETS:+--target ${RUST_TARGETS}}

RUN mkdir -p /home/agent/.cargo/registry /home/agent/.harness

# The two commands the battery and the campaign call, installed in the
# project's own image because they are what this stack declares and not
# something nunki brings. `prepush.sh` beside this file runs
# `cargo deny check`; an image without it fails gate 6 for a reason no
# agent can repair — the image is built from this file, on the host, and no
# agent can reach it. A coder can diagnose that hole correctly and still
# spend every attempt on it.
#
# The mutation campaign gate 7 plays (SPEC 4.4). Installed here, in the
# project's own image, because the campaign is what this stack declares and
# not something nunki brings: `mutation.sh` beside this file is what calls it.
# cargo-mutants 27.1.0 costs this image 20 s and 115 MB at build time and
# none at campaign time — which is the right way round, since
# `nunki slot rebuild` is rare and a campaign is not.
#
# What stays of the build is the binary and the lockfile it was built from,
# kept where an image scanner finds it. The registry is emptied: it held the
# sources of every dependency — 117 MB, each with its own development
# lockfile, which describes nothing installed here and which Trivy read as a
# vulnerable `regex`. The kept lockfile is named
# `Cargo.lock`, in a folder of its own: a scanner recognises it by that name
# and no other. The registry directory stays, empty, as the mount point of the
# slot's cargo cache.
#
# Both are nunki's tools, not the repository's, so this file pins them and
# `versions.txt` does not (SPEC 4.2). Without `--version`, `cargo install`
# takes whatever crates.io serves on the day of the build, and two images of
# one project carry two tools. 27.1.0 is the cargo-mutants every measurement
# in `mutation.sh` cites; 0.20.2 is the cargo-deny the images carried when
# they were pinned. Raising either is a decision of its own: change the
# default here, or pass `--build-arg`.
ARG CARGO_MUTANTS=27.1.0
ARG CARGO_DENY=0.20.2
RUN cargo install cargo-mutants --version "${CARGO_MUTANTS}" --locked \
 && cargo install cargo-deny --version "${CARGO_DENY}" --locked \
 && mkdir -p /home/agent/.cargo/installed/cargo-mutants \
              /home/agent/.cargo/installed/cargo-deny \
 && cp /home/agent/.cargo/registry/src/*/cargo-mutants-*/Cargo.lock \
       /home/agent/.cargo/installed/cargo-mutants/Cargo.lock \
 && cp /home/agent/.cargo/registry/src/*/cargo-deny-*/Cargo.lock \
       /home/agent/.cargo/installed/cargo-deny/Cargo.lock \
 && rm -rf /home/agent/.cargo/registry/*

# Debug info stays in the object files instead of being copied into every
# linked binary. `cargo test` links the crate into one binary per test target,
# several at once, and with the debug info inside each link can exhaust the
# container's memory: measured on a 170,000-line crate with 17 test targets,
# GNU ld reached 13.6 GB across concurrent links and the kernel killed it. It
# is also time: an incremental `cargo test --no-run` there took 51 s with the
# default and 18 s with this, which is what a mutation campaign pays per
# mutant. Set here, in the environment of every cargo the agent, the battery
# and the campaign run, rather than in the repository's `Cargo.toml`: it is a
# property of this image, and the project's own profile is the project's.
# Debuggers and backtraces still read the full info from `target/`.
ENV CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=unpacked

# Next.js, added by nunki onto the image of this project's primary stack
# (SPEC 4.2, "plusieurs stacks"). Starts as the agent, ends as the agent.
USER root
# `procps`: Stryker spawns `ps` to find its children (see the Next.js image).
RUN apt-get -qq update \
 && apt-get -qq install --no-install-recommends -y procps \
 && rm -rf /var/lib/apt/lists/*
COPY --from=nunki-next-node /usr/local/bin/node /usr/local/bin/node
COPY --from=nunki-next-node /usr/local/lib/node_modules /usr/local/lib/node_modules
COPY --from=nunki-next-node /usr/local/include/node /usr/local/include/node
RUN ln -sf ../lib/node_modules/corepack/dist/corepack.js /usr/local/bin/corepack \
 && ln -sf ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && ln -sf ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
 && node --version
COPY --from=nunki-next-osv-scanner /out/osv-scanner /usr/local/bin/osv-scanner
RUN osv-scanner --version
# pnpm, baked in rather than fetched on first use.
#
# `corepack enable` only enables it: the binary is downloaded from
# `registry.npmjs.org` the first time it runs, into the **calling user's**
# `~/.cache/node/corepack`. Prepared as root and then handed to `agent`, that
# cache is the wrong user's, and the agent fetches it again — which fails
# outright when the network is closed. `COREPACK_HOME`
# puts it somewhere both users read.
ARG PNPM=12.16.1
ENV COREPACK_HOME=/opt/corepack
RUN corepack enable pnpm \
 && corepack prepare pnpm@${PNPM} --activate \
 && chmod -R a+rX /opt/corepack \
 && pnpm --version

# pnpm's bundled node-tar, replaced with one that carries its fixes: see
# `pnpm_tar_step` in nunki's `src/init.rs` for the rule. The pinned tar moves
# forward with pnpm, and the step can go once the default `PNPM` above
# bundles tar 8.0.2 or later.
RUN set -eu; \
    pin='8.0.2'; sum='d6478bfdd0555f0ce58938a756320b795fea6762b734d545a60e093358774443942456a648b666cd56c22574ba985f75fff37049a09b43482a98dc3313e13108'; gyps=' 11.5.0 12.3.0 '; \
    dist="${COREPACK_HOME}/v1/pnpm/${PNPM}/dist"; \
    bundled="$dist/node_modules/tar"; \
    have=''; \
    version_of() { sed -n 's/^[[:space:]]*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$1/package.json" 2>/dev/null | head -n 1; }; \
    plain() { printf '%s\n' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; }; \
    at_least() { [ "$(printf '%s\n%s\n' "$1" "$2" | sort -t. -k1,1n -k2,2n -k3,3n | head -n 1)" = "$2" ]; }; \
    warn() { echo "nunki: WARNING: pnpm ${PNPM} keeps its bundled tar ${have:-of unknown version}, at $bundled: $1. It stays open to the advisories tar 8.0.2 fixes, GHSA-gvrf-jx37-rjv5, GHSA-mhqm-9wj8-w7r4, GHSA-7c32-79xj-j3jp, CVE-2026-140230 and CVE-2026-140231 among them. A pnpm that bundles tar 8.0.2 or later clears them; none had been released on 2026-12-04." >&2; }; \
    if [ ! -d "$dist" ]; then echo "nunki: pnpm ${PNPM} is not where corepack installs it, $dist: corepack's layout changed, and the step that replaces pnpm's bundled tar would check nothing" >&2; exit 1; fi; \
    if [ ! -e "$bundled" ]; then echo "nunki: pnpm ${PNPM} bundles no tar in $dist/node_modules: nothing to replace"; exit 0; fi; \
    found="$(version_of "$bundled")"; \
    if ! plain "$found"; then warn "its version cannot be read"; exit 0; fi; \
    have="$found"; \
    if at_least "$have" "$pin"; then echo "nunki: pnpm ${PNPM} bundles tar $have, at or above $pin: left alone"; exit 0; fi; \
    node_major="$(node --version | sed -n 's/^v\([0-9][0-9]*\)\..*/\1/p')"; \
    if [ "${node_major:-0}" -lt 22 ]; then warn "tar $pin needs Node 22 or later, and this image has $(node --version)"; exit 0; fi; \
    gyp="$(version_of "$dist/node_modules/node-gyp")"; \
    case "$gyps" in *" ${gyp:-none} "*) ;; *) warn "it serves node-gyp ${gyp:-(none found)}, which nobody measured with tar $pin"; exit 0 ;; esac; \
    work="$(mktemp -d)"; \
    curl -fsSL -o "$work/tar.tgz" "https://registry.npmjs.org/tar/-/tar-$pin.tgz"; \
    echo "$sum  $work/tar.tgz" | sha512sum -c -; \
    mkdir "$work/tar"; \
    tar -xzf "$work/tar.tgz" -C "$work/tar" --strip-components=1 --no-same-owner; \
    if ! node -e 'require(process.argv[1])' "$work/tar"; then rm -rf "$work"; warn "tar $pin does not load under $(node --version)"; exit 0; fi; \
    rm -rf "$bundled"; \
    mv "$work/tar" "$bundled"; \
    chmod -R a+rX "$bundled"; \
    rm -rf "$work"; \
    echo "nunki: pnpm ${PNPM}'s bundled tar $have replaced with $(version_of "$bundled")"

# Chromium for the integrator's battery, installed here and nowhere else.
#
# Playwright downloads its browsers from its own CDN, which no role's
# allowlist names and none should: the coder has no use for a browser, and
# the integrator must not be able to fetch one mid-run. So they come with the
# image, in a path both users read.
#
# The version is pinned and **written down**, because a project whose
# `@playwright/test` does not match gets "Looks like Playwright was just
# installed or updated. Please run `playwright install`" — advice it cannot
# follow in here. `system.sh` reads this file and says so instead.
#
# The version is the project's: `versions.txt` reads the one its lockfile
# resolved, and `nunki slot rebuild` passes it here. The default below serves
# only a project that locks no `@playwright/test`.
ARG PLAYWRIGHT=1.63.0
ENV PLAYWRIGHT_BROWSERS_PATH=/opt/playwright
RUN npx --yes playwright@${PLAYWRIGHT} install --with-deps chromium \
 && printf '%s\n' "${PLAYWRIGHT}" > /opt/playwright/nunki-version \
 && chmod -R a+rX /opt/playwright

# And then npm goes, with the cache the line above left behind.
#
# This stack installs with pnpm, through corepack, and never calls npm — but
# npm ships inside the Node image with a dependency tree of its own, and that
# tree is what the image scan reports: critical or high advisories **with
# fixes published**, `tar` 7.5.11 among them, none of them from a line of
# this file. Upgrading npm to its latest does not clear them: its bundled
# tree is always a patch or two behind whatever the advisory database knows.
#
# So it is removed rather than chased. It is the last line that needs it —
# `npx` above is how Playwright arrives — and corepack, which is a separate
# package, is what keeps pnpm working. The scan comes back clean.
RUN rm -rf /usr/local/lib/node_modules/npm /usr/local/bin/npm /usr/local/bin/npx /root/.npm \
 && pnpm --version \
 && node --version \
 && ! command -v npm

USER agent

# `NEXT_TELEMETRY_DISABLED` is a perimeter rule, not a preference: Next.js
# phones home to a domain rule 6 does not name, and the refusal would read as
# a flaky network rather than as the rule it is.
ENV NEXT_TELEMETRY_DISABLED=1 \
    PNPM_HOME=/home/agent/.local/share/pnpm \
    PATH=/home/agent/.local/share/pnpm:${PATH}

RUN mkdir -p /home/agent/.local/share/pnpm/store /home/agent/.harness

# Python, added by nunki onto the image of this project's primary stack
# (SPEC 4.2, "plusieurs stacks"). Starts as the agent, ends as the agent.
USER root
RUN apt-get -qq update \
 && apt-get -qq install --no-install-recommends -y \
      libsqlite3-0 libreadline8 libncursesw6 netbase tzdata \
 && rm -rf /var/lib/apt/lists/*
COPY --from=nunki-python-runtime /usr/local/ /usr/local/
RUN ldconfig && python3 --version
COPY --from=nunki-python-uv /uv /uvx /usr/local/bin/
COPY --from=nunki-python-osv-scanner /out/osv-scanner /usr/local/bin/osv-scanner
RUN osv-scanner --version
USER agent

# `UV_PYTHON_DOWNLOADS=never` is a perimeter rule, not a preference: without
# it `uv` fetches an interpreter from a forge the coder's allowlist does not
# name (SPEC 4.1 bis, rule 6), and the failure would read as a flaky network
# rather than as the rule it is. The base image's Python is the one this
# stack runs.
#
# `UV_LINK_MODE=copy` because the cache is a named volume and the tree is a
# bind mount: hardlinking across the two filesystems cannot work, and uv
# warns and falls back on every sync without it.
ENV UV_PYTHON_DOWNLOADS=never \
    UV_LINK_MODE=copy \
    UV_CACHE_DIR=/home/agent/.cache/uv \
    PATH=/home/agent/.local/bin:${PATH}

RUN mkdir -p /home/agent/.cache/uv /home/agent/.harness
