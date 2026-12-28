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
| `links` | Checks every relative link and anchor in the repository's Markdown files, and that the root `README.md` uses only absolute links to this repository that resolve | M1.6 |
| `coverage` | Measures line, branch, region, and function coverage with a pinned nightly's `llvm-tools`, prints a report, and fails below the floors | M1.10 |
| `sync-doctrina --from <checkout>`, `--check` | Copies Doctrina into `catalog/doctrina/`, or checks the copy ([`catalog.md`](catalog.md)) | M2.1 |
| `catalog`, `--check`, `--rename <old> <new>` | Numbers the catalog's entries in the register and writes the generated index and `src/modules.rs`, or checks them, the numbers on `main`, and the modules' versions ([`catalog.md`](catalog.md)) | M2.2, M4.3 |
| `bench` | Times `agenticforge list` and fails above the budget in `docs/00-overview.md` | M2.8 |
| `new agent <name>`, `new mcp-server <name>` | Writes a module from its template and numbers it ([`modules.md`](modules.md)) | M4.3 |
| `release plan --event <event> --ref <ref>` | Decides whether a run of the release workflow is a dry run or a release, or refuses it ([`release.md`](release.md), "Plan") | M5.1 |
| `release build --target <target> --out <dir>` | Builds the binary for one release target with the `dist` profile, smoke-tests it, and writes its archive in `<dir>` ([`release.md`](release.md), "Build") | M5.2 |
| `release prepare [--dry-run]` | Chooses the next version from the Conventional Commits since the last release, and writes it to `Cargo.toml` and `Cargo.lock` with its section of `CHANGELOG.md`, or with `--dry-run` only prints the section ([`release.md`](release.md), "Prepare") | M5.6 |
| `release notes` | Prints the release's notes: the section of `CHANGELOG.md` for the version in `Cargo.toml` ([`release.md`](release.md), "Publish") | M5.4 |
| The channel commands, such as `release verify` | The rest of the release pipeline ([`release.md`](release.md)) | M6.1 to M6.5 |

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
   other registry package with the same name still fails. The list holds `cargobay-codec`, which
   M1.9 adopted ([ADR-0016](../adr/0016-cargobay-codec-for-json-and-toml.md)).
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
- **JSON:** `cargo metadata` prints JSON, which the package's reader in `src/formats/json.rs`
  reads, as RFC 8259 defines it, with at most 64 levels of nesting and 1 MiB of text. `xtask`
  depends on the `agenticforge` library for it, so the repository has one JSON reader (M4.1).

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

Built in M1.6 as described here, in `xtask/src/links/`. It works offline: it never fetches a URL.
It reads the same files as `deps` (see "Which files it reads" above), and checks every Markdown
file among them, a file whose name ends in `.md` in any case. It reports every problem it finds,
each with its file and line, and exits with code 1 if there is any, or if a file can't be read or
a Markdown file isn't UTF-8. It exits with code 0 when nothing is wrong, and with code 2 when the
command line has anything after `links`.

- **Relative links:** each one must name a file or a folder in the repository: one of the files
  it reads that is present, or a folder that holds one. A path starts in the folder of the file
  that holds the link, or at the repository root when it starts with `/`, as GitHub resolves
  them. A path that ends with `/` must name a folder. A `..` that leads above the root fails:
  GitHub would resolve it to another branch or repository, which `links` can't check offline. The
  path is percent-decoded first, and a query (`?…`) is ignored.
- **Absolute links to this repository:** each link to
  `https://github.com/jabbott-iii/Agenticforge/blob/main/<path>` or `…/tree/main/<path>`, with
  the scheme, host, owner, and name in any case, must name a file or folder in the same way, with
  `<path>` starting at the root. Other links to GitHub, such as issues or another branch, and
  links to other sites, aren't checked.
- **Anchors:** in a link to a Markdown file, a `#anchor` must be the anchor of one of its headings,
  as GitHub makes them (GH-ANCHORS in `docs/specs.md`), compared exactly after percent-decoding.
  A fragment on a link to a folder or to another kind of file, such as `#L10` on a source file,
  isn't checked.
- **The root `README.md`:** crates.io and the release archives show it without the rest of the
  repository, so it may hold no relative links at all, not even `#anchor`. Each link to a file
  here is absolute, and is checked as above.
- **The placeholder:** a link whose whole destination is `…` is a placeholder in an example, such
  as `[v1.2.0 release notes](…)` in `.claude/rules/writing.md`, and isn't checked (the
  maintainer's choice on 2026-12-04). That rule's text comes from Doctrina, so it can't change
  here, and `catalog/doctrina/` carries the same line.
