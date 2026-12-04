# Subsystem: `release`

The pipeline that builds Agenticforge for six targets and publishes it to seven channels: GitHub
Releases, crates.io, Docker images on the GitHub Container Registry (GHCR), Homebrew, Scoop,
winget, and apt ([ADR-0011](../adr/0011-targets-and-channels.md), targets and channels). It is
made of `cargo xtask release` commands and `.github/workflows/release.yml`, with no third-party
tools ([ADR-0012](../adr/0012-first-party-release-and-check-tooling.md)). `docs/05-release.md`
holds the policy: versions, the public API, and the checklist. Everything below is planned, in
milestones M5 and M6.

## Why one build, many channels

Every channel ships the same six binaries from one workflow run, so a user can check any copy
against `SHA256SUMS` and its attestation, whichever channel it came from. Channels that need a
manifest (Homebrew, Scoop, winget) point at the GitHub Release's archives instead of building
again. The cost is that every channel waits for the slowest build, and a failed channel job
needs a rerun of that job alone.

## Plan

Planned in M5.1. `cargo xtask release plan --event <event> --ref <ref>` decides the run's mode and
writes it for the workflow:

| Mode | When | Publishes |
| --- | --- | --- |
| dry run | every pull request and every push to `main` | nothing |
| release | a pushed tag `v<version>` that matches the version in `Cargo.toml` and has a section in `CHANGELOG.md` | everything |
| refuse | a tag that doesn't match, or a stale catalog index | nothing; the run fails |

## Build

Planned in M5.2. For each target, on its own runner ([`docs/03-platforms.md`](../03-platforms.md)):

1. `cargo build --locked --profile dist --target <target>`.
2. A smoke test of the binary: `agenticforge --version` and `agenticforge list`, and on Linux a
   short `agenticforge mcp doctrina` conversation once M4.4 exists.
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
| 1 | unit tests of `release plan` for every event and ref, and the dry run on every pull request (M5.1, M5.3) |
| 2 | a `release verify` step that compares the binary in every package with the archive's, byte for byte (M5.4, M6.1 to M6.5) |
| 3 | unit tests of each manifest writer, and the plan's version check (M5.1, M6.2 to M6.5) |
| 4 | unit tests of the archive and package writers that list their contents (M5.2, M6.5) |
| 5 | an image check that lists every file in the image's layers (M6.1) |
