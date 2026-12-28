# 04 — Quality

How tests are written is `.claude/rules/testing.md`, adopted from Doctrina: a failing test means
the code is wrong, every behavior is covered, and no test is weakened to pass. This document
keeps the project's own test layers, its first-party test tools, its checks, and its review
checklists. Each names the task that adds it.

## Test layers

| Layer | Where | What it covers | Task |
| --- | --- | --- | --- |
| Unit | `#[cfg(test)] mod tests` beside the code | One function or type, including every error it returns | from M1.3 |
| Integration | `tests/*.rs` | The library's modules working together, on fixture projects in `tests/fixtures/` | from M2.7 |
| End to end | `tests/cli.rs` | The built binary, run with real arguments in a temporary project: every command, its output, its exit code, and the files it writes | from M2.3; temporary projects from M2.7 |
| Hostile input | beside the code that reads the input | Symbolic links, `..`, oversized and malformed files, deep nesting, and text that isn't UTF-8 | M2.5, M4.1, M4.2 |
| Property | beside the parsers | `read(write(x)) == x` and similar laws, on values from a seeded generator | M4.1 |
| MCP conversation | `tests/mcp.rs` | Scripted messages for each protocol version, sent through `mcp::serve` to a fixture server, with each response compared byte for byte; and conversations in each version with `doctrina`, started as `agenticforge mcp doctrina` from the built binary | M4.2, M4.4 |
| Benchmark | `cargo xtask bench` | The `list` budget in `docs/00-overview.md` | M2.8 |

## First-party test tools

Every test tool is written here or comes with the toolchain
([ADR-0002](adr/0002-no-third-party-code.md)):

- **Snapshots:** a helper in `tests/common/` compares output with a file in
  `tests/snapshots/`. When the output changes, the test fails and writes the new output beside the
  old one; a person reads the difference before replacing the file, as `testing.md` requires
  (M2.7). Built as `assert_snapshot` in `tests/common/mod.rs`: it writes `<name>.new` beside the
  snapshot `<name>`, or in its place when there is none yet, and fails, naming both files; it
  never replaces a snapshot itself, and a passing test removes a `.new` left by an earlier run.
  `.gitignore` keeps the `.new` files out of Git. A snapshot that holds a Doctrina commit or a
  file's hash has them replaced by placeholders first, and the test checks them on its own, so a
  Doctrina sync changes a snapshot only where the text a user sees changes.
- **Generated inputs:** `TestRng` in `src/test_rng.rs`, a SplitMix64 generator compiled only for
  the library's tests, which hold the property tests. A property test runs a fixed range of seeds
  and names the seed in its failure message, so a failure can be run again exactly (M4.1).
- **Fixture projects:** `tests/fixtures/projects/<name>/`, which `TempProject::from_fixture` in
  `tests/common/mod.rs` copies into a fresh temporary folder, so the binary runs in its own copy
  and the fixture never changes. `claude-code/` holds a `CLAUDE.md`, Claude Code's marker, and
  an `AGENTS.md` of the project's own (M2.7). `roadmap/` and `roadmap-decisions/` hold a
  `docs/roadmap.md` and decision records in each layout that the `roadmap` MCP server reads, one
  file each in `docs/adr/` or sections of `docs/decisions.md`; the conversation tests in
  `tests/mcp.rs` run the server on them in place, since it never writes (M4.5). A fixture holds
  only files and folders. A test that needs a variation, such as a file of the user's in the way,
  writes it into its copy.
- **Fixture agents:** `AGENTS` in `src/catalog/fixture.rs`, compiled only for the library's tests, a
  catalog of two agents: one that only reads and searches, with tools of its own, and one with every
  ability. The binary's one agent has no abilities (M4.8), so it can't show what each one adds.
  `tests/cli.rs` has a catalog of its own with two such agents, which it passes to `cli::run` in the
  test's process, because the built binary has only its own catalog (M4.7).
- **Temporary projects:** `TempProject` in `src/temp_project.rs`, compiled only for the
  library's tests, creates a fresh folder under the system's temporary folder for each test and
  removes it afterward, without following the symbolic links in it (M2.5). The hostile-input tests
  build their projects with it while they run, because a symbolic link committed to Git becomes a
  plain file on a Windows checkout.
