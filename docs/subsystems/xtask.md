# Subsystem: `xtask`

`xtask` is the repository's own development tool, run as `cargo xtask <command>` through the
alias in `.cargo/config.toml`. It is a workspace member that is never published. It holds the
checks that replace Grimoire's third-party tools, the catalog commands, and the release pipeline
([ADR-0012](../adr/0012-first-party-release-and-check-tooling.md), first-party release and check
tooling). The table below lists each command with the task that builds it. An unknown command,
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

Built in M1.5 as described here, in `xtask/src/deps/`. It runs four checks, reports every problem
it finds, each with its file and line, and exits with code 1 if there is any. It also exits with
code 1, naming the cause, when a check can't run. It exits with code 0 when nothing is wrong, and
with code 2 when the command line has anything after `deps`.

1. Runs `cargo metadata --format-version 1 --locked`, which lists every package for every target,
   and fails on any package that isn't a workspace member or a crate on the first-party list. The
   list lives in `xtask`, as `FIRST_PARTY_CRATES` in `xtask/src/deps/packages.rs`, and each crate
   on it has a row in the register in `docs/02-dependency-policy.md`, with the date its owners
   were checked on crates.io. A listed name counts only when the package comes from crates.io,
   whose `source` is `registry+https://github.com/rust-lang/crates.io-index`, so a Git, path, or
   other registry package with the same name still fails. The list is empty until M1.9.
2. Reads every `uses:` line in the workflows, the `.yml` and `.yaml` files directly in
   `.github/workflows/`, and fails unless it names a local workflow or an action of the `actions`
   or `github` organizations, or `rust-lang/crates-io-auth-action`, pinned to a full
   40-character commit hash. A local workflow is `./.github/workflows/<file>` or
   `$/.github/workflows/<file>`, with no `@`. A local action (any other `./` or `$/` path) fails,
   because `deps` doesn't read its own `uses:` lines, and so does a container action
   (`docker://…`).
3. Reads every `FROM` line in every Dockerfile, a file named `Dockerfile`, `Dockerfile.<name>`, or
   `<name>.Dockerfile`, or the same with `Containerfile`, in any case, and fails unless it is
   `FROM scratch`, with an optional `--platform` flag and `AS <name>`.
4. Fails if `.gitmodules` exists.

### Where the action pins are recorded

In the `uses:` lines themselves: each one names a commit hash, followed by a comment with the
version, such as `# v7.0.1`, and Dependabot updates both. There is no separate record (the
maintainer's choice on 2026-12-04). GitHub's workflow lockfile, `.github/workflows/actions.lock`,
was the alternative: the runner enforces it, and it rejects a commit that exists only in a fork
of the action's repository, which a hash in a `uses:` line can't show. It was left out because
the `gh actions-lock` extension that writes it isn't on the **Platform** list in
`.claude/rules/dependencies.md`, and GitHub's documentation doesn't say whether Dependabot updates
it. The backlog in `docs/roadmap.md` has the trigger for adopting it.

### Which files it reads

The files Git tracks, and the files it doesn't track that `.gitignore` doesn't exclude, as
`git ls-files --cached --others --exclude-standard` lists them. A new workflow or Dockerfile
fails the check before it is committed, and `target/` and `.claude/worktrees/` are never read. A
tracked file deleted from the working tree is skipped. A workflow or Dockerfile that is a symbolic
link fails, and `deps` doesn't follow it.

### What it reads, and what it can't tell

`deps` reads lines, not YAML documents or Dockerfile instructions, so it fails on what it can't
read instead of passing it:

- **Workflows:** it reads a `uses` key at the start of a line, plain or quoted, after an optional
  `- `, with its value on the same line, plain or quoted without escapes, and an optional
  comment. Any other `uses` followed by a colon is unreadable: in a flow mapping
  (`{uses: …}`), with its value on the next line, with escapes, or with an anchor, alias, or tag.
- **Dockerfiles:** a `FROM` line that continues onto the next line, with `\` or the `` ` `` of an
  `escape` directive, is unreadable, and so is any other form than the ones in step 3.
- **JSON:** `cargo metadata` prints JSON, which `xtask/src/json.rs` reads, as RFC 8259 defines
  it, with at most 128 levels of nesting. A crate can't do this yet: M1.9 evaluates the
  maintainer's crates, and needs `deps` first. M4.1 builds the reader that the package uses.

It can't tell:

- whether a pinned commit belongs to the action's repository or only to a fork of it, which
  GitHub serves under the same name; a reviewer checks the hash in pull requests that Dependabot
  didn't open;
- a `uses` key spelled with YAML escapes, such as `"\u0075ses"`, which only a YAML parser could
  decode, and which the backlog item for a workflow audit covers;
- content that a Dockerfile fetches other than its base image: a `# syntax=` directive, which
  makes BuildKit pull a frontend image, `COPY --from=<image>`, `RUN --mount=from=<image>`, and
  `ADD <url>` (see the note on M6.1 in `docs/roadmap.md`).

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
| 1 | unit tests beside the code in `xtask/src/deps/` and `xtask/src/json.rs`, on fixture `cargo metadata` output, workflows, Dockerfiles, and folders with each kind of violation (M1.5) |
| 2 | unit tests on fixture Markdown with broken links and anchors, and with relative links in a README (M1.6) |
| 3 | each command's tests run its `--check` mode on a clean and a changed fixture (M2.1, M2.2) |
