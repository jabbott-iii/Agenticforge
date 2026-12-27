# 02 — Dependency policy

The policy is `.claude/rules/dependencies.md`, adopted from Doctrina
([ADR-0002](adr/0002-no-third-party-code.md), no third-party code). Its **Project details** name
the Allowed publishers, the Platform, the manifests, and the tree commands. This document keeps
only what that rule leaves to the project: the list of approved exceptions and the register of
build-or-buy decisions.

## Approved exceptions

None. A third-party package, action, tool, or image needs the user's approval and a new decision
record before it is listed here.

## Build-or-buy register

Each need, in the order the rule requires: the Platform first, then a package from the Allowed
publishers, then code written here. "To evaluate" means the task named decides, and records the
result here.

| Need | Decision | Status |
| --- | --- | --- |
| Command-line arguments | Write here, in `src/cli/` | Planned, M2.3 |
| JSON reading and writing, for client configuration and MCP messages | `cargobay-codec` 0.2, wrapped in `src/formats/` ([ADR-0016](adr/0016-cargobay-codec-for-json-and-toml.md)): first party, and it reads all of RFC 8259; the wrapper refuses repeated keys and a byte order mark. `lunaferra-json` 0.1.0 holds no code | Decided, M1.9; wrapped in `src/formats/json.rs`, M4.1 |
| JSON reading in `xtask`, for the output of `cargo metadata` | The package's reader in `src/formats/json.rs`. Until M4.1, `xtask` had a reader of its own, written in M1.5 before `cargo xtask deps` existed to check a crate | Replaced, M4.1 |
| TOML reading and writing, for `.codex/config.toml` | `cargobay-codec` 0.2, wrapped in `src/formats/` ([ADR-0016](adr/0016-cargobay-codec-for-json-and-toml.md)): first party, and its `Document` edits a file without touching the rest; the wrapper removes and replaces tables by their spans. `lunaferra-toml` 0.1.0 holds no code | Decided, M1.9; wrapped in `src/formats/toml.rs`, M4.1 |
| YAML front matter in Doctrina's files | Write here: only the subset Doctrina uses (scalars, lists of strings, and maps of strings one level deep), read by `xtask` | Written in `xtask/src/front_matter.rs`, M2.1 |
| The sections of a Markdown rule | Write here: split a rule at its `## Project details` heading | Written in `src/formats/markdown.rs`, M3.1 |
| `.tar.gz` and `.zip` archives in `xtask` | The runners' `tar` (Platform) and a stored, uncompressed ZIP written here: `cargobay-codec` 0.2.0 has no DEFLATE or ZIP, which are Cargobay's tasks M10.7 and M10.2 ([ADR-0016](adr/0016-cargobay-codec-for-json-and-toml.md)) | Decided, M1.9; built in `xtask/src/release_build/`, M5.2 |
| Debian packages and the apt repository's index | Evaluate `dpkg-deb` (Platform) against writing the `ar` and `tar` files here; GnuPG (Platform) signs the index | To evaluate, M6.5 |
| SHA-256 checksums | The runner's `sha256sum` (Platform); never written here, because hashing is cryptography | Decided, [ADR-0012](adr/0012-first-party-release-and-check-tooling.md) |
| Telling whether a file changed since it was installed | A 64-bit FNV-1a hash written here, from RFC 9923, used only to detect edits and never for security | Written in `src/install/hash.rs`, M2.5; stored in the record of installed entries, `src/install/record.rs`, M2.7 |
| Terminal detection | `std::io::IsTerminal` (Platform) | Decided, [ADR-0013](adr/0013-no-unsafe-code.md) |
| Confined file writes | `std::fs` (Platform), with the checks in [ADR-0010](adr/0010-writes-confined-to-the-project-root.md) | Decided |
| MCP runtime | Write here, in `src/mcp/` | Planned, M4.2 |
| HTTP, TLS, and OAuth | None: out of scope ([ADR-0008](adr/0008-mcp-over-stdio-in-the-binary.md)) | Decided |
| Snapshot tests | A helper written here, in `tests/common/` | Written, `assert_snapshot` in `tests/common/mod.rs`, M2.7 |
| Property tests | A seeded generator written here, SplitMix64 in `src/test_rng.rs`, compiled only for the library's tests | Written, M4.1 |
| Coverage | The `llvm-tools` component of the Rust toolchain (Platform), from a dated nightly toolchain, for branch coverage ([ADR-0017](adr/0017-coverage-on-a-pinned-nightly.md)) | Built, `cargo xtask coverage`, M1.10 |
| Dependency, link, coverage, benchmark, and release checks | `xtask` ([ADR-0012](adr/0012-first-party-release-and-check-tooling.md)) | Built for dependencies (M1.5), links (M1.6), coverage (M1.10), the `list` benchmark (M2.8), the plan of a release run (M5.1), and the build and archive of each release target (M5.2); planned for the rest of the release, M5.3 to M5.5 |
| Versions and the changelog | `cargo xtask release prepare` | Built, M5.6 |
| Signing and provenance | GitHub artifact attestations (Platform) | Decided, [ADR-0011](adr/0011-targets-and-channels.md) |
| Container base image | None: `FROM scratch` | Decided, [ADR-0011](adr/0011-targets-and-channels.md) |

The maintainer's candidate crates, as task M1.9 checked them on 2026-12-04 against crates.io's
API, the published source on docs.rs, and the repositories
([ADR-0016](adr/0016-cargobay-codec-for-json-and-toml.md) has the details). crates.io lists
`jabbott-iii` as the only owner of each, with no team, and each published crate came from the
commit that its repository's `v0.1.0` tag points to.

| Crate | Version | License | MSRV | Dependencies | What it offers | Decision |
| --- | --- | --- | --- | --- | --- | --- |
| `lunaferra-json` | 0.1.0 | MIT | 1.100 | none | No code: the version reserves the name | Not adopted |
| `lunaferra-toml` | 0.1.0 | MIT | 1.100 | none | No code: the version reserves the name | Not adopted |
| `cargobay-codec` | 0.2.0 | Apache-2.0, with a `NOTICE` file | none declared; Cargobay pins Rust 1.100.0 | none, besides a dev dependency for its own tests | JSON and JSONC, TOML 1.1 with an editable document, and QOI images | Adopted for JSON and TOML, the user's choice on 2026-12-04; on `cargo xtask deps`'s first-party list; a dependency of the package from M4.1, which found the same single owner on 2026-12-04; 0.2.0 since 2026-12-27 |

`cargobay-codec` moved from 0.1.0 to 0.2.0 on 2026-12-27, when the maintainer merged Dependabot's
update. The same checks that day found the same owner, license, and `NOTICE` file, still no
dependencies besides the dev dependency, and source from the commit that Cargobay's `v0.2.0` tag
points to. The new version splits one function of the TOML parser into smaller ones and adds
tests. It changes nothing public, so the wrapper in `src/formats/` stayed as it was.

## Updates

Dependabot proposes updates to the workflows' actions, the crates, and the toolchain that
`rust-toolchain.toml` pins, once a week (`.github/dependabot.yml`; the maintainer's choice on
2026-12-04). Every update follows "Updates" in `dependencies.md`: run the tree commands before and
after, and compare. CI runs `cargo xtask deps` on each of Dependabot's pull requests, so an update
that brings in a third-party package or action fails.