- **Coverage:** `cargo xtask coverage`, which runs every test on a dated nightly toolchain with
  its `llvm-tools` component, because branch coverage needs an unstable compiler option
  ([ADR-0017](adr/0017-coverage-on-a-pinned-nightly.md), coverage is measured on a pinned
  nightly). It prints line, branch, region, and function coverage for each file and in total,
  writes a line-by-line HTML report, and fails below the **Coverage floor** in `testing.md`
  (M1.10). It counts `src/`, `xtask/src/`, `tests/`, and the agent and MCP server modules in
  `catalog/` ([ADR-0019](adr/0019-coverage-counts-the-modules.md), coverage counts the modules).
  `docs/subsystems/xtask.md` describes it.

## Automated checks

| Check | Command | Added in |
| --- | --- | --- |
| Formatting | `cargo fmt --all --check` | M1.3 |
| Lints | `cargo clippy --workspace --all-targets --locked -- -D warnings` | M1.3 |
| Tests | `cargo test --workspace --locked --no-fail-fast` | M1.3 |
| API docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | M1.3 |
| MSRV | `cargo +<MSRV> check --workspace --all-targets --locked` | M1.7 |
| Dependencies, actions, and base image | `cargo xtask deps` | M1.5 |
| Links in Markdown | `cargo xtask links` | M1.6 |
| Number register, index, and `src/modules.rs` are current, every number on `main` keeps its entry, and every module that changed since `main` has a new version | `cargo xtask catalog --check`, with `origin/main` fetched | M2.2, M4.3 |
| Doctrina copy matches its commit | `cargo xtask sync-doctrina --check --from <checkout>`, with a Doctrina checkout at the commit in `catalog/doctrina/SOURCE` | M2.1 |
| `docs/cli.md` matches the commands | `tests/cli_doc.rs`, in `cargo test` | M2.3 |
| Coverage | `cargo xtask coverage` | M1.10 |
| `list` budget | `cargo xtask bench` | M2.8 |
| Code scanning | CodeQL, on GitHub | M1.7 |
| Secrets in commits | GitHub secret scanning, a repository setting | M1.7 |

## Continuous integration

`.github/workflows/ci.yml` (task M1.7) runs the checks above that exist so far on every pull
request to `main` and every push to `main`: the tests on `ubuntu-24.04`, `macos-15`, and
`windows-2025`, and formatting, lints, the API docs, the MSRV, `cargo xtask deps`,
`cargo xtask links`, the Doctrina copy, the catalog, and `cargo xtask coverage` on
`ubuntu-24.04`. Each check
is a job of its own, so one failure doesn't hide another, and each job installs the toolchain that
`rust-toolchain.toml` pins with rustup, which every runner image includes. The MSRV job reads the
version from the workspace `rust-version`, so the two can't disagree, and the coverage job reads
the nightly it installs from `TOOLCHAIN` in `xtask/src/coverage/mod.rs`, for the same reason. The
Doctrina copy job (task M2.1) reads the commit from `catalog/doctrina/SOURCE`, checks Doctrina
out at that commit into `target/doctrina`, and runs
`cargo xtask sync-doctrina --check --from target/doctrina`. The catalog job (task M2.2) checks
out with `fetch-depth: 0`, which fetches every branch, so `cargo xtask catalog --check` can
compare `catalog/numbers.txt` with the register on `origin/main`, and each module with its
version there (task M4.3). Each task that adds a check
above also adds its job to `ci.yml`, except `cargo xtask bench` (task M2.8): its limit holds only
on the hardware it was set for, so the maintainer runs it on that machine before each release
(`docs/05-release.md`).

`.github/workflows/release.yml` (task M5.3) runs the release dry run on
every pull request to `main` and every push to `main`: the `plan` job runs `cargo xtask release plan`, and six `build (<target>)`
jobs, one for each release target on a runner of that target's OS and CPU, run
`cargo xtask release build`, which builds, smoke-tests, and archives the binary. The
`size report` job writes each binary's size, and its change from the latest release, to the
run's summary ([ADR-0014](adr/0014-binary-size-tracked.md): the size is tracked, and no check
fails because of it). The `checksums` job (task M5.4) collects the six archives and writes their
`SHA256SUMS`. The `package` job (task M5.5) runs `cargo publish --dry-run --locked`, which packages
the crate and builds it from the package, and fails when the package holds a file outside `src/`,
`catalog/`, and the root files, misses a license, or is over crates.io's size limit.
`docs/subsystems/release.md`, "Dry run", says how. For a pushed tag, the same run also publishes
the GitHub Release, once the files of its draft pass `sha256sum -c` and
`gh attestation verify`, and then the crate on crates.io ("Publish" there).

