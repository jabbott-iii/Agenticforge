# Subsystem: `release`

The pipeline that builds Agenticforge for six targets and publishes it to seven channels: GitHub
Releases, crates.io, Docker images on the GitHub Container Registry (GHCR), Homebrew, Scoop,
winget, and apt ([ADR-0011](../adr/0011-targets-and-channels.md), targets and channels). It is
made of `cargo xtask release` commands and `.github/workflows/release.yml`, with no third-party
tools ([ADR-0012](../adr/0012-first-party-release-and-check-tooling.md)). `docs/05-release.md`
holds the policy: versions, the public API, and the checklist. The plan is built (M5.1); the rest
is planned, in milestones M5 and M6.

## Why one build, many channels

Every channel ships the same six binaries from one workflow run, so a user can check any copy
against `SHA256SUMS` and its attestation, whichever channel it came from. Channels that need a
manifest (Homebrew, Scoop, winget) point at the GitHub Release's archives instead of building
again. The cost is that every channel waits for the slowest build, and a failed channel job
needs a rerun of that job alone.

## Plan

Built in M5.1 as described here, in `xtask/src/release_plan.rs`.
`cargo xtask release plan --event <event> --ref <ref>` decides the run's mode and writes it for
the workflow. `<event>` is the name of the GitHub Actions event that started the run, and `<ref>`
its fully formed Git ref, as GitHub gives them in `GITHUB_EVENT_NAME` and `GITHUB_REF` (GHA-USES
in `docs/specs.md`):

| Mode | When | Publishes |
| --- | --- | --- |
| dry run | every pull request (`pull_request`, with any ref) and every push to `main` (`push` of `refs/heads/main`) | nothing |
| release | a pushed tag `v<version>` (`push` of `refs/tags/v<version>`) that matches the version in `Cargo.toml` and has a section in `CHANGELOG.md` | everything |
| refuse | a tag that doesn't match, a version with no section, a stale catalog index, or any other event or ref | nothing; the run fails |

It refuses what it doesn't know because a workflow that starts on an event the plan doesn't name,
such as `workflow_dispatch`, or on a push to another branch, is misconfigured. A failed run shows
that at once, where a guessed dry run would hide it, and only the exact tag form can ever publish.

- **The version** is `package.version` in the root `Cargo.toml`. Cargo already requires SemVer
  there, so the plan only checks that each character is one SemVer allows (ASCII letters,
  digits, `.`, `-`, and `+`), which keeps the `version` output on one line. A pre-release, such
  as `0.2.0-rc.1` with the tag `v0.2.0-rc.1`, is a release like any other.
- **The changelog's section** starts with the line `## <version>`, such as `## 0.1.0`, with
  nothing after the version but spaces, as each module's `CHANGELOG.md` writes its sections (the
  maintainer's choice on 2026-12-10). It needs at least one line of text before the next heading
  of level one or two, or the end of the file, because the GitHub Release will take its notes from it
  (M5.4); a heading of level three, such as `### Fixes`, is part of it. A missing
  `CHANGELOG.md`, no such section, an empty one, and two with the same heading are refused.
  `cargo xtask release prepare` will write the sections (M5.6). Only a release reads the
  changelog.
- **The catalog index is stale** when any of the files that `cargo xtask catalog` generates, the
  register, the index, and `src/modules.rs`, differs from what it would write. This is checked in
  every mode. Unlike `catalog --check`, it reads only the working tree, so a tag's checkout needs
  no Git history.

It reports every reason to refuse at once. Its standard output holds only the plan, as two
`name=value` lines, `mode` (`dry-run` or `release`) and `version`, so the workflow can append it
to `$GITHUB_OUTPUT` whole; what it says to people goes to standard error. It exits with code 0
when the run has a plan, 1 when the run is refused or a file can't be read, and 2 for a command
line it can't use: a missing or repeated `--event` or `--ref`, one with no value or a value that
isn't UTF-8, or any other argument. Like the catalog, it never reads a symbolic link.

## Build

Planned in M5.2. For each target, on its own runner ([`docs/03-platforms.md`](../03-platforms.md)):