- **Symbolic links:** a Markdown file that is a symbolic link fails, and `links` doesn't follow it.
  A link to one counts as a link to a file, with its anchor unchecked.

### What it reads in Markdown

`xtask/src/links/markdown.rs` reads the parts of GitHub Flavored Markdown (GFM in
`docs/specs.md`) that decide what is a link: code spans and fenced code blocks, which hold no
links; backslash escapes; inline links and images, `[text](destination "title")`; link reference
definitions, `[label]: destination`; autolinks, `<https://…>`; the extended autolinks that start
with `http://` or `https://`; and the `href` and `src` attributes of HTML tags. It skips YAML front
matter at the start of a file, and HTML comments.

It reads lines, not a document tree, so it approximates the rest of GFM. Each approximation reads
more text as links, never less, so a mistake shows up as a reported problem instead of a link
that goes unchecked:

- A code fence opens and closes at any indentation, so fences inside list items work. A fence
  that never closes fails, because one that GitHub would end with its list item would otherwise
  hide the rest of the file.
- Text indented four spaces is read as prose, not as an indented code block. Write code in
  fenced blocks, as `.claude/rules/writing.md` asks.
- Link syntax inside a raw HTML block, a block quote, or an HTML comment that spans blank lines is
  read as a link.
- A link reference definition whose destination is on the next line fails, because `links` reads
  one line at a time.
- Only ATX headings (`## Title`) get anchors. Setext headings (a line underlined with `=` or `-`)
  don't, so a link to one fails; neither this repository nor Doctrina uses them.
- Custom anchors, made with an HTML tag such as `<a name="intro">`, aren't read, so a link to one
  fails; neither repository uses them.
- Entity references, such as `&amp;`, aren't decoded, in a destination or in a heading.

On 2026-12-04, the anchors it made for the 210 Markdown files with headings in this repository and
in Doctrina matched the 2,626 anchors that GitHub rendered for them, file by file.

## `coverage`

Built in M1.10 as described here, in `xtask/src/coverage/`
([ADR-0017](../adr/0017-coverage-on-a-pinned-nightly.md), coverage is measured on a pinned
nightly toolchain). It measures how much of the workspace the tests run, and fails when a total
is below its floor. It exits with code 0 when every total meets its floor, with code 1 when one
doesn't or the measuring fails, and with code 2 when the command line has anything after
`coverage`.

Branch coverage needs `-Z coverage-options=branch`, which only a nightly compiler accepts
(LLVM-COV in `docs/specs.md`). So `coverage` runs everything through `rustup run <TOOLCHAIN>`,
where `TOOLCHAIN` in `xtask/src/coverage/mod.rs` names one dated nightly, `nightly-2026-12-04`.
The pinned stable toolchain still builds and tests everything else. The nightly must be installed
with its `llvm-tools` component; when it isn't, `coverage` fails with the `rustup` command that
installs it.

1. Reads the host's target from `rustc -vV` and the sysroot from `rustc --print sysroot`, and
   finds `llvm-profdata` and `llvm-cov` in `<sysroot>/lib/rustlib/<host>/bin/`.
2. Removes the profiles, doctest programs, and HTML report of the last run, under
   `target/coverage/`, so stale files can't change the counts. It keeps the build in
   `target/coverage/build/`, so the next run compiles only what changed.
3. Builds the tests with `cargo test --workspace --locked --no-run`, for the host's target, and
   reads the path of each program from Cargo's JSON messages (CARGO-TEST). Naming the target keeps
   build scripts and procedural macros uninstrumented. `CARGO_ENCODED_RUSTFLAGS` gives the
   compiler `-C instrument-coverage -Z coverage-options=branch`, and `CARGO_ENCODED_RUSTDOCFLAGS`
   gives `rustdoc` the same flags and keeps the doctest programs in `target/coverage/doctests/`.
   The encoded variables win over `RUSTFLAGS` and Cargo's configuration, and `coverage` removes
   `RUSTC` and `RUSTDOC` from the environment, so that the nightly's own programs run.
4. Runs the tests with `--no-fail-fast` and `LLVM_PROFILE_FILE` set to
   `target/coverage/profiles/%m_%p.profraw`, with their output on standard error. A failing test
   fails the command, with no report.