The branch ruleset requires every job of `ci.yml` and `codeql.yml` to pass, as reported by GitHub
Actions, before a pull request merges. It names each job, so a new job is required only once the
maintainer adds it (`docs/05-release.md`, "Maintainer steps"). The repository admin and some
GitHub Apps, Dependabot among them, can bypass the ruleset.

Every action is pinned to a full commit hash and comes from the organizations that
`dependencies.md`'s **Platform** names; `ci.yml` uses only `actions/checkout`, and `release.yml`
also `actions/upload-artifact`, `actions/download-artifact`, `actions/attest`, and crates.io's
`rust-lang/crates-io-auth-action`.
Each workflow gives `GITHUB_TOKEN` no permissions at the top level and read access to the
repository contents in each job, which the analysis in `codeql.yml` extends with permission to
upload its results, and the Doctrina sync with permission to push its branch and open its pull
request. The release dry run's `size report` and `checksums` jobs, which only read the other jobs'
outputs and artifacts, get none. The release's `publish` job gets permission to create the
release, to request the token that Sigstore signs with, and to write attestations, and runs no
code from the repository. The release's `publish (crates.io)` job, which checks out the repository
to run `cargo publish`, gets read access to the contents and permission to request the token that
crates.io exchanges for a publish token, and nothing that writes to the repository.
`codeql.yml` scans the workflows and the Rust code on the same events and weekly. Dependabot
proposes updates to the actions, the crates, and the pinned toolchain each week
(`.github/dependabot.yml`), and each of its pull requests runs CI like any other.

`.github/workflows/doctrina-sync.yml` (task M3.4) brings Doctrina's changes in, each Monday and
when run by hand. It checks out `main` and Doctrina's `main`, runs `cargo xtask sync-doctrina`
and `cargo xtask catalog`, and when `catalog/` or the index changed, commits them on the
`doctrina-sync` branch and opens a pull request from it, with the two commands' report as its
description and a title whose type follows "Versioning" in `docs/05-release.md`. While that pull
request is open, each run refreshes its branch and description, so at most one is open. A run
pushes only when the branch's files differ, and leaves an open pull request's branch alone when it
holds a commit the workflow didn't make, such as the maintainer's `cargo xtask catalog --rename`.
Only the step that pushes and calls `gh` holds the token, so the build and the sync run without
one. Because `GITHUB_TOKEN` opens the pull request, GitHub holds its `ci.yml` and `codeql.yml`
runs until the maintainer approves them on it (GHA-TOKEN in `docs/specs.md`); the checks then run
as on any pull request. The workflow needs the repository setting "Allow GitHub Actions to create
and approve pull requests" (`docs/05-release.md`, "Maintainer steps").

## Review checklists

For every pull request:

- The task's `Accept` results hold and its `Verify` commands ran, as `docs/roadmap.md` asks.
- No third-party package, action, tool, or image was added, and `cargo xtask deps` passes.
- No test was weakened: run the two diff checks in "Before finishing" in `testing.md`.
- Each document the change affects was updated in the same change ("Documentation" in
  `AGENTS.md`).

For a change to what Agenticforge writes in a project:

- The plan shows every file before anything is written.
- An end-to-end test in `tests/cli.rs` covers the change, on all three operating systems.
- The client locations it relies on were checked against their sources, and `docs/specs.md` says
  so.
- A change to how `src/clients/agent.rs` writes agents gives each agent it changes a new version,
  because `agenticforge update` writes an agent's files again only then.

For a new module:

- It was written with `cargo xtask new`, and has a `README.md`, a `CHANGELOG.md`, and a number
  from `cargo xtask catalog`.
- A change to it after it reached `main` raises its version and adds a section for that version
  at the head of its `CHANGELOG.md`, unless the change touches only those two files.
- An agent says which clients can keep its tool limits.
- An MCP server's tools have tests for each argument and each error.
