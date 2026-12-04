# ADR-0009 — One published package, at the repository root

- **Status:** Accepted (the user approved one published crate on 2026-12-03, and this placement
  in the blueprint the same day)
- **Date:** 2026-12-03

## Context

Grimoire published six crates: the CLI and five libraries. Each library needed its own README,
crate docs, release, and version bump, and the CLI's catalog had to be packed into a file inside
a crate's folder, because `cargo publish` packages only the files under the package's own
folder.

Agenticforge embeds its catalog ([ADR-0006](0006-embedded-doctrina.md)) and compiles its modules'
Rust files into the binary ([ADR-0007](0007-agent-and-mcp-server-modules.md)). Both live under
`catalog/`, so the package that embeds them must contain that folder.

## Decision

**Decision** (the user approved one crate, and then this placement, on 2026-12-03):

1. One package, `agenticforge`, is published on crates.io. It builds a library and the
   `agenticforge` binary.
2. The package sits at the repository root: the root `Cargo.toml` is both the `[workspace]` and
   the `[package]`, so `src/` and `catalog/` are inside the package. An `include` list keeps
   `docs/`, `.github/`, and `xtask/` out of the published crate.
3. The workspace has one other member, `xtask`, which is never published.
4. The library API serves the binary and `xtask` only. Its crate docs say that it isn't a stable
   API, and the public API is the command ("The public API" in `docs/05-release.md`).
5. Layers inside the package are modules, and `docs/01-architecture.md` says which may use which.

## Consequences

- Good: one name to install, one version, one release step on crates.io.
- Good: the catalog ships inside the crate with no packing step.
- Bad: the module layers aren't enforced by the compiler the way crate boundaries are. Review
  and the architecture document keep them.
- Bad: the published crate must stay under crates.io's upload size limit (checked in task M5.5)
  as modules are added.
- Follow-up: task M1.3 creates the package; task M5.5 publishes it.

## Alternatives considered

- **Several crates, as Grimoire had.** Rejected: more release work, and other projects don't use
  the libraries.
- **The package in `crates/agenticforge/`, with the catalog inside it.** Rejected: contributors
  would find the catalog two folders down, under a crate.

## Revisit when

Another project wants to depend on part of Agenticforge, or the published crate nears crates.io's
size limit.