5. Merges the profiles with `llvm-profdata merge --sparse`, then reads the counts with
   `llvm-cov export --format=text --summary-only`, giving it every test program, the
   `agenticforge` binary that `tests/cli.rs` runs, and each doctest program, and limiting it to
   `src/`, `xtask/src/`, `tests/`, and `catalog/`, whose agent and MCP server modules the library
   compiles in ([ADR-0019](../adr/0019-coverage-counts-the-modules.md), coverage counts the
   modules). Test code counts too, and nothing is excluded. `src/modules.rs` includes each module
   by a path through `src/..`, which the compiler records as it is, so `coverage` also passes
   `--path-equivalence=<root>,<root>`, which makes `llvm-cov` match that path to `catalog/`
   (LLVM-COV).
6. Writes a line-by-line HTML report with `llvm-cov show --format=html`, in
   `target/coverage/html/`, which marks each line and branch that no test ran.
7. Prints a table on standard output, with a row for each file, named from the root with each
   `folder/..` removed, and one for the totals. For each measure, it gives the count covered, the
   count, and the percent, rounded down to hundredths so that 99.996% never shows as 100.00%. Then it compares each total with its floor: lines 98%, branches
   85%, regions 97%, and functions 98%, the totals after M1.10 rounded down, the maintainer's
   choice on 2026-12-05 and, for branches, 2026-12-06. Each total below its floor is named on
   standard error.

`measure` takes the programs it runs as `dyn Programs`, so the tests can stand in for `rustup`,
Cargo, and the LLVM tools. That keeps one copy of its code: `llvm-cov` counts each instantiation
of a generic function on its own, so a copy that only the real run uses would show as unrun.

## `sync-doctrina`

Built in M2.1, in `xtask/src/sync_doctrina/`, as "The Doctrina copy" in
[`catalog.md`](catalog.md) describes. `cargo xtask sync-doctrina --from <checkout>` replaces
`catalog/doctrina/` with the commit at the checkout's `HEAD`, and `--check` compares the copy
with that commit and writes nothing. It reads the checkout only through Git (`checkout.rs`),
finds the README's links with the Markdown reader that `links` uses (`readme.rs`), reads front
matter with `xtask/src/front_matter.rs` ([`formats.md`](formats.md), "YAML front matter"), and
compares the copies in `compare.rs`. When it writes a new copy, it also rewrites the generated
index for that copy through `catalog`'s `refreshed_index`, so the library still compiles (task
M2.2). It exits with code 0 when the copy was written or matches, 1 when the copy differs or the
run failed, and 2 for a command line it can't use, such as a missing `--from`.

## `catalog`

Built in M2.2, in `xtask/src/catalog/`, as "Entries and numbers", "Summaries", and "The generated
index" in [`catalog.md`](catalog.md) describe. `cargo xtask catalog` reads the Doctrina copy and
`catalog/numbers.txt`, numbers each new entry, retires each one that left, and writes the
register and `src/catalog/index.rs`, each only when it differs. The index also carries each
rule's `paths` front matter (task M2.6) and each agent's `description` (task M4.7). From M4.3, it
also reads the agent and MCP server modules, numbers them after the skills, and writes
`src/modules.rs`. `--rename <old> <new>`
keeps the number of a renamed entry. `--check` writes nothing; it fails when one of the three
files differs from what the command would write, when a number in the register on `origin/main`,
which it reads with `git show`, is gone or belongs to another entry, or when a module changed
since `origin/main` without a higher version, which it finds with `git diff`, `git ls-files`, and
`git show` ("Versions" in [`modules.md`](modules.md)). The register's format and the numbering
are in `register.rs`, the summaries in `summary.rs`, the index's text, in rustfmt's layout, in
`index.rs`, and the reading of the modules, the text of `src/modules.rs`, and the version check
in `module.rs`. It exits with code 0 when the files were written or match, 1 when they differ or
the run failed, and 2 for a command line it can't use, such as `--rename` with `--check`.

## `new`

Built in M4.3, in `xtask/src/new.rs`, as "Scaffolding" in [`modules.md`](modules.md) describes.
`cargo xtask new agent <name>` and `cargo xtask new mcp-server <name>` write a module folder from
the templates in `xtask/templates/`, with `{{name}}` replaced by the name, then run
`cargo xtask catalog`, which numbers the module and writes the index and `src/modules.rs`. The
templates are compiled into `xtask` with `include_str!`, so a missing one fails the build.

- It refuses a name that isn't a module name, a name that an agent or an MCP server already has,
  and a `catalog/`, `catalog/agents/`, or `catalog/mcp-servers/` that is a symbolic link or a
  file, before it writes anything.
