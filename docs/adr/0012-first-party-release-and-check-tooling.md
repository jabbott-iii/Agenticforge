# ADR-0012 — First-party release and check tooling in xtask

- **Status:** Accepted (the user approved the proposed default on 2026-12-03)
- **Date:** 2026-12-03

## Context

`xtask` is the repository's own command-line tool for development tasks, run as
`cargo xtask <command>`. Grimoire's CI ran third-party tools, which
[ADR-0002](0002-no-third-party-code.md) now rules out:

| Tool | What it did |
| --- | --- |
| release-plz | chose the next version from Conventional Commits and wrote `CHANGELOG.md` |
| cargo-deny | checked licenses, advisories, and sources of dependencies |
| cargo-shear | found unused dependencies |
| lychee | checked links in Markdown |
| cargo-auditable, cargo-cyclonedx | embedded and wrote software bills of materials (SBOMs) |
| cosign, Grype | signed and scanned the container image |
| gitleaks | scanned commits for secrets |
| zizmor, actionlint, ShellCheck | audited workflows and shell scripts |

## Decision

**Decision** (the user approved the default on 2026-12-03):

| Need | Replacement |
| --- | --- |
| Versions and changelog | `cargo xtask release prepare`, from Conventional Commits (task M5.6) |
| Dependency policy | `cargo xtask deps`: the package tree, the workflow actions and their pins, and the base image (task M1.5) |
| Unused dependencies | Cargo's own `unused_dependencies` lint, which the workspace denies |
| Links | `cargo xtask links`, an offline check of relative links and anchors, and of absolute links in the README (task M1.6) |
| SBOMs | none: the only packages are first party, and attestations record the build |
| Signing | GitHub artifact attestations ([ADR-0011](0011-targets-and-channels.md)) |
| Image scanning | none: the image is `FROM scratch` |
| Secrets in commits | GitHub secret scanning |
| Checksums | the runner's `sha256sum`, because hashing is cryptography that `dependencies.md` says not to write here |
| Workflow audit | pins and allowed organizations in `cargo xtask deps`; the rest of zizmor's audits are a backlog item |

## Consequences

- Good: every check runs the same locally and in CI, with no tool to install beyond Rust.
- Bad: the first-party checks cover less than the tools they replace: no external advisories
  database, no remote link checks, and no audit of workflow expressions beyond pins.
- Bad: `xtask` grows, and its code needs the same tests as the product.
- Follow-up: tasks M1.5, M1.6, M5.6; the backlog item for a workflow audit.

## Alternatives considered

- **Approve exceptions for the tools.** Rejected: the user approved no exceptions.
- **Run the tools only by hand.** Rejected: a check that CI doesn't run isn't kept.

## Revisit when

An advisory affects a first-party crate that Agenticforge uses, or a workflow change introduces an
expression that only a full audit would catch.