1. `cargo build --locked --profile dist --target <target>`.
2. A smoke test of the binary: `agenticforge --version` and `agenticforge list`, and on Linux a
   short `agenticforge mcp doctrina` conversation.
3. An archive, `agenticforge-<version>-<target>.tar.gz`, or `.zip` for Windows, holding the binary,
   `LICENSE`, Doctrina's license as `LICENSE-DOCTRINA`, and `README.md`. The runner's `tar`
   writes the `.tar.gz`, and `xtask` writes the `.zip` stored, without compression, as
   `docs/02-dependency-policy.md` records: `cargobay-codec` 0.1.0 has no DEFLATE or ZIP. The
   archive also carries the attribution notices of `cargobay-codec`'s `NOTICE` file, which the
   binary compiles in ([ADR-0016](../adr/0016-cargobay-codec-for-json-and-toml.md)); M5.2
   settles how.
4. The binary's size, written to the job summary with the change from the last release
   ([ADR-0014](../adr/0014-binary-size-tracked.md)).

## Publish

Planned in M5.4 and M5.5, only in release mode:

1. One Linux job collects every archive and writes `SHA256SUMS` with `sha256sum`.
2. `actions/attest` attests every archive and `SHA256SUMS`.
3. The GitHub CLI creates the GitHub Release as a draft, uploads the files, and publishes it, with
   notes from the version's section of `CHANGELOG.md`.
4. `cargo publish --locked` publishes the crate, with a token from
   `rust-lang/crates-io-auth-action` (trusted publishing). The `include` list in `Cargo.toml`
   keeps the crate under crates.io's size limit, which M5.5 checks.

## Channels

Planned in M6, each after the GitHub Release exists:

| Channel | What the job does | Task |
| --- | --- | --- |
| Docker | Builds `ghcr.io/jabbott-iii/agenticforge` for `linux/amd64` and `linux/arm64` from a `Dockerfile` that is `FROM scratch` and only copies the two Linux binaries and the licenses, pushes it, and attests its digest | M6.1 |
| Homebrew | Writes `Formula/agenticforge.rb` with the macOS and Linux archives' URLs and SHA-256 hashes, and pushes it to `jabbott-iii/homebrew-tap` | M6.2 |
| Scoop | Writes `bucket/agenticforge.json` with the Windows archives' URLs and hashes for `64bit` and `arm64`, and pushes it to `jabbott-iii/scoop-bucket` | M6.3 |
| winget | Writes the version, locale, and installer manifests for `jabbott-iii.Agenticforge` (a zip with a portable executable), for a pull request to `microsoft/winget-pkgs` | M6.4 |
| apt | Builds `agenticforge_<version>_amd64.deb` and `_arm64.deb`, regenerates the repository's `Packages` and `Release` files, signs `Release` with GnuPG, and publishes the repository on GitHub Pages | M6.5 |

Each channel task checks its format in `docs/specs.md` first, and decides how the job gets write
access to the other repository, with the maintainer, as `docs/05-release.md` lists.

## Invariants

1. Nothing is published outside release mode.
2. Every channel ships bytes identical to the binary in the GitHub Release's archive for that
   target.
3. The version is the same in `Cargo.toml`, the tag, `--version`, the archives, and every
   channel's manifest.
4. Every archive and package carries `LICENSE` and Doctrina's license.
5. The image contains only the binary and the licenses.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | unit tests of `release plan` for every event and ref, in `xtask/src/release_plan.rs`, and the dry run on every pull request (M5.1, M5.3) |
| 2 | a `release verify` step that compares the binary in every package with the archive's, byte for byte (M5.4, M6.1 to M6.5) |
| 3 | unit tests of each manifest writer (M6.2 to M6.5), and of the plan's version check: a tag that isn't `v<version>`, a changelog with no usable section, and a version that SemVer doesn't allow (M5.1) |
| 4 | unit tests of the archive and package writers that list their contents (M5.2, M6.5) |
| 5 | an image check that lists every file in the image's layers (M6.1) |
