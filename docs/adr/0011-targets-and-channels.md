# ADR-0011 — Six targets, seven channels, and GitHub attestations

- **Status:** Accepted (the user named the channels on 2026-12-03, and approved the proposed
  details the same day)
- **Date:** 2026-12-03

## Context

The user asked that Agenticforge be published only on crates.io, Scoop, Homebrew, apt, winget, and
as a Docker package, with compiled binaries for Windows, Linux, and macOS, on both x86-64 (AMD64)
and ARM64, available for download on GitHub.

Grimoire also published to npm and PyPI, and signed its files and image with cosign, a Sigstore
tool that is third party. GitHub's artifact attestations record, in Sigstore's format, which
workflow built a file, through the `actions` organization's actions, which the **Platform**
covers ([ADR-0002](0002-no-third-party-code.md)).

## Decision

**Decision** (the user named the channels, and approved these details, on 2026-12-03):

1. **Targets**, six, built on GitHub's hosted runners:

   | OS | x86-64 | ARM64 |
   | --- | --- | --- |
   | Linux, statically linked with musl | `x86_64-unknown-linux-musl` | `aarch64-unknown-linux-musl` |
   | macOS | `x86_64-apple-darwin` | `aarch64-apple-darwin` |
   | Windows | `x86_64-pc-windows-msvc` | `aarch64-pc-windows-msvc` |

2. **Channels**, seven:

   | Channel | What is published |
   | --- | --- |
   | GitHub Releases | an archive for each target (`.tar.gz`, or `.zip` for Windows), `SHA256SUMS`, and an attestation for each file |
   | crates.io | the `agenticforge` package, through trusted publishing |
   | Homebrew | a formula in the tap `jabbott-iii/homebrew-tap` |
   | Scoop | a manifest in the bucket `jabbott-iii/scoop-bucket` |
   | winget | manifests for `jabbott-iii.Agenticforge`, submitted to `microsoft/winget-pkgs` |
   | apt | `.deb` packages in a signed apt repository on GitHub Pages |
   | Docker | `ghcr.io/jabbott-iii/agenticforge` for `linux/amd64` and `linux/arm64`, built `FROM scratch` with the static Linux binary |

3. GitHub artifact attestations replace cosign signatures, for both the files and the image.
4. npm, PyPI, and every other channel are out of scope.
5. The Homebrew, Scoop, and apt channels install the binary from the GitHub Release, never from a
   separate build.

## Consequences

- Good: every channel ships the same six binaries, which their checksums and attestations tie to
  one workflow run.
- Good: `FROM scratch` leaves nothing in the image but Agenticforge's own files, so there are no
  OS packages to scan or update.
- Bad: the tap and bucket repositories, the GitHub Pages site for apt, its GnuPG signing key, and
  the crates.io trusted publisher are maintainer steps (`docs/05-release.md`).
- Bad: the macOS and Windows binaries aren't signed by Apple or Microsoft, so Gatekeeper and
  SmartScreen may warn users who download them directly. The backlog holds signing, with its
  trigger.
- Follow-up: milestones M5 and M6.

## Alternatives considered

- **Keep npm and PyPI.** Rejected by the user.
- **Keep cosign.** Rejected: third party, and GitHub's attestations cover the same need.
- **A distroless base image.** Rejected: third party, and the static binary needs no base.

## Revisit when

A channel's policy rejects the package, or a GitHub runner for one of the six targets is retired.
