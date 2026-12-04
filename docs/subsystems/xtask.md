# Subsystem: `xtask`

`xtask` is the repository's own development tool, run as `cargo xtask <command>` through the
alias in `.cargo/config.toml`. It is a workspace member that is never published. It holds the
checks that replace Grimoire's third-party tools, the catalog commands, and the release pipeline
([ADR-0012](../adr/0012-first-party-release-and-check-tooling.md), first-party release and check
tooling). The commands below are planned, each with the task that builds it. An unknown command,
or none, is a usage error: `xtask` says so on standard error and exits with code 2.

## Why one first-party tool

Every check must run the same locally and in CI, with nothing to install beyond Rust
([ADR-0002](../adr/0002-no-third-party-code.md)). Writing them in Rust, in the repository, also
lets them use the `agenticforge` library, for example to parse the catalog the same way the
binary does. What this gives up is everything the third-party tools checked that these don't,
listed in ADR-0012.

## Commands

| Command | What it does | Task |
| --- | --- | --- |
| `deps` | Checks the package tree, the workflows' actions, and the base images against `dependencies.md` | M1.5 |
| `links` | Checks every relative link and anchor in tracked Markdown files, and that the root `README.md` uses only absolute links to this repository that resolve | M1.6 |
| `coverage` | Measures line and branch coverage with the toolchain's `llvm-tools` and prints a report | M1.10 |
| `sync-doctrina --from <checkout>`, `--check` | Copies Doctrina into `catalog/doctrina/`, or checks the copy ([`catalog.md`](catalog.md)) | M2.1 |
| `catalog`, `--check` | Assigns numbers and writes the generated index ([`catalog.md`](catalog.md)) | M2.2 |
| `bench` | Times `agenticforge list` and fails above the budget in `docs/00-overview.md` | M2.8 |
| `new agent <name>`, `new mcp-server <name>` | Scaffolds a module ([`modules.md`](modules.md)) | M4.3 |
| `release plan`, `build`, `prepare`, and the channel commands | The release pipeline ([`release.md`](release.md)) | M5.1, M5.2, M5.6, M6.1 to M6.5 |

## `deps`

Planned in M1.5:

1. Runs `cargo metadata --format-version 1 --locked`, which lists every package for every target,
   and fails on any package that isn't a workspace member or a crate on the first-party list. The
   list lives in `xtask`, and each crate on it has a row in the register in
   `docs/02-dependency-policy.md`, with the date its owners were checked on crates.io.
2. Reads every `uses:` line in `.github/workflows/` and fails unless it names a local workflow
   or an action of the `actions` or `github` organizations, or `rust-lang/crates-io-auth-action`,
   pinned to a full 40-character commit hash.
3. Reads every `FROM` line in every `Dockerfile` and fails unless it is `FROM scratch`.
4. Fails if `.gitmodules` exists.

## `links`

Planned in M1.6. Offline only: it never fetches a URL. For every Markdown file Git tracks, every
relative link must name a file that exists, and every `#anchor` a heading in it, using GitHub's
rules for heading anchors. In the root `README.md`, which crates.io and the release archives show
without the rest of the repository, every link to this repository must be absolute
(`https://github.com/jabbott-iii/Agenticforge/blob/main/…`) and name a file that exists.

## Invariants

1. A third-party package, action, or base image fails `deps`.
2. A broken relative link or anchor fails `links`.
3. No `xtask` command changes a file unless its job is to write one, and every such command has a
   `--check` mode that writes nothing.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | unit tests on fixture `cargo metadata` output, workflows, and Dockerfiles with each kind of violation (M1.5) |
| 2 | unit tests on fixture Markdown with broken links and anchors, and with relative links in a README (M1.6) |
| 3 | each command's tests run its `--check` mode on a clean and a changed fixture (M2.1, M2.2) |