- When the catalog run fails, the module stays written, and `new` says to fix the problem the
  catalog named and run `cargo xtask catalog`.
- It ends by saying what to write next: the summary in `mod.rs`, the `README.md`, and an agent's
  `agent.md`.

It exits with code 0 when the module is written and numbered, 1 when it couldn't write the
module or the catalog run failed, and 2 for a command line it can't use: no kind, no name, an
unknown kind, a name that isn't a module name, or another argument.

## `bench`

Built in M2.8 as described here, in `xtask/src/bench.rs`. It checks the one performance budget in
[`00-overview.md`](../00-overview.md#budgets): `agenticforge list` takes 20 ms or less, from the
start of the process to its exit, on an Intel Core i7-11800H under Linux, the maintainer's
machine.

1. Builds the release binary with
   `cargo build --release --locked --package agenticforge --bin agenticforge`, and reads its path
   from Cargo's JSON messages: the `executable` of the `compiler-artifact` message that has one.
   Cargo is the one in `CARGO`, which Cargo sets for the programs it runs.
2. Runs `agenticforge list` 50 times, one after another, and times each run from just before the
   process starts to its exit. Standard output goes to the null device, so the time is the
   program's own and not a terminal's; standard error is kept, to report a run that fails. The
   first run that fails ends the command.
3. Prints the median, the fastest, and the slowest time, in milliseconds to the microsecond, and
   the limit with the hardware it was set for. With 50 runs, the median is the mean of the 25th
   and 26th fastest. The median isn't moved by the few runs that something else on the machine
   slows down, such as a first run that reads the binary from disk.
4. Passes when the median is 20 ms or less. The slowest run doesn't count.

It exits with code 0 when the median is within the limit, 1 when it is over or the build or a run
failed, and 2 when the command line has anything after `bench`. CI doesn't run it, because the
limit holds only on the hardware it was set for; the maintainer runs it before each release
(`docs/05-release.md`, "Release checklist"). `measure` takes the programs it runs as
`dyn Programs`, as `coverage` does, so the tests can stand in for Cargo, the binary, and the
clock.

## `release plan`

Built in M5.1, in `xtask/src/release_plan.rs`, as "Plan" in [`release.md`](release.md#plan)
describes. It reads the root `Cargo.toml` and, for a tag, `CHANGELOG.md`, and compares the
catalog's generated files with the catalog through `catalog::stale`, which shares the code of
`cargo xtask catalog` but reads no Git history. It writes no file: the plan goes to standard
output, for the workflow to append to `$GITHUB_OUTPUT`. `main.rs` sends `release plan` to it, and
rejects any `release` command it doesn't know, such as the planned `release verify`, as unknown,
with exit code 2. It exits with code 0 when the run has a plan, 1 when the run is refused or a
file can't be read, and 2 for a command line it can't use.

Each `release` command has a module of its own at the top of `xtask/src/`, named for the whole
command, such as `release_plan.rs` or `release_build/`, so that `cargo test -p xtask release_plan`,
the filter in the roadmap's `Verify` line, matches its tests: a filter matches the test's whole
path, such as `release_plan::tests::plans_a_dry_run_for_a_push_to_main`.

## `release build`

Built in M5.2, in `xtask/src/release_build/`, as "Build" in [`release.md`](release.md#build)
describes. `mod.rs` holds the command: its arguments, the build, the staging, the archive, and
the report. Three modules hold the parts that have rules of their own: `notice.rs` finds the
packages the binary compiles in and writes the `NOTICE` text, `smoke.rs` holds the smoke test,
and `zip.rs` writes a stored ZIP, with the CRC-32 it needs. The tests of `mod.rs` are in
`tests.rs` beside it, as `src/clients/` keeps its own, so that `mod.rs` holds only the command.

Cargo is the one in `CARGO`, which Cargo sets for the programs it runs, as for `bench`. The
command takes the programs it runs, Cargo, `tar`, and the built binary, as `dyn Programs`, so the
tests can stand in for them. Only the MCP server in the smoke test gets anything on its standard
input. The command writes its archive in the `--out` folder, and everything else in
`target/release-build/`: the staged archive folder and the smoke test's empty folder, both
emptied at the start of each run. It exits with code 0 when the archive is written, 1 when any
step fails, and 2 for a command line it can't use.

## `release prepare`

Built in M5.6, in `xtask/src/release_prepare/`, as "Prepare" in
[`release.md`](release.md#prepare) describes. `mod.rs` holds the command: its arguments, the
tags and commits it reads from Git, the version, the section, and the writing. `commit.rs` reads
one commit message as a Conventional Commit and sorts it into its section, or leaves it out. The
tests of `mod.rs` are in `tests.rs` beside it, as `release build` keeps its own; they run real
`git` in temporary repositories, with each commit's date fixed so the order of `git log` never
depends on the clock.

It reads the version with the `formats` module's TOML reader, whose spans give the version
string's place in the text, so it replaces those bytes alone and leaves the rest of `Cargo.toml`
as written. It reads the changelog's headings with `check_section` from `release_plan.rs`, so the
two commands always agree on whether a version has a section. Cargo is the one in `CARGO`, as for
`bench`. It exits with code 0 when it chose a version, 1 when it is refused or fails, and 2 for a
command line it can't use.

## `release notes`

Built in M5.4, in `xtask/src/release_notes.rs`, for step 1 of "Publish" in
[`release.md`](release.md#publish). It reads the version from the root `Cargo.toml` with
`read_version`, and `CHANGELOG.md` with `read_text`, both from `release_plan.rs`, so it refuses
what `release plan` refuses, a symbolic link included. It finds the section with `section`, also
from `release_plan.rs`, the reading that `check_section` gives `release plan` and
`release prepare`. So the notes are the section that the plan accepted. It writes no file: the
notes go to standard output, without the section's heading and without the blank lines that open
and close it, with each line ended by a newline, whatever line endings the changelog uses. It
exits with code 0 when it printed the notes; 1 when `Cargo.toml` or `CHANGELOG.md` can't be read,
`CHANGELOG.md` doesn't exist, or the version's section is missing, empty, or repeated; and 2 for
any argument.

## Invariants

1. A third-party package, action, or base image fails `deps`.
2. A broken relative link or anchor fails `links`.
3. No `xtask` command changes a file outside `target/` unless its job is to write one, and every
   such command has a `--check` mode that writes nothing. `new` is one exception: it only adds a
   folder that didn't exist, which `catalog --check` then checks with the rest of the catalog.
   `release build` is another: its job is to build, and it writes only its archive in the
   `--out` folder, and its working files in `target/release-build/`. `release prepare` is the
   last: its job is to change the release's files, and it writes only `Cargo.toml`, `Cargo.lock`,
   and `CHANGELOG.md`, while its `--dry-run` writes nothing.
4. `coverage` fails when any total is below its floor, or when a test fails.
5. `bench` fails when the median time of `agenticforge list` is over the limit, or when the build
   or a run fails, and passes at the limit.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | unit tests beside the code in `xtask/src/deps/`, on fixture `cargo metadata` output, workflows, Dockerfiles, and folders with each kind of violation (M1.5); the JSON reader's tests are in `src/formats/json.rs` (M4.1) |
| 2 | unit tests beside the code in `xtask/src/links/`, on fixture Markdown with each kind of link, broken links and anchors, and relative links in the root README, and the test `every_link_in_this_repository_resolves`, which runs the check on the repository itself, so `cargo test` fails on a broken link too (M1.6) |
| 3 | each command's tests run its `--check` mode on a clean and a changed fixture: for `sync-doctrina`, `checks_a_copy_that_matches_and_syncs_it_without_writing` and `check_reports_each_difference_and_writes_nothing` (M2.1), and for `catalog`, `check_passes_when_everything_matches_and_writes_nothing` and `check_reports_each_stale_file_and_writes_nothing` (M2.2); `new`, which has no `--check`, writes only the module folder and the files `catalog` writes, as its tests in `xtask/src/new.rs` check (M4.3); `coverage`'s tests check that every command it runs writes under `target/coverage/` (M1.10); `release build`'s test `writes_only_the_archive_and_its_folders_under_target` lists every file before and after a build (M5.2); and `release prepare`'s tests compare `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` with their expected text after a run, and the dry run's tests check that all three are unchanged (M5.6) |
| 4 | unit tests beside the code in `xtask/src/coverage/`, with a fake for `rustup`, Cargo, and the LLVM tools: the exact command lines, every error, the totals at, above, and below each floor, and the report's text; the parsers' tests run on Cargo's messages and `llvm-cov`'s JSON, valid and malformed (M1.10) |
| 5 | unit tests beside the code in `xtask/src/bench.rs`, with a fake for Cargo, the binary, and the clock: the exact command lines, a median at, below, and one microsecond past the limit, a build or a run that fails, Cargo's messages valid and malformed, and the median of an odd, an even, and an empty count (M2.8) |
