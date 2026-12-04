# ADR-0002 — No third-party code

- **Status:** Accepted (the user's request on 2026-12-03, with the proposed values approved the
  same day)
- **Date:** 2026-12-03

## Context

The maintainer asked that Agenticforge use only first-party code, and that it adopt Doctrina's
`dependencies.md` rule (Doctrina commit `d115223`). That rule allows a package only when the
**Allowed publishers** control every release of it, and a third-party package only when it is
impossible to avoid and the user approves it. It counts CI actions, container base images, and
the tools that CI installs as dependencies too.

On 2026-12-03 Grimoire's workspace had 35 direct third-party crates and 256 third-party packages
in `Cargo.lock`. Its workflows used third-party actions (`sigstore/cosign-installer`,
`taiki-e/install-action`, `zizmorcore/zizmor-action`, and `pypa/gh-action-pypi-publish`) and
installed third-party tools: cargo-deny, cargo-shear, gitleaks, lychee, Grype, ShellCheck,
actionlint, release-plz, cargo-auditable, and cargo-cyclonedx. Its container image was built on
Google's distroless base image.

The maintainer publishes crates of their own with no dependencies on crates.io, such as
`lunaferra-json` and `lunaferra-toml` (MIT, MSRV 1.100), and `cargobay-codec` and
`cargobay-markdown` (Apache-2.0). On 2026-12-03 crates.io listed `jabbott-iii` as the only owner
of each, and each named a repository under `github.com/jabbott-iii`.

## Decision

**Decision** (the user approved the proposed values on 2026-12-03):

1. Adopt `dependencies.md` as the dependency policy, in `.claude/rules/dependencies.md`.
2. **Allowed publishers:** `https://github.com/jabbott-iii` and
   `https://crates.io/users/jabbott-iii`.
3. **Platform**, which doesn't count as a dependency: Rust's toolchain, including the musl that
   it bundles; Linux, macOS, and Windows with the build tools GitHub's runners install; GitHub's
   own services and the actions of the `actions` and `github` organizations; crates.io and
   `rust-lang/crates-io-auth-action`; and each release channel's own tool where that channel
   needs it. The rule's **Platform** value gives the full list.
4. **Approved exceptions:** none. `docs/02-dependency-policy.md` keeps the list.
5. Where a need could be met by a package from the Allowed publishers, evaluate it before writing
   the code here, as the rule's order requires (task M1.9).

## Consequences

- Good: every line that builds, runs, tests, or ships Agenticforge comes from one publisher or
  from the platform, so a compromised third-party package can't reach a user through it.
- Good: the dependency check is mechanical: `cargo xtask deps` (task M1.5) compares the package
  tree, the workflow actions, and the base image with the rule's values.
- Bad: Agenticforge writes its own argument parser, its own JSON and TOML readers and writers
  unless M1.9 adopts the maintainer's crates, its own archive writers, and its own test helpers.
  `docs/00-overview.md` sizes this work.
- Bad: no cryptography may be written here, so features that need it, such as HTTPS or OAuth,
  are out of scope ([ADR-0008](0008-mcp-over-stdio-in-the-binary.md)), and checksums come from
  the OS's `sha256sum` ([ADR-0012](0012-first-party-release-and-check-tooling.md)).
- Bad: the third-party checks Grimoire ran are gone; first-party `xtask` checks replace the ones
  worth keeping ([ADR-0012](0012-first-party-release-and-check-tooling.md)).
- Follow-up: task M1.1 removes the third-party crates and workflow steps; task M1.5 adds the
  check; task M1.9 evaluates the maintainer's crates.

## Alternatives considered

- **Allow small, well-known crates such as `serde`.** Rejected: the rule names popularity and
  size as non-reasons, and the user asked for no third-party code.
- **Keep third-party tools in CI only.** Rejected: the rule counts CI tools and actions as
  dependencies, because they run with the repository's permissions.

## Revisit when

A feature needs something that "When a third-party dependency is allowed" in `dependencies.md`
covers, such as cryptography for a remote MCP transport, or a platform requires a package.
