# Roadmap

**Status:** milestones M1, M2, M3, M4, and M5 under way, with every task of M1, M2, and M4 ticked
and their exit criteria for the maintainer to check. M1.1 to M1.10, M2.1 to M2.8, M3.1 to M3.3,
M4.1 to M4.9, M5.1 to M5.3, and M5.6 are ticked:
Grimoire's code and files are gone, the rules and skills this repository follows match Doctrina,
the `agenticforge` package and `xtask` build and pass the format, lint, test, and API docs checks,
both are licensed under the Apache License 2.0 only, `cargo xtask deps` checks the packages, the
workflows' actions, and the base images against the dependency policy, `cargo xtask links`
checks the links and anchors in the Markdown files, the branch ruleset requires these checks to
pass in CI on Linux, macOS, and Windows, the community files, issue forms, pull request template,
and code owners describe Agenticforge, the maintainer's `cargobay-codec` crate is chosen to read
and write JSON and TOML, `agenticforge` parses its command line, prints `--help` and
`--version`, and exits with the codes `docs/cli.md` lists, the library writes files only inside a
project's root and refuses any symbolic link on the way, with its tests passing on Linux, macOS,
and Windows, the library reads and writes JSON and edits a TOML file's tables through that crate,
within its own limits, `agenticforge mcp <name>` runs the MCP runtime for MCP 2025-11-25 and
2026-07-28, `cargo xtask coverage` measures line, branch, region,
and function coverage on a pinned nightly toolchain and fails below its floors, and
`cargo xtask sync-doctrina` has copied Doctrina's 25 rules and 13 skills at commit `1f21b08` into
`catalog/doctrina/`, which a CI job checks against that commit, and `cargo xtask catalog` has
numbered them 1 to 38 in `catalog/numbers.txt` and generated the index that compiles them into
the library, which a CI job checks against the register on `main`, and `agenticforge list` prints
every rule and skill with its number, `agenticforge show <number>` prints one, and `--version`
names the Doctrina commit, and the library finds the clients a project uses by their marker
files, plans where each one reads rules and skills, and edits the block in `AGENTS.md` without
changing the text around it, `agenticforge add` and the number prompt install rules and skills
in a project and record them in `.agenticforge/installed`, with the end-to-end tests passing on
Linux, macOS, and Windows, `cargo xtask bench` times `agenticforge list`, whose median over 50
runs was 0.908 to 1.476 ms on the maintainer's machine, against a budget of 20 ms, and the library
merges a rule's new text with the **Project details** values a project filled in, keeping each
value whose name the new rule still has and listing the others, and `agenticforge update` brings
the installed rules and skills to the binary's Doctrina commit with those values kept, asking
before it replaces a file the user changed, and `agenticforge remove` deletes the files the
record lists for the entries named and updates the record and the block, asking before it removes
a file the user changed, and agents and MCP servers have a module format, which
`cargo xtask catalog` reads, numbers after the skills, compiles in through `src/modules.rs`, and,
with `--check`, holds to a new version for each change, and `cargo xtask new` writes a module from
its template, and the first module, the MCP server `doctrina`, number 39, lists, reads, and
searches Doctrina's rules and skills for an agent through `agenticforge mcp doctrina`, and the
second, the MCP server `roadmap`, number 40, reads a project's roadmap tasks and decision records
for an agent through `agenticforge mcp roadmap`, with `--root <dir>` naming the project, and
`agenticforge add` registers both servers in the configuration file of each client a project
uses, keeping the servers and settings already there, and Claude Code, Codex, and Antigravity CLI
start them from those entries, and `agenticforge add` can install an agent as a file for each
client that its module lists, with that client's tool limits, and the catalog has its first agent,
`security-reviewer`, number 41, whose `secret-scan` tool finds credentials in a project's files, and
`cargo xtask release plan` decides whether a run of the release workflow is a dry run or a
release, and refuses a tag that doesn't match the version in `Cargo.toml`, a version with no
section in `CHANGELOG.md`, and a catalog whose generated files are stale, and
`cargo xtask release build` builds the binary for one release target with the `dist` profile,
smoke-tests it, and writes its archive, with a `NOTICE` that names each package the binary
compiles in, and the release workflow's dry run builds, smoke-tests, and archives all six targets
on GitHub for every pull request and push to `main`, and lists each binary's size in the run's
summary, and `cargo xtask release prepare` chooses the next version from the Conventional
Commits since the last release and writes it with its section of `CHANGELOG.md`. (2026-12-27)

Agenticforge will list Doctrina's rules and skills under fixed numbers, copy the ones a user types
into a project, and install agents and Model Context Protocol (MCP) servers, programs that give AI
coding agents tools to call.

Agenticforge replaces Grimoire in this repository (architecture decision record
[ADR-0001](adr/0001-agenticforge-replaces-grimoire.md)). Task M1.1 removed Grimoire's code and
files, which remain readable in Git history; no task records any of that code as built.

## How to use this file

- Work from the top down. A task is unblocked when every task in its `Depends` line is ticked.
- Tick a task only after its `Accept` results hold and its `Verify` commands ran and passed, as the
  **Definition of done** in `.claude/rules/roadmap-and-docs.md` says.
- A human checks each milestone's exit criteria.
- Within each milestone, work moves through the environments in order: Linux first, then macOS
  and Windows in continuous integration (CI), then GitHub itself. A line starting with ⏳ names a
  check that needs an environment the work so far didn't have.
- Task IDs never change and are never reused. A new task takes the next free number in its
  milestone. Never rewrite a finished task; add a dated `Note:` instead.
- `/next-task` picks the next unblocked task and works through it.

## M1 — A clean workspace with no third-party code

**Goal:** the repository holds only Agenticforge: one Apache-2.0 package that builds, tests, and
checks itself on Linux, macOS, and Windows, with no third-party package, action, or tool, and with
the checks that keep it that way.

- [x] **M1.1 — repo: remove Grimoire's code and files**
  - Note: on 2026-12-03 the `Verify` commands ran against the working tree's changes staged in a
    temporary Git index, because the deletions weren't staged yet; both printed nothing.
  - Note: `codeql.yml` analyzes only the `actions` language, and `.github/dependabot.yml` covers
    only the `github-actions` ecosystem, because no other code remains (see the note on M1.7).
  - Depends: none
  - Do:
    - Delete `crates/`, `catalog/`, `xtask/`, `plugins/`, `.claude-plugin/`, `schemas/`,
      `packaging/`, `.github/scripts/`, `.github/requirements/`, `Dockerfile`, `.grype.yaml`, `deny.toml`,
      `release-plz.toml`, `Cargo.toml`, and `Cargo.lock`
      ([ADR-0001](adr/0001-agenticforge-replaces-grimoire.md)). Keep `rust-toolchain.toml`,
      `clippy.toml`, and `.cargo/config.toml` for M1.3.
    - Delete every workflow except `codeql.yml`, and `actions.lock`; trim `codeql.yml` and
      `.github/dependabot.yml` to the GitHub Actions ecosystem and the `actions` and `github`
      organizations ([ADR-0002](adr/0002-no-third-party-code.md)). M1.7 writes the new CI.
    - Remove the `.gitignore` lines for insta and the `image/` folder, and the comment that
      names Grimoire.
    - Update the **Project details** in `.claude/rules/` that mention Grimoire's files.
  - Accept:
    - None of the deleted paths is tracked, and no workflow uses an action outside the `actions`
      and `github` organizations.
    - `docs/`, `.claude/`, `.agents/`, and the community files remain.
  - Verify: `git ls-files crates catalog xtask plugins .claude-plugin schemas packaging .github/scripts .github/requirements Dockerfile .grype.yaml deny.toml release-plz.toml Cargo.toml Cargo.lock`
    (expect no output); `grep -rhoE 'uses: [^ ]+' .github/workflows | grep -vE 'uses: (actions|github)/'`
    (expect no output)

- [x] **M1.2 — claude: bring the adopted rules and skills in line with Doctrina**
  - Note: on 2026-12-03, compared with Doctrina's `main` (`d115223`), the general text of
    `rust.md` and `commits.md` differed; the skills `build-language-packs`, `security-sweep`,
    `set-up-github`, `simplify-code`, and `sweep-code` differed in both `.claude/skills/` and
    `.agents/skills/`, and `build-roadmap-and-docs` in `.agents/skills/`; and
    `apply-apache-license` wasn't adopted.
  - Note: on 2026-12-03 the maintainer chose to adopt `pair-programming.md`, answering the
    `Decide first` question, with the rule's default **Review points** ("after a plan that
    includes a decision that is the user's, and at the end of the task") and **Explanations**
    ("only what isn't obvious"), and "none" for **Decisions to ask about**.
  - Note: on 2026-12-03 both `Verify` commands printed "matches" for all seven rules and all 24
    skill folders, against Doctrina's `main` at `d115223`. **Done checks** in `commits.md` now
    names `pair-programming.md` too. Its "Before finishing" steps (run the other rules' checks,
    review the whole diff, and report honestly) apply to every change, while `rust.md` applies
    only to Rust files.
  - Note: on 2026-12-06 the copies were brought up to Doctrina's `main` at `1f21b08`, the commit
    that `catalog/doctrina/` holds (M2.1). The rules hadn't changed. Doctrina had added
    `license: MIT` and a `metadata` map to every skill, changed a step of
    `build-roadmap-and-docs`, and added a 13th skill, `add-roadmap-tasks`. The new skill is
    adopted in `.claude/skills/` and `.agents/skills/`, like the other 12, and needs only rules
    and skills already adopted. Each skill was copied from the commit itself, after a check that
    every copy here was still Doctrina's `d115223` text. Both `Verify` commands then printed
    "matches" for all seven rules and all 26 skill folders.
  - Depends: none
  - Decide first: whether to adopt `pair-programming.md`, which now holds the guidance on
    working as a pair that Doctrina moved out of `rust.md`. Without it, the sync drops that
    guidance.
  - Do:
    - Copy the general text of each adopted rule from Doctrina's `rules/`, keeping this
      repository's **Project details**, and copy each adopted skill from `skills/` into both
      `.claude/skills/` and `.agents/skills/`, as "Keep each copy in sync with its source" in
      Doctrina's `AGENTS.md` describes.
    - Adopt `apply-apache-license` in `.claude/skills/` and `.agents/skills/`, for M1.4.
    - Update "Rules and skills adopted from Doctrina" in `AGENTS.md`.
  - Accept: every rule in `.claude/rules/` matches its Doctrina source outside **Project
    details**, and every skill in `.claude/skills/` and `.agents/skills/` matches its source
    exactly.
  - Verify: from the repository root, with Doctrina checked out at `../Doctrina`:
    `for f in .claude/rules/*.md; do strip() { awk '/^## Project details/{s=1; next} s && /^## /{s=0} !s' "$1"; }; diff <(strip "../Doctrina/rules/$(basename "$f")") <(strip "$f") && echo "$f matches"; done`
    and `for d in .claude/skills/*/ .agents/skills/*/; do diff -r "../Doctrina/skills/$(basename "$d")" "$d" && echo "$d matches"; done`
    (expect "matches" for every file and folder)

- [x] **M1.3 — repo: the `agenticforge` package skeleton**
  - Note (from M1.1): `.gitattributes` still marks Grimoire's packed catalog (`*.pack`, from its
    `cargo xtask pack-catalog`) as binary, and its first comment names Grimoire's generated
    schemas and snapshots. M1.1's `Do` lines didn't cover the file, so it was left unchanged.
  - Note: on 2026-12-03 the maintainer chose 1.100 as the MSRV, the workspace `rust-version`,
    the same version as the pinned toolchain. Rust 1.96.0 and 1.99.1 also built the skeleton, but
    their Cargo warned that it ignores the `[workspace.lints.cargo]` table, and M1.9's candidates
    `lunaferra-json` and `lunaferra-toml` need 1.100.
  - Note: on 2026-12-03 the maintainer chose to fix `.gitattributes` in this task, as the note
    from M1.1 suggests: the two `*.pack` lines are gone, and the first comment names the files
    Agenticforge will compare byte for byte.
  - Note: on 2026-12-03 the four check commands in `Verify` exited 0 with Rust 1.100.0 on Linux,
    and the tree listed only `agenticforge v0.1.0` and `xtask v0.0.0`. `cargo package --list`
    listed `Cargo.toml`, `Cargo.lock`, `README.md`, `src/lib.rs`, and `src/main.rs`, besides
    Cargo's own `.cargo_vcs_info.json` and `Cargo.toml.orig`.
  - Note: the package version is 0.1.0. `src/main.rs` has an empty `main` until M2.3. `xtask` has
    no commands: every invocation writes a usage error to standard error and exits with code 2,
    so `cargo xtask deps` can't appear to pass before M1.5 builds it. Three unit tests check
    this, one with an argument that isn't valid UTF-8; its Windows variant first runs in CI
    (M1.7).
  - Depends: M1.1
  - Do:
    - Write the root `Cargo.toml` as both the workspace and the `agenticforge` package, with an
      `include` list, and the `xtask` member
      ([ADR-0009](adr/0009-one-published-package.md); `docs/01-architecture.md`, "Source
      layout").
    - Carry over the `[workspace.lints]` tables from Grimoire's root `Cargo.toml` as it stands
      at commit `700d685`, including `unsafe_code = "forbid"`
      ([ADR-0013](adr/0013-no-unsafe-code.md)), and set `rust-version`.
    - Write `src/main.rs`, and `src/lib.rs` with crate docs that say what the package is, where
      each planned module fits, and that the library API serves only the binary and `xtask`.
  - Accept: the four check commands pass, and the tree lists only the two workspace packages.
  - Verify: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`;
    `cargo test --workspace --locked --no-fail-fast`;
    `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` (expect each to exit 0);
    `cargo tree --workspace --edges normal,build,dev --target all --prefix none` (expect only
    `agenticforge` and `xtask` lines)

- [x] **M1.4 — repo: license under the Apache License 2.0 only**
  - Note (from M1.3): neither manifest has a `license` field yet, and the root `Cargo.toml`'s
    `include` list names only `/src/**` and `/README.md`. Add `/LICENSE` to it, or the published
    crate carries no license file. A field in `[workspace.package]` must be inherited by at least
    one member, because the denied `unused_workspace_package_fields` lint fails otherwise.
  - Note: on 2026-12-03 the maintainer answered the skill's questions. The copyright holder is
    "Joseph Anthony Abbott III", and every holder of Agenticforge's code agrees to Apache-2.0
    only. Each header is the appendix's full notice with an `SPDX-License-Identifier` line, dated
    2026. Headers go in code, build, and CI files: the 3 Rust files, the 5 TOML files,
    `codeql.yml`, and `dependabot.yml`. Markdown, `.gitignore`, `.gitattributes`, `CODEOWNERS`,
    and the issue forms get none. There is no `NOTICE` yet, because there is no third-party code
    (see the note on M2.1), and no REUSE.
  - Note: `LICENSE` is apache.org's `LICENSE-2.0.txt` byte for byte (11,358 bytes, SHA-256
    `cfc7749b…3d30`), with the appendix left as its template; Grimoire's `LICENSE-APACHE` had
    filled it in. `xtask/LICENSE` is a copy, because the skill copies the license into every
    crate. `license = "Apache-2.0"` is in `[workspace.package]`, both packages inherit it, and
    the `include` list names `/LICENSE`. The license section of `CONTRIBUTING.md` now says
    Apache-2.0, because its links pointed to the deleted files; M1.8 rewrites the rest.
  - Note: on 2026-12-03 `ls LICENSE*` printed `LICENSE`, and the `grep` printed
    `license = "Apache-2.0"` and two `license.workspace = true` lines. `/apply-apache-license
    check` ran as the skill's step 9 checks: `LICENSE` matches apache.org's file, `xtask/LICENSE`
    matches `LICENSE`, every file in scope has a header, the headers removed no line, the four
    check commands exit 0, `cargo package --list` lists `LICENSE`, and the changed TOML and YAML
    parse. Nothing was missing. The `NOTICE` and REUSE checks didn't apply.
  - Depends: M1.2, M1.3
  - Do: run `/apply-apache-license`: one `LICENSE` with the license's standard text, no
    `LICENSE-MIT` or `LICENSE-APACHE`, `license = "Apache-2.0"` in the manifests, and the license
    header in each source file ([ADR-0003](adr/0003-apache-2-license.md)).
  - Accept: `LICENSE` is the only license file at the root, and every manifest says `Apache-2.0`.
  - Verify: `ls LICENSE*` (expect `LICENSE`); `grep -n 'license' Cargo.toml xtask/Cargo.toml`
    (expect `Apache-2.0`, or `license.workspace = true`); `/apply-apache-license check` (expect
    nothing missing)

- [x] **M1.5 — xtask: `cargo xtask deps`, the dependency check**
  - Note (from M1.3): `xtask/src/main.rs` rejects every command with exit code 2, and
    `docs/subsystems/xtask.md` says an unknown command keeps doing so. `deps` brings the first
    real command and the argument handling.
  - Note: on 2026-12-04 the maintainer chose to record the action pins in the `uses:` lines
    themselves, a commit hash and a `# <version>` comment that Dependabot updates, over GitHub's
    workflow lockfile, `.github/workflows/actions.lock`. The lockfile needs the `gh actions-lock`
    extension, which isn't on the Platform list, and GitHub doesn't document Dependabot support
    for it. "Where the action pins are recorded" in `docs/subsystems/xtask.md` has the reasons,
    and the backlog has the trigger for adopting it. `commits.md` no longer lists a separate pin
    record among the changes that travel together.
  - Note: `cargo metadata` prints JSON, and no JSON crate can join the first-party list before
    M1.9, which itself needs `deps`. So `xtask/src/json.rs` reads RFC 8259 JSON, with a depth
    limit of 128. The spec has the crates.io `source` match, the `uses:` forms `deps` reads, and
    what it can't tell.
    CARGO-METADATA, JSON, and GHA-SEC in `docs/specs.md` are verified; GHA-USES and DOCKERFILE
    are new and partial.
  - Note: on 2026-12-04 with Rust 1.100.0 on Linux, `cargo xtask deps` printed "passed; checked
    packages: 2, actions: 3, base images: 0" and exited 0, and `cargo test -p xtask --locked deps`
    passed 38 tests. With a temporary `Dockerfile`, workflow, and `.gitmodules` in the working
    tree, it named all four problems and exited 1; in a scratch copy with `adler2` as a dev
    dependency, from the local Cargo cache, it named the crate and exited 1. Of 16 hand-made
    mutations of the checks, 15 failed a test; the other changed a redundant length check, which
    was then removed.
  - Depends: M1.3
  - Do: build `deps` as `docs/subsystems/xtask.md`, "`deps`", describes, after checking
    CARGO-METADATA and GHA-SEC in `docs/specs.md`. Decide where action pins are recorded and
    checked, and record it in that spec.
  - Accept: `deps` passes on the repository, and fails, naming the problem, on fixtures with a
    crate not on the first-party list, a third-party action, an action pinned to a tag, a `FROM`
    line other than `scratch`, and a `.gitmodules` file.
  - Verify: `cargo xtask deps` (expect exit 0); `cargo test -p xtask --locked deps` (expect pass)

- [x] **M1.6 — xtask: `cargo xtask links`, the offline link check**
  - Note: on 2026-12-04 the maintainer made two choices that let `links` pass on the repository.
    The 25 links in `CONTRIBUTING.md` to Grimoire's deleted files became plain text or code, and
    M1.8 still rewrites the file. A link whose whole destination is `…`, such as the example in
    `.claude/rules/writing.md`, is a placeholder that `links` skips.
  - Note: GitHub's documentation gives only basic rules for heading anchors, so on 2026-12-04 the
    anchors `links` made were compared with the ones GitHub rendered for the 210 Markdown files
    with headings in this repository and Doctrina: all 2,626 matched. In `docs/specs.md`, GFM is
    verified and GH-ANCHORS is partial; `docs/subsystems/xtask.md` lists where the Markdown reader
    approximates GFM, each time toward reading more links.
  - Note: `xtask/src/repo.rs` now holds what `deps` and `links` share: the repository root, the
    file list from `git ls-files`, running a command, and where a problem is. `deps` moved to it
    with its behavior and messages unchanged, and its two tests of running a command moved with
    the code.
  - Note: on 2026-12-04 with Rust 1.100.0 on Linux, `cargo xtask links` printed "passed; checked
    Markdown files: 70, links within the repository: 206" and exited 0, and
    `cargo test -p xtask --locked links` passed 53 tests (116 in `xtask`). In a scratch copy of
    the working tree with a relative link in the root `README.md`, a link to a missing file, and a
    link to a missing anchor, it named all three and exited 1. The test
    `every_link_in_this_repository_resolves` runs the same check, so `cargo test` fails on a
    broken link too.
  - Depends: M1.3
  - Do: build `links` as `docs/subsystems/xtask.md`, "`links`", describes, and list it under
    **Checked documents** in `.claude/rules/roadmap-and-docs.md`.
  - Accept: `links` passes on the repository, and fails on fixtures with a missing file, a missing
    anchor, and a relative link in the root `README.md`.
  - Verify: `cargo xtask links` (expect exit 0); `cargo test -p xtask --locked links` (expect pass)

- [x] **M1.7 — ci: checks on Linux, macOS, and Windows with platform actions only**
  - Note (from M1.1): add `rust` to the language matrix in `codeql.yml`, and decide whether
    `.github/dependabot.yml` also watches the `cargo` and `rust-toolchain` ecosystems, as
    Grimoire's did.
  - Note (from M1.3): the MSRV is 1.100, the workspace `rust-version` in the root `Cargo.toml`,
    so the MSRV job runs `cargo +1.100 check --workspace --all-targets --locked`.
  - Note (from M1.5): `cargo xtask deps` lists files with `git ls-files`, so its job needs a Git
    checkout, which `actions/checkout` gives. Write each `uses:` on one line as
    `uses: <owner>/<repo>@<commit hash> # <version>`; `deps` refuses other forms. A reusable
    workflow in this repository is called as `./.github/workflows/<file>`, without `@`.
  - Note: on 2026-12-04 `ci.yml` was written with one job for each check: `rustfmt`, `clippy`,
    `test (<os>)` on each of the three runners, `MSRV`, `API docs`, `deps`, and `links`. Each job
    installs the toolchain that `rust-toolchain.toml` pins with `rustup toolchain install`, and
    the MSRV job reads the version from the workspace `rust-version` with `sed`, then runs
    `cargo +1.100 check --workspace --all-targets --locked`. The only action is
    `actions/checkout` v7.0.1, its latest release, pinned to `3d3c42e5aac5…`, the commit its tag
    points to, as in `codeql.yml`. `GITHUB_TOKEN` gets no permissions at the top level and
    `contents: read` in each job. A new push to a pull request cancels the older run; runs on
    `main` are never canceled.
  - Note: `codeql.yml` now also analyzes `rust`, with `build-mode: none`, the only mode CodeQL
    offers for Rust, after installing the pinned toolchain. On 2026-12-04 the maintainer chose to
    have Dependabot watch the `cargo` and `rust-toolchain` ecosystems too, weekly with a 7-day
    cooldown and `build(deps): …` messages (`.github/dependabot.yml`).
  - Note: RUNNERS (Partial) and GHA-USES (Verified) were read again on 2026-12-04, GHA-SEC still
    holds, and CODEQL, DEPENDABOT, and RUSTUP are new in `docs/specs.md`. The `ubuntu-24.04`,
    `macos-15`, and `windows-2025` images all list rustup 1.29.3. `docs/subsystems/catalog.md`
    said this task adds the CI job for `sync-doctrina --check`; M2.1 adds it with the command,
    as its `Do` line says, and the spec now agrees.
  - Note: on 2026-12-04 with Rust 1.100.0 on Linux, every command the jobs run passed locally:
    `cargo fmt --all --check`, clippy, `cargo test --workspace --locked --no-fail-fast` (116
    tests), the API docs, `cargo xtask deps` ("checked packages: 2, actions: 10, base images:
    0"), and `cargo xtask links`. The MSRV job's script ran with `+1.100.1`, the release that the
    `1.100` channel gives on the runners, because the `1.100` toolchain isn't installed here.
    clippy also passed for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`; the tests haven't
    run on macOS or Windows yet.
  - Note: the first CI run on a pull request passed on 2026-12-04. On Dependabot's pull request
    #9, at `c1072f8`, every job of `ci.yml` passed (run 47444612074), and so did
    `Analyze (actions)` and `Analyze (rust)` in `codeql.yml` (run 47444612034). On 2026-12-05
    the push to `main` at `a9591de` passed every job of both workflows too (runs 47562819270 and
    47562819222), with 412 tests on Linux, 411 on macOS, and 400 on Windows, all passing; the
    others are compiled only for Unix or only for Linux. On 2026-12-05 the branch ruleset,
    `BestBranch`, required no status checks.
  - Note: later on 2026-12-05 the maintainer added a rule to `BestBranch` that requires all 11
    checks to pass: the nine jobs of `ci.yml`, and `Analyze (actions)` and `Analyze (rust)` from
    `codeql.yml`. Each must come from GitHub Actions (app ID 15368), and a branch needn't be up to
    date with `main` before it merges. `gh api repos/jabbott-iii/Agenticforge/rules/branches/main`
    lists that rule. The ruleset covers every branch, but both workflows run only for `main`.
  - Depends: M1.5, M1.6
  - Do:
    - Check RUNNERS and GHA-SEC in `docs/specs.md`, then write `.github/workflows/ci.yml`:
      rustfmt, clippy, the tests on `ubuntu-24.04`, `macos-15`, and `windows-2025`, the check
      of the minimum supported Rust version (MSRV), `cargo xtask deps`, `cargo xtask links`, and
      the API docs, on every pull request and every push to `main` (`docs/04-quality.md`).
    - Pin every action to a full commit hash, and give `GITHUB_TOKEN` read-only permissions.
  - Accept: CI passes on a pull request on all three operating systems.
  - Verify: `cargo xtask deps` (expect exit 0); on GitHub, the pull request's CI run passes in
    every job (read the run's summary in the **Actions** tab)

- [x] **M1.8 — docs: community files for Agenticforge**
  - Note (from M1.6): `CONTRIBUTING.md`'s links to Grimoire's deleted files are now plain text or
    code, so `cargo xtask links` passes, but the text still describes Grimoire.
  - Note: on 2026-12-05 `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, the pull request
    template, the five issue forms and their `config.yml`, and `CODEOWNERS` were rewritten for
    Agenticforge, following the `set-up-github` skill. They keep the maintainer's earlier choices:
    private vulnerability reporting, which is on; acknowledgment within 7 days, with no fixed
    deadline for a fix; the maintainer as the code owner of every path; the Apache-2.0 license
    alone, with no contributor license agreement or sign-off; and the Contributor Covenant 3.0,
    with no address for conduct reports yet (see the note on M6.6).
  - Note: the "Asset request" form became "Module request", for agents and MCP servers, in
    `2-module-request.yml`, and `config.yml` sends requests for rules and skills to Doctrina.
    `CODEOWNERS` lists only security-sensitive paths that exist; M2.1, M2.6, and M6.1 add theirs.
    The ruleset facts in `CONTRIBUTING.md` were read from GitHub on 2026-12-05: one approving
    review, a code owner's approval, merge commits only, and 11 required checks. `docs/specs.md`
    gains GH-COMMUNITY and GH-ADVISORIES, both Partial.
  - Note: on 2026-12-05 with Rust 1.100.0 on Linux, both `Verify` commands passed. `git grep`
    printed nothing, and printed nothing with `--untracked` too, which also searches the renamed
    form until it is committed; `cargo xtask links` passed. `cargo fmt --all --check`, clippy, the
    412 tests, the API docs, `cargo xtask deps`, and the MSRV check with `+1.100.1` passed too.
  - Depends: M1.7
  - Do:
    - Rewrite `CONTRIBUTING.md`, with a "Changing the code" section that joins the **Update map**,
      `SECURITY.md`, and `CODE_OF_CONDUCT.md`, and the pull request template, the issue forms,
      and `CODEOWNERS` in `.github/`.
    - Add `CONTRIBUTING.md` to the **Update map** in `.claude/rules/roadmap-and-docs.md`.
  - Accept: no community file, issue form, pull request template, or `CODEOWNERS` entry
    mentions Grimoire, and the links resolve.
  - Verify: `git grep -il grimoire -- CONTRIBUTING.md SECURITY.md CODE_OF_CONDUCT.md .github/`
    (expect no output); `cargo xtask links` (expect exit 0)

- [x] **M1.9 — deps: evaluate the maintainer's format crates**
  - Note (from M1.5): add each adopted crate's name to `FIRST_PARTY_CRATES` in
    `xtask/src/deps/packages.rs`. A listed name passes only when the package comes from
    crates.io, so a Git or path copy of it still fails.
  - Note: on 2026-12-04 the three crates were checked against crates.io's API, the published
    source on docs.rs, and their repositories. `lunaferra-json` and `lunaferra-toml` 0.1.0 hold
    no code; each version only reserves its name. `cargobay-codec` 0.1.0 is first party: its one
    owner is `jabbott-iii`, it was built from commit `08e0d8f` of `jabbott-iii/Cargobay`, where
    the tag `v0.1.0` points, and it has no dependencies. It is Apache-2.0 with a `NOTICE` file,
    declares no MSRV, and offers JSON, JSONC, TOML 1.1, and QOI, but no DEFLATE or ZIP.
    ADR-0016 (`cargobay-codec` reads and writes JSON and TOML) has the details.
  - Note: on 2026-12-04 the user chose `cargobay-codec` for JSON and for TOML. It is on
    `FIRST_PARTY_CRATES`, and M4.1 adds it to `Cargo.toml` with the code that uses it. The
    archive row of the register falls back to the runners' `tar` and a stored ZIP written here
    (M5.2). `docs/subsystems/formats.md` now describes the wrapper.
  - Note: on 2026-12-04 with Rust 1.100.0 on Linux, `cargo xtask deps` printed "passed; checked
    packages: 2, actions: 10, base images: 0" and exited 0, and the tree command listed only
    `agenticforge` and `xtask`.
  - Depends: M1.5
  - Decide first: for each crate, whether Agenticforge uses it or writes the code here. The user
    decides, from this task's findings.
  - Do: for `lunaferra-json`, `lunaferra-toml`, and `cargobay-codec`, check the owners on
    crates.io (CRATES-OWNERS), the source repository, the package tree, the license against
    Apache-2.0, the MSRV against the workspace's, and the API against `docs/subsystems/formats.md`;
    record each result in the register in `docs/02-dependency-policy.md`, and write a decision
    record for each crate adopted.
  - Accept: the JSON, TOML, and archive rows of the register say "Decided", with the reason, and
    any adopted crate is on `deps`'s first-party list.
  - Verify: `cargo xtask deps` (expect exit 0); `cargo tree --workspace --edges normal,build,dev --target all --prefix none`
    (expect only workspace packages and crates on the first-party list)

- [x] **M1.10 — ci: measure coverage with the toolchain's `llvm-tools`**
  - Note: LLVM-COV and RUSTUP were read on 2026-12-05, and CARGO-TEST, for `cargo test` and
    Cargo's JSON messages, is new in `docs/specs.md`. Branch coverage needs
    `-Z coverage-options=branch`, which the pinned Rust 1.100.0 refuses as a nightly-only option.
  - Note: on 2026-12-05 the maintainer chose to measure on a pinned nightly, `nightly-2026-12-04`
    (rustc 1.102.0-nightly, LLVM 23.1.7), over line and region coverage only on the stable
    toolchain and over `RUSTC_BOOTSTRAP=1`, and chose floors at the totals rounded down
    ([ADR-0017](adr/0017-coverage-on-a-pinned-nightly.md), coverage is measured on a pinned
    nightly). `TOOLCHAIN` in `xtask/src/coverage/mod.rs` names the nightly, and the CI job reads
    it from there; bump it by hand, because Dependabot reads only `rust-toolchain.toml`.
  - Note: the report counts `src/`, `xtask/src/`, and `tests/`, test code included. Before this
    task's code, the totals were lines 98.16%, regions 97.66%, functions 98.04%, and branches
    86.22%. Its new tests added 11 assertion guards, `matches!(…, P if …)` and `let … else`,
    whose failing side never runs, which took branches to 85.87%, so on 2026-12-06 the
    maintainer chose 85% for branches. The floors are lines 98%, branches 85%, regions 97%, and
    functions 98%.
  - Note: on 2026-12-06 on Linux, `cargo xtask coverage` ran 451 tests, the 7 doctests included,
    and passed: lines 8,823 of 8,972 (98.33%), branches 675 of 786 (85.87%), regions 10,336 of
    10,570 (97.78%), and functions 1,082 of 1,103 (98.09%). `run` and the real-program side of
    `coverage` can't run under its own tests, which would start it again, so they stay unrun.
  - Note: the `coverage` job in `ci.yml` hasn't run on GitHub yet. It becomes a required check
    once the maintainer adds it to `BestBranch`.
  - Note (2026-12-10): the report also counts `catalog/`, whose agent and MCP server modules the
    library compiles in, the user's choice on 2026-12-10
    ([ADR-0019](adr/0019-coverage-counts-the-modules.md), coverage counts the modules). `llvm-cov`
    gets `--path-equivalence=<root>,<root>`, because the compiler records each module's path
    through `src/..`. The floors stay.
  - Depends: M1.7
  - Do: check LLVM-COV in `docs/specs.md`, build `cargo xtask coverage` (`docs/04-quality.md`),
    run it in CI, set the **Coverage command** in `.claude/rules/testing.md`, and propose a
    **Coverage floor** to the user.
  - Accept: the command prints line and branch coverage for the workspace.
  - Verify: `rustup component add llvm-tools`; `cargo xtask coverage` (expect a report and exit 0)

**Exit criteria (M1):** a fresh clone passes every check in CI on Linux, macOS, and Windows; the
package tree holds only `agenticforge`, `xtask`, and any crate M1.9 adopted; every action is from
the `actions` or `github` organizations; and the license is Apache-2.0 only.

---

## M2 — Browse Doctrina and copy rules and skills by number

**Goal:** `agenticforge` lists every Doctrina rule and skill under a number that never changes,
and copies the ones a user types into the project in the current folder, where any agent that
reads `AGENTS.md` or Agent Skills can use them.

- [x] **M2.1 — xtask: `cargo xtask sync-doctrina`**
  - Note: done on 2026-12-06. The maintainer chose on 2026-12-06 to copy Doctrina's current
    `main`, to point the README's links that leave the copy at GitHub at the recorded commit, and
    to add no root `NOTICE`, which answers the note from M1.4. When asked, `main` was `3a1670f`;
    two commits that changed only Doctrina's README among the copied files landed before the
    sync, so the first sync copied `1f21b083548f1e26b11ade42908654e72549abd6`, `main` at that
    time. The Accept line's count dates from `d115223`: the copy holds 25 rules and 13 skills, the
    13th being `add-roadmap-tasks`, and 41 files with `SOURCE`, `LICENSE`, and `README.md`.
  - Note: `sync-doctrina` reads the commit through Git's objects, not the working tree, so line
    endings and links in the working tree can't change the copy. Beyond what the spec asked, it
    refuses uncommitted changes in the copied paths, a submodule, more than 256 files, and a
    skill whose `name` isn't its folder or that has no `description` (`docs/subsystems/catalog.md`,
    "The Doctrina copy"). The front matter reader is `xtask/src/front_matter.rs`, because only
    `xtask` reads YAML, and it reads maps of strings one level deep too, because every skill
    now has `metadata`. `xtask/src/links/markdown.rs` is shared with the sync, which finds the
    README's links the way `links` does.
  - Note: the new CI job, `Doctrina copy`, reads the commit from `SOURCE`, checks Doctrina out at
    it with `actions/checkout`, and runs `--check`. It was run here only as its commands, against
    a fresh clone of Doctrina at `1f21b08`; it first runs on GitHub after a push, and is required
    once the maintainer adds it to `BestBranch`. The `include` list in `Cargo.toml` now names
    `/catalog/**`, and `.github/CODEOWNERS` names `/catalog/`, as the notes from M1.3 and M1.8
    asked.
  - Note: on 2026-12-06 with Rust 1.100.0 on Linux, both `Verify` commands passed:
    `cargo xtask sync-doctrina --check --from ../Doctrina`, with `../Doctrina` at `1f21b08`,
    exited 0 and reported 25 rules and 13 skills, and `cargo test -p xtask --locked sync` passed
    49 tests. The workspace's 514 tests and the other checks in "Everyday commands" that exist
    so far passed. Coverage rose from lines 98.33%, branches 85.87%, regions 97.78%, and
    functions 98.09% to 98.64%, 88.05%, 98.03%, and 98.39%.
  - Note: on 2026-12-06, CI's test jobs on macOS and Windows failed in the `sync_doctrina` tests
    `refuses_a_bad_name` and `prints_why_a_run_failed`, which wrote `rules/Rust.md` beside the
    fixture's `rules/rust.md`. Both file systems ignore case by default, so the write replaced
    `rules/rust.md`, and the sync found no bad name. Both tests now write `rules/Go.md`, which
    no fixture file shares; the next push runs them on macOS and Windows.
  - Note (from M1.3): add `/catalog/**` to the `include` list in the root `Cargo.toml`, so the
    published crate carries the Doctrina copy, as M5.5 checks.
  - Note (from M1.4): the root has no `NOTICE`, the maintainer's choice on 2026-12-03, because
    nothing third party was included yet. Once the Doctrina copy lands, ask whether a `NOTICE`
    lists it beside `catalog/doctrina/LICENSE`.
  - Note (from M1.6): `cargo xtask links` checks every Markdown file in `catalog/doctrina/` too.
    At `d115223`, Doctrina's `README.md` links to `site/assets/img/banner.png`, in an `img` tag,
    and to `.github/workflows/website.yml`, which the copy won't hold, so the sync must leave out
    or rewrite those links, or the check fails. The `…` placeholder in `writing.md` already
    passes.
  - Note (from M1.8): add `/catalog/` to the security-sensitive paths in `.github/CODEOWNERS`,
    with a line in its comment, because the catalog holds the instructions that users' agents
    follow. The file lists a path only once it exists.
  - Depends: M1.7
  - Do: check DOCTRINA in `docs/specs.md`, then build `sync-doctrina` and the YAML front matter
    reader as `docs/subsystems/catalog.md`, "The Doctrina copy", and
    `docs/subsystems/formats.md`, "YAML front matter", describe. Run the first sync, and add the CI
    job that checks the copy against a checkout of the recorded commit.
  - Accept: `catalog/doctrina/` holds `SOURCE`, `LICENSE`, `README.md`, and every rule and skill
    of the recorded commit (25 rules and 12 skills at `d115223`); `--check` passes; the command refuses fixture checkouts with a symbolic
    link, an oversized file, text that isn't UTF-8, and a bad name.
  - Verify: `cargo xtask sync-doctrina --check --from ../Doctrina` with `../Doctrina` at the
    recorded commit (expect exit 0); `cargo test -p xtask --locked sync` (expect pass)

- [x] **M2.2 — catalog: the number register and the generated index**
  - Note: the maintainer settled three questions the spec left open on 2026-12-06. A rename keeps
    its old name on its line of the register (`5 rule prose was writing`), so the history check
    can tell it from a number given to another entry. That check runs in
    `cargo xtask catalog --check`, against the register on `origin/main`, and the `catalog` job
    in CI fetches `main` for it, instead of in a unit test that every test job would need `main`
    for. An entry that comes back under the kind and name of a retired one gets its old number
    back.
  - Note: the library embeds each file that the index names, and `xtask` is built on the library,
    so a sync that removed one would leave `xtask` unable to compile and run the `catalog`
    command that fixes the index. The maintainer chose on 2026-12-06 that
    `cargo xtask sync-doctrina` rewrites an existing index for the copy it writes, with the
    register as it is: it numbers nothing, leaves out each entry that the register doesn't number
    yet or whose files are gone, and works the index out before it writes anything.
    `docs/subsystems/catalog.md`, "The generated index", describes it.
  - Note: on 2026-12-06 the first run of `cargo xtask catalog` gave the 25 rules 1 to 25 and the
    13 skills 26 to 38, from `android` to `writing` and from `add-roadmap-tasks` to `sweep-code`,
    with no retired number. Every rule's summary comes from its bullet in the README's "Rules"
    list. The index writes rustfmt's layout itself, because the nightly that
    `cargo xtask coverage` installs has no rustfmt, and the tests compare its text exactly. The
    `catalog` job in `ci.yml` checks out with `fetch-depth: 0`, so `origin/main` exists; it is a
    new job, so the maintainer adds `catalog` to the required checks of the branch ruleset
    (`docs/05-release.md`, "Maintainer steps").
  - Note: on 2026-12-06, `xtask`'s tests didn't compile on Windows, so CI's Windows test job
    failed: `reports_an_index_it_cannot_write` in `xtask/src/catalog/mod.rs` calls
    `std::os::unix::fs::symlink`, and the `#[cfg(unix)]` meant for it sat twice on the test above
    it. The test is now Unix only, so the other `catalog` tests first run on Windows with the next
    push.
  - Note (from M2.1): read a skill's `description` with `front_matter::parse` in
    `xtask/src/front_matter.rs`, which returns each value as `Text`, `List`, or `Map`. The copy's
    README differs from Doctrina's only in the three links that leave the copy, so its "Rules"
    and "Skills" lists are Doctrina's. At `1f21b08` the first numbering gives the 25 rules 1 to
    25 and the 13 skills 26 to 38.
  - Depends: M2.1
  - Do: build `cargo xtask catalog` and `--check`, `catalog/numbers.txt`, and
    `src/catalog/index.rs`, as `docs/subsystems/catalog.md`, "Entries and numbers", "Summaries",
    and "The generated index", describe ([ADR-0005](adr/0005-stable-entry-numbers.md)). Add
    `--check` to CI.
  - Accept: the first run numbers Doctrina's rules from 1 in alphabetical order, then its skills;
    the index compiles; `--check` passes; a test fails when a fixture changes or reuses a number.
  - Verify: `cargo xtask catalog --check` (expect exit 0); `cargo test --workspace --locked catalog`
    (expect pass)

- [x] **M2.3 — cli: arguments, help, exit codes, and `docs/cli.md`**
  - Note: on 2026-12-04 `src/cli/` was built. `COMMANDS` in `args.rs` is the one list of the
    commands and their flags, which the parser, `--help`, and `tests/cli_doc.rs` all read; `Exit`
    in `exit.rs` holds codes 0, 1, and 2; and `Output` in `output.rs` holds the writers that
    `main` hands over. `docs/cli.md` lists the codes the binary returns so far; codes 3 and 4
    keep their planned meanings and join with the plans in M2.7.
  - Note: the choices the spec left open, recorded in `docs/subsystems/cli.md`, "Arguments and
    the command tree": with no arguments, `agenticforge` prints the help until M2.7; there are
    no short flags such as `-h`; `--help` and `--version` must each be the only argument; and an
    error shows the argument it is about the way Rust's `{:?}` shows a string, so control and
    invisible characters are escaped. A standard output that can't be written, such as
    `/dev/full`, exits with code 1.
  - Note: `tests/cli.rs` now holds the first end-to-end tests of the built binary: `--help`, no
    arguments, `--version`, an unknown flag, an argument after `--help`, an argument that isn't
    UTF-8, and, on Linux only, a standard output on `/dev/full`. `tests/cli_doc.rs` compares
    `docs/cli.md` with `COMMANDS` and `Exit::ALL`, and checks that it catches a renamed, missing,
    or reordered flag, an extra command, and an extra or missing exit code.
  - Note: on 2026-12-04 with Rust 1.100.0 on Linux, `cargo test --workspace --locked cli_doc`
    passed (11 tests), and `cargo run --quiet -- --no-such-flag; echo $?` printed
    `error: unknown flag "--no-such-flag"`, the advice line, and `2`. The workspace's 178 tests
    and the other checks passed too. Clippy passed for `x86_64-pc-windows-msvc` and
    `aarch64-apple-darwin`, but the tests haven't run on macOS or Windows; the Windows-only test
    of an argument that isn't UTF-16 first runs in CI.
  - Depends: M1.3
  - Do: build the argument parser, the output type, `--help`, `--version`, and the exit codes, as
    `docs/subsystems/cli.md` describes; write `docs/cli.md` and the test that compares it with
    the command tree and the exit codes, and list it under **Checked documents**.
  - Accept: `--help` lists every command; an unknown flag exits with code 2 and names the flag;
    the test fails when `docs/cli.md` and the code disagree.
  - Verify: `cargo test --workspace --locked cli_doc` (expect pass);
    `cargo run --quiet -- --no-such-flag; echo $?` (expect an error naming the flag, then `2`)

- [x] **M2.4 — cli: `list` and `show`**
  - Note: done on 2026-12-06. `list` and `show` are in `src/cli/args.rs` and `src/cli/mod.rs`,
    with `Kind::ALL`, `Kind::name`, and `Entry::main_file` in `src/catalog/mod.rs`. The choices
    the spec left open are in `docs/subsystems/cli.md`, "Arguments and the command tree":
    `--kind` takes `rule` or `skill` until M4.3; a flag of a command other than the root has no
    request of its own (`Flag::request` is `None`), and `--help` shows it only in that command's
    usage line; `list` writes the headings `Rules:` and `Skills:`, aligns the columns across
    kinds, and keeps each line to 100 characters, counted as characters, by cutting a summary
    after its last whole word with `…`; `show` prints the main file byte for byte, and not a
    skill's other files; its number is the digits 0 to 9, up to `u32::MAX`; and `--version`
    prints a second line, `Doctrina commit <hash>`.
  - Note: the catalog has no retired number yet, so the unit test
    `a_retired_number_exits_with_2_and_names_its_entry` checks the retired case of `Accept`
    through `Error::Catalog` with a fixture; an unknown number runs through `run` and the built
    binary.
  - Note: on 2026-12-06 with Rust 1.100.0 on Linux, `cargo test --workspace --locked list` and
    `cargo test --workspace --locked show` passed, and `cargo run --quiet -- list` printed the 38
    entries with the numbers and names in `catalog/numbers.txt`, no line over 100 characters. The
    workspace's 629 tests and the other checks in "Everyday commands" passed. Coverage went from
    lines 98.84%, branches 88.34%, regions 98.27%, and functions 98.40% to 98.88%, 88.62%,
    98.31%, and 98.48%. Every new line and branch is covered; the five new regions that no test
    reaches are failures that can't happen, such as a write to a `String`. Clippy passed for
    `aarch64-apple-darwin`, and for this package for `x86_64-pc-windows-msvc`. The tests haven't
    run on macOS or Windows: on `main` at `6c50e32`, CI's test job fails on macOS in two
    `sync_doctrina` tests, whose fixture name `rules/Rust.md` meets `rules/rust.md` on a file
    system that ignores case, and on Windows, where an `xtask` catalog test calls
    `std::os::unix::fs::symlink` without `#[cfg(unix)]` and doesn't compile.
  - Note (from M2.3): add `list` and `show` to `COMMANDS` in `src/cli/args.rs`, each with a
    `` ## `agenticforge list` `` section and a `Flag` table in `docs/cli.md`, which
    `tests/cli_doc.rs` reads. The parser treats every argument that isn't a flag of the root as an
    unknown command, and a `Flag` has no value yet, so `--kind <kind>` needs both extended.
    `--version` is `version()` in `src/cli/mod.rs`.
  - Note (from M2.2): `agenticforge::catalog` holds `ENTRIES`, in the order of their numbers,
    `RETIRED`, `DOCTRINA_COMMIT`, and `find(number)`, which returns the entry, or
    `Error::Retired` with the entry the number belonged to, or `Error::Unknown`. An entry's
    `files` are in the byte order of their paths; at `1f21b08` each skill has only `SKILL.md`.
    A `summary` can be much longer than one line of 100 columns: the longest, `cpp`'s, has 716
    characters. Number 1 is the rule `android`.
  - Depends: M2.2, M2.3
  - Do: build `list`, with `--kind`, and `show`, and add the Doctrina commit to `--version`, as
    `docs/subsystems/cli.md` describes.
  - Accept: `list` prints every catalog entry grouped by kind, with the numbers in
    `catalog/numbers.txt`; `show <number>` prints the entry's text; a retired or unknown number
    exits with code 2.
  - Verify: `cargo test --workspace --locked list`; `cargo test --workspace --locked show` (expect
    pass); `cargo run --quiet -- list` (expect every Doctrina rule and skill, each with its number)

- [x] **M2.5 — install: root-confined writes**
  - Note: on 2026-12-04 `src/install/` was built: `RelPath` in `path.rs`; `Plan`, `Change`, and
    `Expected` in `plan.rs`; the checks before writing in `check.rs`; the writer in `write.rs`;
    and `fnv1a` in `hash.rs`, from RFC 9923 (FNV in `docs/specs.md`, new). `Project::check` runs
    the checks, and `Project::apply` runs them again, then writes. `TempProject` in
    `src/temp_project.rs`, compiled only for the library's tests, is the temporary-project helper.
  - Note: `Change` has `CreateFile` and `ReplaceFile` only. `UpdateBlock`, `EditConfig`, and
    `RemoveFile` join with M2.6, M4.6, and M3.3, which build the block editor, the configuration
    edit on top of M4.1's `formats`, and `remove`. The spec's `expected: Option<u64>` became the
    `Expected` enum. The other choices the spec left open are in `docs/subsystems/install.md`: no
    path part ends with `.`; case is compared with Unicode lowercase and uppercase; the root and
    the folders above it aren't checked; a plan with two changes to one path, or a file where
    another change needs a folder, is refused; and temporary files are named
    `.<name>.agenticforge-<n>.tmp`, with 16 numbers to try, and synced before the rename.
  - Note: on 2026-12-04 with Rust 1.100.0 on Linux, `cargo test --workspace --locked install`
    passed (60 tests), and the workspace's 244 tests and the other checks passed, the MSRV check
    with `+1.100.1`. Clippy also passed for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`.
    Disabling each check in turn (symbolic links, case, the hash, overlapping changes, the retry
    of a taken temporary name, `create_new`, and the removal of a failed temporary file) made at
    least one test fail. No test covers a failure while writing or syncing the temporary file,
    which needs a full disk. The Unix-only tests of permissions assume they don't run as root.
  - Note: on 2026-12-05 the maintainer chose to tick this task on CI's run for the push to `main`
    at `a9591de` (run 47562819270), which wasn't a pull request. The install tests passed on
    `macos-15` (61 of 61) and on `windows-2025` (53; the 8 marked `#[cfg(unix)]`, for sockets and
    permissions, aren't compiled there). Windows ran every `rejects_…` test and every
    `install_refuses_…` test except the one with a socket, so `symlink_dir` and `symlink_file`
    work on its runner. The same day, with Rust 1.100.0 on Linux,
    `cargo test --workspace --locked install` passed 61 tests.
  - Depends: M1.3
  - Do: build paths, plans, the checks before writing, and the writer, as
    `docs/subsystems/install.md` describes
    ([ADR-0010](adr/0010-writes-confined-to-the-project-root.md)), with the temporary-project test
    helper (`docs/04-quality.md`).
  - Accept: every hostile fixture in `install.md`, "Tests", is refused before anything is
    written, on all three operating systems.
  - Verify: `cargo test --workspace --locked install` (expect pass); on GitHub, the CI run passes
    on macOS and Windows

- [x] **M2.6 — clients: the standard layout for rules and skills, and the `AGENTS.md` block**
  - Note: on 2026-12-06, before any code, the maintainer made two choices. The generated index
    carries each rule's `paths` front matter as `Entry::paths`, which `cargo xtask catalog` reads
    and checks, so the block can show each rule's scope. And a project uses a client when it has
    one of the client's marker files, recorded as
    [ADR-0018](adr/0018-clients-detected-by-markers.md), which replaces the folders in ADR-0004:
    Agenticforge itself creates `.claude/`, and most repositories on GitHub have `.github/`.
  - Note: on 2026-12-06 `src/clients/` was built: `Client` with its markers, `detect`, `plan`,
    and `block`, the text between the markers. `src/install/` gained `block.rs`, the editor
    between the marker lines; `Change::UpdateBlock`, with its check and write; `Project::contains`;
    and the errors `TooLarge`, `NotUtf8`, and `Markers`. Choices the spec left open, now in
    `docs/subsystems/install.md` and `clients.md`: a shared file is read up to 1 MiB
    (`MAX_SHARED_FILE`); a marker line counts only on a line of its own; a new block goes after a
    blank line; and a marker counts only under its exact name, compared with the names
    `read_dir` returns, so `claude.md` isn't `CLAUDE.md` on any file system. `Change::content`
    went away, because the text a block edit writes depends on the file; the maintainer agreed on
    2026-12-06 to drop it and the assertion in `plan.rs` that tested it.
  - Note: the client entries in `docs/specs.md` were read again on 2026-12-06. Claude Code
    doesn't read `.agents/`, so its skill bridge stays. Cursor's docs now redirect to
    docs.grok.com ("Cursor is now Grok Build"), whose Terminal UI reads `.grok/skills/`, which
    nothing here writes; that Cursor reads `CLAUDE.md` is now UNVERIFIED. Copilot's CLI and cloud
    agent also read `CLAUDE.md` and `GEMINI.md`.
  - Note: the fixture projects are built in temporary folders by `TempProject` in
    `src/clients/tests.rs`, because `TempProject` is compiled only for the library's tests;
    `tests/fixtures/` gets its first projects in M2.7.
  - Note: on 2026-12-06 with Rust 1.100.0 on Linux, `cargo test --workspace --locked clients`
    passed (19 tests), and the workspace's 688 tests and the other checks in "Everyday commands"
    passed, the MSRV check with `+1.100.1`. Clippy also passed for `aarch64-apple-darwin` and
    `x86_64-pc-windows-msvc`. Coverage went from lines 98.88%, branches 88.62%, regions 98.31%,
    and functions 98.48% to 98.95%, 87.86%, 98.41%, and 98.59%. Every new line and function is
    covered. The branch total fell because the new tests' `matches!` guards add branches that
    only a failing test takes (ADR-0017); the new regions no test reaches are a failed
    `RelPath::fixed` on the module's own constant paths and an error while listing a folder's
    entries. The tests haven't run on macOS or Windows yet; CI runs them after a push.
  - Note (from M2.5): add `Change::UpdateBlock` to `src/install/plan.rs` with the block editor,
    and its check and write to `check.rs` and `write.rs`. Build each path with `RelPath::fixed`,
    `RelPath::join`, and `RelPath::join_name(name, ".md")`.
  - Note (from M1.8): add `/src/clients/` to the security-sensitive paths in
    `.github/CODEOWNERS`, because it decides what each client is given.
  - Depends: M2.2, M2.5
  - Do:
    - Check CC-MEM, CC-SKILL, SKILLS, AGENTSMD, CODEX-SKILLS, CURSOR-SKILLS, GEMINI-SKILLS, and
      COPILOT-SKILLS in `docs/specs.md`, and the client markers.
    - Build client detection, the rule and skill rows of the layout, and the managed block, as
      `docs/subsystems/clients.md` and `install.md`, "Managed blocks", describe
      ([ADR-0004](adr/0004-standard-conventions-for-any-llm.md)). Gemini CLI's
      `context.fileName` bridge waits for M4.6, which has the JSON writer.
  - Accept: plans for fixture projects with each client's markers, and with none, hold exactly
    the changes the layout lists; the block edit leaves text outside the markers unchanged.
  - Verify: `cargo test --workspace --locked clients` (expect pass)

- [x] **M2.7 — cli: `add` and the number prompt**
  - Note (from M2.3): with no arguments, `parse` in `src/cli/args.rs` asks for the help; this task
    replaces that with the list and the prompt, in `docs/cli.md` too. Add exit codes 3 and 4 to
    `Exit` and `Exit::ALL` in `src/cli/exit.rs` and to the table in `docs/cli.md`.
    `tests/cli.rs` exists, with the helpers `agenticforge` and `assert_output`.
  - Note (from M2.4): `list` in `src/cli/mod.rs` returns the text of `agenticforge list`, which
    the prompt prints first. `entry_number` in `src/cli/args.rs` reads one entry number, the
    digits 0 to 9 up to `u32::MAX`, for the number syntax to reuse, and `catalog::find` with
    `Error::Catalog` already exits with code 2 for an unknown or retired number.
  - Note (from M2.5): `Project::check` returns each refusal before anything is written, which
    fits exit code 3; `Project::apply` can also fail after writing some files, with `Error::Io`,
    `Error::TemporaryNamesTaken`, or a symbolic link or file that appeared after the checks. A
    file that exists but isn't in the record stays a `CreateFile`, which the checks refuse with
    `Error::Exists`, unless the user agreed, which makes it a `ReplaceFile` with
    `Expected::Anything`. The record stores `install::fnv1a`.
    `TempProject` is compiled only for the library's tests, so `tests/cli.rs` can't use it as it
    is; `tests/common/` needs its own copy or a `#[path]` to `src/temp_project.rs`.
  - Note (from M2.6): `clients::detect` returns the clients a project's markers show, and
    `--client` adds to that set, with the values of `Client::name`. `clients::plan` returns a
    `CreateFile` for every file and one `UpdateBlock` for `AGENTS.md`; this task turns a file that
    the record lists into a `ReplaceFile` with `Expected::Hash`. The block lists only the entries
    passed to `plan`, so `add` passes every installed entry from the record, not only the new
    ones, or the block forgets the earlier ones. `Project::contains` finds a file under its exact
    name, without following a symbolic link.
  - Note: on 2026-12-06 the maintainer chose two things about the record of installed entries:
    each entry keeps the Doctrina commit it came from, and `add` of an installed entry leaves its
    files alone, adding only the files it lacks. "The record of installed entries" in
    `docs/subsystems/install.md` gives the format, and `docs/cli.md` describes `add`.
  - Note: built `add` in `src/cli/add.rs`, the number syntax in `src/cli/numbers.rs`, the prompt
    in `src/cli/mod.rs`, `Record` in `src/install/record.rs`, `Project::read`, and
    `clients::files` and `clients::block_update`, which `clients::plan` now uses too. Exit codes 3,
    `Refused`, and 4, `Declined`, joined `Exit`. The end-to-end tests run the binary in a
    temporary copy of `tests/fixtures/projects/claude-code/`, made by a `TempProject` of their own
    in `tests/common/mod.rs`, beside `assert_snapshot`; the three snapshots in `tests/snapshots/`
    were each read before they were stored. The prompt is asked only when standard output is a
    terminal too, so `agenticforge | less` prints the list without a question.
  - Note: tests changed with the behavior this task changes, as the note from M2.3 above asks:
    with no arguments, `parse` returns `Prompt`, not `Help`, and the binary prints the
    list, not the help; `update`, not `add`, is the unknown command in two tests; `Exit::ALL` is
    `[0, 1, 2, 3, 4]`; the help lists `add`; and the `install` tests expect the reworded
    `TooLarge` and `NotUtf8` messages, which now cover the record too. In `tests/cli_doc.rs`, the
    check that catches an invented exit code adds it after the last code instead of after code 2,
    which is no longer last; its assertion is unchanged.
  - Note: on 2026-12-06 with Rust 1.100.0 on Linux, `cargo test --workspace --locked --test cli`
    passed (28 tests), and the workspace's 772 tests and the other checks in "Everyday commands"
    passed, the MSRV check with `+1.100.1`. Clippy also passed for `aarch64-apple-darwin` and
    `x86_64-pc-windows-msvc`, after it found an import that only the Unix-only tests used, which
    would have failed on Windows. Coverage went from lines 98.95%, branches 87.86%, regions
    98.41%, and functions 98.59% to 99.01%, 88.15%, 98.40%, and 98.73%; the one new line no test
    runs is the `?` after a write into a `String` in the plan's `Display`, which can't fail. By
    hand, `agenticforge` run in an empty folder under `script`, which gave it a terminal, printed
    the list and the prompt, and typing `19 33` and then `y` wrote exactly the four files the plan
    listed. The tests haven't run on macOS or Windows yet; CI runs them after a push.
  - Note: on 2026-12-07, CI run 47730519666 on commit `bc6a12e` ran the end-to-end tests on
    `macos-15` and `windows-2025`, and all 27 tests in `tests/cli.rs` passed on each; the 28th,
    `a_standard_output_that_fails_exits_with_1`, runs only on Linux. The maintainer chose on
    2026-12-07 to tick the task on that run.
  - Depends: M2.4, M2.6
  - Do: build `add`, the number syntax, the prompt, and the record of installed entries, as
    `docs/subsystems/cli.md` and `install.md`, "The record of installed entries", describe; add the
    snapshot helper and the end-to-end tests in `tests/cli.rs` (`docs/04-quality.md`).
  - Accept: in a temporary project, `add` writes the plan's files and the record; it refuses to
    write without `--yes` when input isn't a terminal; an existing user file isn't replaced
    without `--force`.
  - Verify: `cargo test --workspace --locked --test cli` (expect pass); by hand, in an empty
    folder, run `agenticforge`, type two numbers, and answer `y` (expect the files the plan listed)

- [x] **M2.8 — cli: measure `list` and enforce its budget**
  - Note (from M2.4): `agenticforge list` reads nothing from disk: it formats the entries that
    the binary embeds into one `String` and writes it with one `write_all` and one `flush`.
  - Note: built `cargo xtask bench` in `xtask/src/bench.rs`, as "`bench`" in
    `docs/subsystems/xtask.md` describes. Each run's standard output goes to the null device, so
    the time is the program's own and not a terminal's, and with 50 runs the median is the mean
    of the 25th and 26th fastest. CI doesn't run it, because the limit holds only on the machine
    it was set for, as `docs/04-quality.md` now says. In `xtask/src/main.rs`, the test
    `rejects_a_planned_command_as_unknown` names `release` instead of `bench`, which now exists.
  - Note: on 2026-12-07, on the Intel Core i7-11800H under Linux 7.2.15 with Rust 1.100.0, five
    runs of `cargo xtask bench` gave medians of 1.276, 1.476, 1.151, 1.219, and 0.908 ms, each with
    exit code 0; the slowest single run took 8.403 ms. Other programs were running on the
    machine. Coverage went from lines 99.01%, branches 88.15%, regions 98.40%, and functions
    98.73% to 98.98%, 88.22%, 98.37%, and 98.56%; the lines no test runs in `bench.rs` are its
    entry point, `run`, which builds the release binary, as `coverage` and `deps` leave theirs.
  - Depends: M2.4
  - Do: build `cargo xtask bench`, which builds the release binary, runs `list` 50 times, and
    fails when the median wall time is over the budget in `docs/00-overview.md`. Record the
    measured median in a note here.
  - Accept: the bench prints the median and the limit, and passes on the Intel Core i7-11800H.
  - Verify: `cargo xtask bench` on the maintainer's machine (expect a median of 20 ms or less, and
    exit 0)

**Exit criteria (M2):** on Linux, macOS, and Windows, adding every Doctrina rule and skill to an
empty project writes exactly the files `docs/subsystems/clients.md` lists, and the maintainer sees
the rules and skills load in at least two clients.

---

## M3 — Stay in line with Doctrina

**Goal:** a change in Doctrina reaches users: a weekly pull request brings it into the catalog,
and `agenticforge update` brings it into their projects without losing the values they filled in.

- [x] **M3.1 — install: merge new rule text and keep Project details**
  - Note: done on 2026-12-07. `formats::markdown::project_details` splits a rule into pieces:
    the text before each value of its **Project details**, the value, and the rest, which join
    back into the rule byte for byte. `install::merge_rule(installed, new)` returns `Merged`, the
    new text with each filled-in value of the same name and the filled-in values the new rule has
    no name for (`dropped`), or a `MergeError` that names the text it couldn't read. It plans and
    writes nothing.
  - Note: choices the spec left open, recorded in `docs/subsystems/install.md` and `formats.md`:
    a placeholder (a value that starts with `[FILL IN`, after any whitespace) whose name the new
    rule lacks isn't in `dropped`, since it holds nothing the user wrote; a value's blank lines at
    its end belong to the layout, which is the new rule's; values taken from the installed rule get
    `\n` line endings; the section ends at a heading of level 1 or 2; and a bullet in the section
    that isn't a value, a name given twice, and a code fence that never closes are refused, as are
    a missing or second section.
  - Note: the fixtures in `tests/fixtures/rules/` are the 12 rules whose text changed between
    Doctrina first adding them and commit `1f21b08`, each as first added, with each commit in
    `SOURCE` and Doctrina's MIT `LICENSE` beside them; the other 13 rules haven't changed, so
    their current text is also their first. Since then Doctrina added `Languages` to four rules
    and `Gate evidence` to `roadmap-and-docs`, and removed or renamed no value, so the removed and
    renamed cases are small fixtures in the tests. The tests on the real rules are in
    `tests/merge.rs`, since the `formats` and `install` layers may not use `catalog`; the package's
    `include` leaves out `tests/`, so their fixtures and `.claude/rules/` aren't published.
  - Note: on 2026-12-07 with Rust 1.100.0 on Linux, `cargo test --workspace --locked merge`
    passed (11 unit tests in `src/install/merge.rs` and 6 in `tests/merge.rs`), and so did the
    workspace's tests. Breaking each check in turn (the placeholder test and the whitespace before
    it, keeping installed placeholders, listing them as dropped, both line-ending conversions, the
    fences, the closing fence's length and character, inline code, two-character runs, the blank
    lines at a value's end, both heading levels and a bare `#`, the spaces after the heading, the
    name's checks, a bare `-`, the repeated name and section, the unclosed fence, and the `\r`
    before `\n`) failed at least one named test.
  - Depends: M2.7
  - Do: build the merge as `docs/subsystems/install.md`, "Updating a rule", and `formats.md`,
    "Markdown sections", describe ([ADR-0006](adr/0006-embedded-doctrina.md)).
  - Accept: merging each Doctrina rule from an older commit into the current one keeps every
    filled-in value, and the fixtures for an added, a removed, and a renamed value give the
    planned results.
  - Verify: `cargo test --workspace --locked merge` (expect pass)

- [x] **M3.2 — cli: `update`**
  - Note (from M2.7): each entry in `.agenticforge/installed` has its own Doctrina commit, and
    `add` leaves an entry from another commit as it is, without the bridges of a client found
    since, so its files stay alike; `update` brings such an entry to the binary's commit and adds
    the bridges it lacks. `add` reads the record with `Project::read` and `Record::parse`, and
    plans with `clients::files` and `clients::block_update`. The record's hashes are of the bytes
    Agenticforge wrote, with `\n` line endings, so a checkout that converts a file to `\r\n`
    makes it look edited; decide whether `update` compares the hash with line endings
    normalized.
  - Note (from M3.1): `install::merge_rule(installed, catalog_text)` gives the rule's new text and
    `dropped`, the filled-in values whose names the new rule doesn't have; show them and drop them
    only when the user agrees (`docs/subsystems/install.md`, "Updating a rule"). The merge takes
    all general text from the new rule, so a user's edit outside **Project details** is lost
    without a word; decide whether `update` shows it, which the record's hash can tell. A
    `MergeError` leaves the rule as it is; give it an exit code in `docs/cli.md`.
  - Note: on 2026-12-07 the maintainer chose three things for `update`. A file counts as
    unchanged when its hash matches the record's, either as it is or with each `\r\n` read as
    `\n`. The record also keeps, for a rule's file, a hash of the rule without its **Project
    details** values, which `add` writes too, so `update` treats a rule edited outside its values
    as a conflict, as it does an edited skill. An installed rule whose **Project details** can't
    be read refuses the whole update with exit code 3, and a new text that can't be read is a bug,
    with exit code 1.
  - Note: done on 2026-12-07. `agenticforge update [<numbers>] [--yes] [--force]` is
    `src/cli/update.rs`, and what it shares with `add`, reading the record and printing, asking
    about, and applying a plan, moved to `src/cli/planned.rs`. A rule's line in the record has a
    second hash, `install::general_hash` of what Agenticforge wrote (`Written` in
    `src/install/record.rs`), which `add` writes too. No release had the old format, and a record
    without the second hash still reads.
  - Note: choices the spec left open, recorded in `docs/subsystems/cli.md`, `install.md`, and
    `docs/cli.md`: a dropped value needs the same consent as a changed file; a number named that
    isn't installed is listed under `Not installed, left out:` and skipped; an argument with only
    separators is a usage error, so an empty list can't update everything; a recorded file that is
    missing is created again; an entry at this commit gets only the files it lacks, as with `add`;
    a rule recorded without its second hash counts as edited unless its whole hash matches; a
    rule's file that is too large or isn't UTF-8 refuses the update with exit code 3, and a skill's
    counts as changed; and a dropped value is printed with its control characters escaped.
  - Note: tests changed with the behavior. `rejects_a_planned_command_as_unknown` in
    `src/cli/args.rs` and `an_unknown_command_exits_with_2_and_names_the_command` in
    `src/cli/mod.rs` name `remove` instead of `update`, which now exists, and the help tests
    expect the `update` line. `is_yes_accepts_y_and_yes_in_any_case` moved from `add.rs` to
    `planned.rs` unchanged. The record's second hash changed `file_line` in `add.rs`'s tests, the
    unit tests in `record.rs`, and, in `tests/cli.rs`, `normalized_record` and
    `assert_record_hashes`, which now compares every word of a file's line. The snapshot
    `tests/snapshots/add-claude-code-record.txt` gained a second `<hash>` on the line of
    `.claude/rules/rust.md`, its only change, read before it was replaced.
  - Note: on 2026-12-07 with Rust 1.100.0 on Linux, `cargo test --workspace --locked --test cli
    update` passed (6 tests), and so did the workspace's 878 tests and the other checks in
    "Everyday commands", the MSRV check with Rust 1.100 included. The end-to-end tests update
    `rust` as Doctrina first added it (`tests/fixtures/rules/rust.md`), with its 14 values filled
    in, and check that the plan and the error in `docs/cli.md` are what the binary prints.
    Coverage went from lines 99.03%, branches 88.77%, regions 98.45%, and functions 98.64% to
    99.08%, 88.85%, 98.49%, and 98.70%. The new lines no test runs are a `continue` in `update`
    that no record can reach and the error side of a `writeln!` to a formatter.
  - Depends: M3.1
  - Do: build `update` as `docs/subsystems/cli.md` describes.
  - Accept: in a project with an older rule whose **Project details** are filled in, `update`
    replaces the general text and keeps the values; a skill the user changed is a conflict.
  - Verify: `cargo test --workspace --locked --test cli update` (expect pass)

- [x] **M3.3 — cli: `remove`**
  - Note (from M2.5): add `Change::RemoveFile { path, expected: u64 }` to `src/install/plan.rs`,
    with its check (a regular file with that hash) in `check.rs` and the removal in `write.rs`.
  - Note (from M2.7): `add` refuses a record that names a retired or unknown entry, with
    `Error::RecordedEntry` and exit code 3, because it resolves every recorded entry against the
    catalog to list it in the `AGENTS.md` block; `remove` needs a way to remove such an entry from
    the record, whose files it knows from the record alone.
  - Note (from M3.2): `src/cli/planned.rs` holds what `add` and `update` share: `Recorded`, which
    reads the record and plans the block and the record, and `Planned`, which prints a plan,
    marks each file that needs consent, asks, and applies it. `update` keeps a file that an
    entry's new version no longer lists in the record and on disk, since there is no
    `RemoveFile` yet; no entry has such a file today, as every skill has one file. With
    `RemoveFile`, `update` could remove it too, asking first when the user changed it.
  - Note: on 2026-12-08 the maintainer chose three things for `remove`. A rule whose only change
    is the values filled in under its **Project details** counts as changed, since removing it
    deletes them, so it needs `--force` or a `y`; for `update` it doesn't. The folders a removal
    leaves empty, such as `.agents/skills/<name>/`, stay. `update` keeps a file an entry's new
    version no longer lists, as before; removing it is in the backlog.
  - Note: done on 2026-12-08. `agenticforge remove <numbers> [--yes] [--force]` is
    `src/cli/remove.rs`. `install::Change::RemoveFile { path, expected }` takes `Expected`, not the
    planned `u64`, so a file the user agreed to remove goes whatever it holds; its check is
    `ReplaceFile`'s, and `remove` in `src/install/write.rs` looks at each folder and the file again
    and removes the file without creating a folder. `RelPath::recorded` makes a path from the
    record's text, checked as fixed text is. `Recorded::read_any` in `src/cli/planned.rs` keeps an
    entry the catalog doesn't have out of `entries` instead of refusing the record, so `remove`
    removes such an entry from its record lines alone, as the note from M2.7 asks; `add` and
    `update` still refuse it, and their advice now names `agenticforge remove`.
  - Note: choices the spec left open, recorded in `docs/subsystems/cli.md`, `install.md`, and
    `docs/cli.md`: a number the record doesn't list is looked up in the catalog after the record
    is read, so an unknown or retired one exits with code 2 and one that names an entry is listed
    under `Not installed, left out:`; a recorded file that is missing gets no change; a file that
    is too large or isn't UTF-8 counts as changed; the record keeps its clients, with those the
    markers show, as `update` writes them; with every entry removed, the block says "Nothing is
    installed." and the record keeps its clients; an entry left installed that the catalog doesn't
    have refuses the plan with exit code 3, since the block must list it; and a changed file
    without consent is `cli::Error::Removes`, whose advice says to copy what is needed and pass
    `--force`. `Planned::question` now builds each question from what the plan needs consent for,
    which gives `update`'s questions the same text as before.
  - Note: tests changed with the behavior. `rejects_a_planned_command_as_unknown` in
    `src/cli/args.rs` became `rejects_a_command_it_does_not_have_as_unknown`, and it and
    `an_unknown_command_exits_with_2_and_names_the_command` in `src/cli/mod.rs` name `uninstall`,
    since `remove` exists and no command is planned. The help test expects the `remove` line.
    `the_question_names_what_the_plan_needs_consent_for` in `src/cli/planned.rs` compares with the
    same question texts, written out, since the constants it named became the parts of each
    question. `refuses_a_record_that_lists_an_entry_this_catalog_does_not_have` in
    `src/cli/add.rs` expects the new advice for an unknown entry; for an unknown client the
    advice is as it was.
  - Note: on 2026-12-08 with Rust 1.100.0 on Linux, `cargo test --workspace --locked --test cli
    remove` passed (8 tests), and so did the workspace's 923 tests and the other checks in
    "Everyday commands", the MSRV check with Rust 1.100 included. The end-to-end tests remove a
    rule and a skill from a project that uses Claude Code, refuse a rule whose values were filled
    in until `--force` is given, and check that the plan and the error in `docs/cli.md` are what
    the binary prints. Coverage went from lines 99.08%, branches 88.85%, regions 98.49%, and
    functions 98.70% to 99.11%, 88.30%, 98.53%, and 98.74%. Every line and branch added outside
    the tests runs, both ways for a branch; branches fell because the new tests check error
    variants with `matches!` and a guard, whose other side only a failing test takes (ADR-0017,
    which measures branch coverage on a pinned nightly).
  - Depends: M2.7
  - Do: build `remove` as `docs/subsystems/cli.md` describes.
  - Accept: `remove` deletes only the files the record lists for those entries, refuses a file the
    user changed unless they agree, and updates the record and the `AGENTS.md` block.
  - Verify: `cargo test --workspace --locked --test cli remove` (expect pass)

- [ ] **M3.4 — ci: the weekly Doctrina sync pull request**
  - Note: the maintainer's choices on 2026-12-09. `cargo xtask sync-doctrina` leaves out each
    `rules/<name>.mdc`, the copy of a rule in Cursor's format, when `rules/<name>.md` is in the
    commit, and refuses one with no such rule. A run opens or refreshes a pull request whenever
    Doctrina's `main` moved, even when only `SOURCE` and the README's links to that commit
    changed, from one branch, so at most one sync pull request is open. The workflow's
    `GITHUB_TOKEN` opens it, so GitHub holds its `ci.yml` and `codeql.yml` runs until the
    maintainer approves them on the pull request; the first choice, dispatching both workflows
    on the branch, was dropped the same day, because GitHub's docs don't say whether the ruleset
    counts checks from a dispatched run.
  - Note: built on 2026-12-09, except the run on GitHub. `sync-doctrina` leaves out
    `rules/<name>.mdc` in `xtask/src/sync_doctrina/checkout.rs`, counts only the files it copies
    against `MAX_FILES`, and refuses a copy with no rule as `Error::CursorCopyWithoutRule`. In a
    scratch copy of this repository, a sync of Doctrina's `main` at `d1320e9` changed the skill
    `security-sweep`, `README.md`, and `SOURCE`, and rewrote the index; `cargo xtask catalog`
    numbered and retired nothing; and every test passed on that copy. So the first run should
    open `fix(catalog): sync Doctrina at d1320e92b6bf`.
  - Note: `.github/workflows/doctrina-sync.yml` runs on Mondays at 05:23 UTC and by hand, in
    `jabbott-iii/Agenticforge` only. A dry run of its three shell steps on 2026-12-09, against a
    local bare repository and a stub `gh`, gave each expected result: the first run pushed the
    branch and opened a pull request; a second run, with that pull request open and the same
    files, pushed nothing and edited its description; a maintainer's commit on the open pull
    request's branch made the run stop with a warning and push nothing; the same commit with no
    pull request open was pushed over, and a pull request opened; and with `main` already synced,
    the run committed nothing and called no `gh` command. The title's type, checked on sample
    `catalog` output, is `feat` for a new or returned entry and `fix` otherwise, with `!` for a
    retired one.
  - Note: GitHub's docs don't confirm everything the workflow relies on, marked UNVERIFIED in
    GHA-USES, GHA-TOKEN, and GH-CLI in `docs/specs.md`: a job's `if` on `github.repository`, a
    step's output in a later step's `if`, `RUNNER_TEMP`, the permissions that pushing and opening
    a pull request need, and `gh auth setup-git` with only `GH_TOKEN` on GitHub CLI 2.106.0
    (tested on 2.45.0). The first run on GitHub settles them.
  - ⏳ needs GitHub: the maintainer turns on "Allow GitHub Actions to create and approve pull
    requests", merges this change, and runs **Doctrina sync** by hand from **Actions**. It opens
    one pull request, `fix(catalog): sync Doctrina at d1320e92b6bf` while Doctrina's `main` is at
    `d1320e9`, whose held `ci.yml` and `codeql.yml` runs pass once approved and satisfy
    `BestBranch`. Once that pull request merges, a second run by hand opens none.
  - Note (from M2.1): any new commit on Doctrina's `main` changes the copy, even one that touches
    no rule or skill, because `SOURCE` and the README's rewritten links name the commit. So
    every week that Doctrina's `main` moves, the run opens a pull request. Decide whether a run
    whose only changes are those lines opens one.
  - Note (from M2.2): `cargo xtask catalog` can't tell a rename from a removal and an addition;
    only `--rename <old> <new>` keeps the number. So in a pull request whose sync report says an
    entry looks renamed, the maintainer reruns `cargo xtask catalog --rename <old> <new>` on its
    branch before merging. Once the new name has a number on `main`, `--rename` refuses it, and
    the old number stays retired for good. `cargo xtask catalog --check` needs `origin/main`, so
    the workflow fetches it, as the `catalog` job in `ci.yml` does with `fetch-depth: 0`.
  - Note (from M3.1): Doctrina's `main` at `d1320e9` (2026-12-06) adds `rules/<name>.mdc`, a copy
    of each rule, and `cargo xtask sync-doctrina --check` on it stops at `rules/android.mdc`, a file
    the catalog can't hold, and exits with 1 (2026-12-07). Until the sync skips those files or
    Doctrina moves them, every run fails before it can open a pull request.
  - Depends: M1.7, M2.2
  - Do: write `.github/workflows/doctrina-sync.yml`: weekly and on demand, check out Doctrina's
    `main`, run `cargo xtask sync-doctrina` and `cargo xtask catalog`, and open a pull request
    with the GitHub CLI when anything changed, with the sync's report as its description.
  - Accept: a run with Doctrina changed opens one pull request; a run with nothing changed opens
    none.
  - Verify: `cargo xtask deps` (expect exit 0); on GitHub, run the workflow by hand and read its
    result

**Exit criteria (M3):** a rule changed in Doctrina reaches a project through the sync pull
request, a build, and `agenticforge update`, and every value the project filled in survives.

---

## M4 — Agents and MCP servers as modules

**Goal:** Agenticforge installs agents and MCP servers that it carries as modules, registers them
with each client a project uses, and runs the servers from its own binary.

- [x] **M4.1 — formats: JSON and TOML readers and writers**
  - Note: done on 2026-12-04. `cargobay-codec` 0.1.0 is the package's one dependency, wrapped in
    `src/formats/` with 1 MiB of text, 64 levels of nesting, and 1 MiB strings; its owners on
    crates.io were checked again (one, `jabbott-iii`). The tree commands list `agenticforge`,
    `cargobay-codec` 0.1.0, and `xtask` after the change, and only `agenticforge` and `xtask`
    before it.
  - Note: the JSON wrapper refuses a byte order mark, as `xtask`'s reader did, because RFC 8259
    says not to add one and a rewrite would drop it. The TOML wrapper keeps one, because the codec
    keeps it and nothing is written before it. Codex `rust-v0.174.0` reads TOML 1.1 through
    `toml` 0.9.11, as far as the crates show (CODEX-CONFIG, Partial); the codec writes TOML 1.0,
    which a 1.1 parser reads.
  - Note: `xtask` now depends on the `agenticforge` library and reads `cargo metadata` with
    `formats::json::parse`. `xtask/src/json.rs` and its 20 tests are gone; the cases they covered
    (whitespace, numbers, escapes, unpaired surrogates, control characters, truncated input,
    trailing text, repeated keys, the depth limit, and columns after multibyte characters) are
    tests in `src/formats/json.rs`. The one `xtask` test that quoted the old reader's message now
    quotes the new one. The depth limit went from 128 to 64.
  - Note: the property tests' generator is `TestRng` in `src/test_rng.rs`, SplitMix64 written
    from Vigna's public-domain `splitmix64.c`, beside the unit tests that use it, as `TempProject`
    is, rather than in `tests/common/`. The property tests run seeds 0 to 511 (JSON) and 0 to 255
    (TOML). Breaking each check in turn (the byte order mark and repeated-key refusals, the
    comment lines kept, the floor under them, the `Scattered` check, CR LF, the byte order mark
    in a region, and the blank lines) failed at least one named test; skipping the comparison
    after a removal failed none, because no known input reaches it.
  - Note: the unit tests read `tests/fixtures/formats/` with `include_str!`, which the package's
    `include` leaves out, so the published package's unit tests don't compile on their own (see
    M5.5).
  - Note (from M1.5): `xtask/src/json.rs` reads JSON for `cargo xtask deps`. Once this task
    builds the package's reader, switch `xtask` to it, so the repository keeps one.
  - Note (from M1.9): wrap `cargobay-codec` 0.1 as `docs/subsystems/formats.md` describes
    (ADR-0016), and add it to `Cargo.toml` in the same change, running the tree commands before
    and after. Pass Agenticforge's own limits, never `Limits::DEFAULT`, which accepts 64 MiB.
    The codec keeps repeated JSON keys, skips a leading byte order mark, and writes pretty JSON
    without a final line break; its `Document` can't remove a TOML table, so the wrapper splices
    from the table's header span. Settle whether the wrapper refuses a byte order mark, and check
    which TOML version Codex reads. Check DEPENDABOT in `docs/specs.md` again, which M1.9 left
    for this task because the crate first enters `Cargo.toml` here.
  - Depends: M1.9
  - Do: check JSON and TOML in `docs/specs.md`, then build them as `docs/subsystems/formats.md`
    describes, or wrap the crates M1.9 adopted; add the seeded generator for property tests.
  - Accept: the property, edit, and hostile-input tests in `formats.md`, "Tests", pass.
  - Verify: `cargo test --workspace --locked formats` (expect pass)

- [x] **M4.2 — mcp: the stdio runtime**
  - Note: on 2026-12-05, MCP-SPEC was checked again (Partial: the end of each version's
    `schema.ts` was read only through a summary), JSONRPC was verified, and MCP-CLIENTS was added
    to `docs/specs.md` (Partial). Codex `rust-v0.174.0` sends 2025-06-18 by default and accepts
    any version back, Gemini CLI v0.72.0 and GitHub Copilot in VS Code send 2025-11-25, Claude
    Code's v2 runtime and an opt-in Codex mode ask for 2026-07-28 first, and Cursor and the
    Copilot CLI state no version. So the runtime speaks both 2026-07-28 and 2025-11-25, and
    chooses for each request: one whose `_meta` names a protocol version gets 2026-07-28, any
    other 2025-11-25.
  - Note: choices the spec left open, recorded in `docs/subsystems/mcp.md`: `initialize` always
    answers 2025-11-25; the tools before `initialize` and a second `initialize` get -32600; a
    batch gets one -32600; a line over 1 MiB gets -32600 and is dropped as it is read; lines of
    only spaces, tabs, and carriage returns are skipped; `ttlMs` is one hour and `cacheScope`
    `"public"`; and every tool is sent with `readOnlyHint: true`. The sketch's `ToolDef` became
    `Server` and `Tool`, with `call: fn(&Args) -> Result<String, ToolError>`, no `read_only`
    field, and no `Context` until M4.5. `formats::json` gained `to_string_compact`.
  - Note: `tests/mcp.rs` drives `mcp::serve` with a fixture server, not the built binary as
    `mcp.md` planned, because the binary has no server until M4.4, and a server only for tests
    would ship in it or need code that behaves differently under test. `tests/cli.rs` runs every
    server in `mcp::SERVERS` through the binary, so it covers `doctrina` once M4.4 adds it.
  - Note: on 2026-12-05 with Rust 1.100.0 on Linux, `cargo test --workspace --locked --test mcp`
    passed (23 tests), and the workspace's 412 tests and the other checks passed, the MSRV check
    with `+1.100.1`. Breaking each check in turn (the line limit, blank lines, the second
    `initialize`, the version check, the capabilities check, the wait for `initialize`,
    `isError`, `readOnlyHint`, both ends of the tool-name length, a bad `id` beside a `result`,
    array `params`, and the server lookup) failed at least one named test.
  - Note (from M4.1): `formats::json` has only a pretty writer, which writes several lines and
    ends with a line break. An MCP message over stdio is one line, so this task adds a compact
    writer, from the codec's, to `src/formats/json.rs`.
  - Depends: M2.3, M4.1
  - Do: check MCP-SPEC and JSONRPC in `docs/specs.md`, and which versions the five clients send;
    build the loop, the versions, the tool registry, and `agenticforge mcp <name>`, as
    `docs/subsystems/mcp.md` describes ([ADR-0008](adr/0008-mcp-over-stdio-in-the-binary.md));
    add `tests/mcp.rs`.
  - Accept: scripted conversations in each supported version get exactly the expected responses,
    and hostile input gets errors while the server keeps running.
  - Verify: `cargo test --workspace --locked --test mcp` (expect pass)

- [x] **M4.3 — catalog: the module format and `cargo xtask new`**
  - Note: the maintainer's choices on 2026-12-09. Until M4.6 and M4.7 install agents and MCP
    servers, `agenticforge add` refuses the number of one with exit code 2, as it refuses any
    number it can't use, while `list` and `show` show them. A module needs a version bump when
    any file in its folder other than `README.md` and `CHANGELOG.md` is added, removed, or
    changed since `origin/main`, because those two are never installed.
  - Note: done on 2026-12-09. The library has `Kind::Agent`, `Kind::McpServer`, and
    `Kind::is_module`, and `Module`, `ModuleKind`, and `Version` in `src/catalog/module.rs`;
    `catalog::MODULES`, from the generated `src/modules.rs`, and `catalog::servers()`, which
    replaced M4.2's empty `mcp::SERVERS`. `xtask/src/catalog/module.rs` reads the module folders,
    writes `src/modules.rs`, and runs the version check, and `xtask/src/new.rs` writes a module
    from `xtask/templates/`. `list`, `show`, `--kind`, and the register take the new kinds; the
    `AGENTS.md` block and the client plan leave modules out until M4.6 and M4.7.
  - Note: choices the spec left open, recorded in `docs/subsystems/modules.md`: the index refers
    to a module's summary in its `mod.rs` instead of copying it; a module's server is built from
    its name, version, and tools; an agent's clients and tool limits wait for M4.7, which reads
    them; and the version check compares with `origin/main` directly, as the register check does,
    so a branch behind `main` may name a module that changed only on `main`. The layout of
    `src/modules.rs` was checked against rustfmt 1.11.0 on 2026-12-09: a blank line before each
    module, so rustfmt doesn't sort the `mod` items, and the `MODULES` array on one line while its
    items fit in 60 columns, then one item to a line.
  - Note: removing or renaming a module folder leaves `src/modules.rs` naming a file that is gone,
    so neither the library nor `xtask` compiles. Build `xtask` first (`cargo build -p xtask`),
    change the folder, then run `target/debug/xtask catalog`.
  - Note: on 2026-12-09, in a copy of this repository with `origin/main` at its `HEAD`,
    `cargo xtask new mcp-server example` gave the module number 39, and the format, lint, and test
    checks passed; `agenticforge list --kind mcp-server` listed it, `show 39` printed its README,
    `add 39` exited with code 2, and `agenticforge mcp example` answered `initialize` and
    `tools/list`. `cargo xtask catalog --check` exited with 0 with the new module, 1 after a
    change to its `mod.rs` or a new `tools.rs`, 0 after a change to only its README and
    changelog, and 0 again after its version went to 0.2.0 with a changelog section.
  - Note (from M4.2): an MCP server module defines an `mcp::Server`, a name, a version, and its
    `mcp::Tool`s, and the generated code lists each one in `mcp::SERVERS` in `src/mcp/mod.rs`,
    which is empty today. `Server::check` refuses a bad tool name, a repeated name, or an input
    schema that isn't a JSON object schema; the unit test
    `every_built_in_server_passes_its_check_and_has_its_own_name` runs it on every server.
  - Note (from M1.8): once `cargo xtask new` exists, update "Agents and MCP servers" in
    `CONTRIBUTING.md` and the "Module request" issue form, and add the module checks to the pull
    request template: the version bump, the `CHANGELOG.md` entry, and
    `cargo xtask catalog --check`.
  - Note (from M2.2): add `Agent` and `McpServer` to `Kind` in `src/catalog/mod.rs`, and to `Kind`
    in `xtask/src/catalog/register.rs`, whose `parse` and `Display` need a word in the register
    for each. `assign` numbers new entries in the order of the catalog, sorted by kind in the
    order the variants are declared, then by name, so declare the new kinds after `Skill` to
    number modules after skills, as the spec says. `index.rs` in
    `xtask/src/catalog/` writes the index in rustfmt's layout by hand, and its tests pin the
    layout, so check `src/modules.rs` with `cargo fmt --all --check` too. A sync rewrites the
    index through `refreshed_index`, which leaves modules alone.
  - Note (from M2.4): add each new kind to `Kind::ALL` and `Kind::name` in `src/catalog/mod.rs`
    (`agent` and `mcp-server`), to `heading` in `src/cli/mod.rs`, and to the usage of `LIST` in
    `src/cli/args.rs` and the `--kind` row in `docs/cli.md`; and teach `Entry::main_file` that a
    module's main file is its `README.md`, which `show` prints.
  - Depends: M2.2
  - Do: build the module description, `src/modules.rs` generation, the scaffold templates, and
    the version check against the base branch, as `docs/subsystems/modules.md` describes
    ([ADR-0007](adr/0007-agent-and-mcp-server-modules.md)).
  - Accept: `cargo xtask new mcp-server <name>` writes a module that builds, gets the next number,
    and passes the module tests; a changed module without a version bump fails the check.
  - Verify: `cargo test -p xtask --locked new`; `cargo xtask catalog --check` (expect pass and
    exit 0)

- [x] **M4.4 — mcp: the `doctrina` server**
  - Note: built on 2026-12-09. `cargo xtask new mcp-server doctrina` gave the module the number 39,
    in `catalog/mcp-servers/doctrina/`, version 0.1.0. Its tools are `list_entries`, `get_entry`,
    and `search`, over Doctrina's rules and skills only; `get_entry` refuses a module's number.
    The choices the spec left open are in `docs/subsystems/mcp.md`, "The `doctrina` server": a
    name that a rule and a skill share is refused with both numbers; a skill of several files
    gives each after `==> <path> <==`, `SKILL.md` first; `search` matches within one line,
    ignoring case beyond ASCII, and shows up to 5 lines of an entry, each cut after 200
    characters, and counts the rest; a query is 1 to 1,000 characters; and the input schemas use
    only `type`, `properties`, `description`, `enum`, and `required`, with each tool checking its
    own arguments. `catalog::find_in` became `pub(crate)` for the tools' fixture tests.
  - Note: MCP-SPEC's tools pages for 2025-11-25 and 2026-07-28 were read again on 2026-12-09 and
    agree with the runtime: an invalid argument is a result with `isError: true`, an unknown tool
    a JSON-RPC error. They recommend `"additionalProperties": false` only for a tool with no
    arguments, which `doctrina` doesn't have.
  - Note: `tests/mcp.rs` talks to the built binary in both protocol versions, one request ending
    in `\r\n`, and compares each response byte for byte, the tool list included.
    `tests/cli.rs` checks that `add 19 39 --yes` exits with 2 and writes nothing.
  - Note: the filter in `Verify`, `doctrina`, runs 5 of the module's 25 unit tests, because they
    are named `modules::m39::tests::…`; `cargo test --workspace --locked` runs them all.
  - Note: `cargo xtask coverage` passed on 2026-12-09 (lines 99.32%, branches 88.70%, regions
    98.70%, functions 98.80%), but it measures only `src/`, `xtask/src/`, and `tests/`, so module
    code in `catalog/` isn't in its totals or held to its floors. Read from the same profile with
    `llvm-cov report`, `catalog/mcp-servers/doctrina/mod.rs` had 474 of 475 lines, 29 of 30
    branches, and all 60 functions covered; the one miss is the `panic!` in the test helper
    `args`, which only a failing test reaches (ADR-0017).
  - Note (2026-12-10): `cargo xtask coverage` now counts the module, with the same counts, the
    user's choice ([ADR-0019](adr/0019-coverage-counts-the-modules.md), coverage counts the
    modules). The totals went to lines 99.33%, branches 88.87%, regions 98.72%, and functions
    98.83%.
  - Note (from M4.3): start the module with `cargo xtask new mcp-server doctrina`. Its server
    joins `catalog::servers()`, which replaced `mcp::SERVERS`, by being a module, so the note
    below applies to it. With the first real module, add an end-to-end test to `tests/cli.rs`
    that `agenticforge add` with its number exits with code 2 until M4.6; M4.3 tested the
    refusal only on fixture entries, because no module existed.
  - Note (from M4.2): once `doctrina` is in `mcp::SERVERS`,
    `every_built_in_server_answers_on_standard_output_and_exits_when_input_closes` in
    `tests/cli.rs` starts it through the binary. Add conversations with the built binary in each
    protocol version to `tests/mcp.rs` (`docs/04-quality.md`), and list the server and its tools
    in `docs/cli.md`, whose `agenticforge mcp` section says that no server is built in yet.
  - Depends: M4.2, M4.3
  - Do: build the module and its tools as `docs/subsystems/mcp.md`, "The `doctrina` server",
    describes.
  - Accept: each tool answers every valid argument and reports every error.
  - Verify: `cargo test --workspace --locked doctrina` (expect pass)

- [x] **M4.5 — mcp: the `roadmap` server**
  - Note: built on 2026-12-10 as `catalog/mcp-servers/roadmap/`, entry number 40, version 0.1.0,
    with the tools `next_task`, `get_task`, `list_tasks`, and `get_decision`
    (`docs/subsystems/mcp.md`, "The `roadmap` server"). The runtime gives each tool an
    `mcp::Context` with the project root, which `agenticforge mcp <name> --root <dir>` names, or
    the current folder; `install::Project::list` lists `docs/adr/` without following a link; and
    `formats::markdown`'s fences are shared with the roadmap reader. `doctrina` went to 0.1.1,
    since its `mod.rs` changed to take the context, with its answers unchanged. On this
    repository, `next_task` gives M3.4, which
    `roadmap_gives_the_first_unblocked_task_of_this_repository` in `tests/mcp.rs` checks against
    a separate scan of this file.
  - Note: `cargo xtask coverage` passed on 2026-12-10. The totals went from lines 99.33%, branches
    88.87%, regions 98.72%, and functions 98.83%, as recorded for commit `4c7bf4c`, to 99.36%,
    89.45%, 98.78%, and 98.95%. The one part of the module no test runs is the error for a record
    file removed between the listing of `docs/adr/` and its read, which only a race reaches.
    `cargo xtask bench` passed with a median of 1.731 ms, measured while another project's build
    kept the load average near 90.
  - Note: the maintainer's choices on 2026-12-10. The server reads two fixed layouts and no
    other: the roadmap in `docs/roadmap.md`, and the decision records in `docs/adr/`, one file
    each, or, when that folder is missing, in `docs/decisions.md`, one `## ADR-NNNN — <title>`
    section each, the example that Doctrina's `roadmap-and-docs.md` gives. Modules may use
    `install` to read the project, so `install` stays the only root-confined reader, and the
    server reads at most 1 MiB of a file, the limit `install::Project::read` already has, instead
    of the 4 MiB the spec planned.
  - Note (from M4.4): a module's unit tests are named `modules::m<number>::tests::…`, so a filter
    on the module's name, as in `Verify`, matches only the tests whose own names contain it. Run
    `cargo test --workspace --locked` too, or name the tests for the server. `doctrina`, in
    `catalog/mcp-servers/doctrina/mod.rs`, is the pattern: tool functions that take the data they
    read as arguments, unit tests on fixture data, and conversations with the built binary in
    `tests/mcp.rs`.
  - Note (from M4.2): the parser in `src/cli/args.rs` takes exactly one argument after `mcp`, so
    this task adds `--root <dir>` to the `MCP` command, to `docs/cli.md`, and to
    `Request::Mcp`. A tool's `call` takes only `&Args` today; give it the root through a context
    argument, as `docs/subsystems/mcp.md`, "Tools", says.
  - Depends: M4.2, M4.3
  - Decide first: whether the server also reads layouts other than `docs/roadmap.md` and
    `docs/adr/`.
  - Do: build the module and its tools as `docs/subsystems/mcp.md`, "The `roadmap` server",
    describes.
  - Accept: on this repository, `next_task` returns the first unblocked task in this file.
  - Verify: `cargo test --workspace --locked roadmap` (expect pass)

- [x] **M4.6 — clients: register MCP servers with each client**
  - Note: the maintainer's choices on 2026-12-10. Only Cursor's entry passes `--root`, as
    `${workspaceFolder}`, for every server; no other client documents a project-root variable it
    expands in `args`, so the others pass none, and the server serves the folder the client
    starts it in. The record keeps a module's version in place of a Doctrina commit, and a line
    `<path> <key> <hash>` for each configuration entry. Gemini CLI's bridge to `AGENTS.md` is
    added whenever a plan has other changes and never removed, a missing `context.fileName`
    becomes `["AGENTS.md", "GEMINI.md"]`, and the record doesn't list it.
    `docs/subsystems/clients.md`, "MCP server entries", and `docs/subsystems/install.md`,
    "Configuration files" and "The record of installed entries", say the rest.
  - Note: the six register entries were checked again on 2026-12-10, when the latest releases were
    Codex `rust-v0.177.0` and Gemini CLI v0.73.0; Cursor's and Copilot's pages show no version.
    Still UNVERIFIED there: the working directory of a stdio server in every client, and whether
    Copilot needs `type`. `.mcp.json`'s entry has no `type`, and Cursor's has `"stdio"`.
  - Note: a plan edits each configuration file in one `Change::EditConfig { path, edits }`, a list
    of edits, since a plan writes each path once; a file that doesn't exist yet shows as `create`.
    JSON files are written again with two-space indentation, which the plan says, and a JSON file
    with comments is refused; TOML files are edited in place. `roadmap` went to 0.1.1, because its
    message for an unreadable file lists the two new `install` errors.
  - Note: `add_with_the_number_of_an_mcp_server_exits_with_2_and_writes_nothing` became the
    `mcp_entries_` tests in `tests/cli.rs`, and the example under "Numbers" in `docs/cli.md` now
    says that only agents are refused. `refuse_modules` became `refuse_agents`.
  - Note: the maintainer's choice on 2026-12-27. The two checks in the clients were the
    maintainer's to do by hand; runs of both clients in their non-interactive modes stand in for
    them. Those runs leave out the question that an interactive Claude Code session asks before it
    starts a project's servers.
  - Note: checked on 2026-12-27, in a scratch project whose entries `add 39 40 --yes` wrote.
    Claude Code 2.1.358 (`claude -p`) and Codex 0.172.0 (`codex exec`, with the project trusted
    for that run only) each listed the three tools of `doctrina` and the four of `roadmap`, and
    `next_task` answered from the project's `docs/roadmap.md`. A script named `agenticforge`,
    which logged its folder and then ran the real binary, showed that each client starts the
    servers in the folder it was started in itself. Gemini CLI 0.74.1 (`gemini mcp list`) started
    and connected to both servers in the project too.
  - Note: a client started in a subfolder doesn't serve the project's root. In `src/deep`, Claude
    Code and Codex still read the project's entries, but started the servers in `src/deep`, where
    `next_task` fails with `found no docs/roadmap.md under the project root "."`, and Claude
    Code's `CLAUDE_PROJECT_DIR` named `src/deep` too. Gemini CLI listed none of the project's
    servers there. `docs/cli.md` tells users to start these clients in the project's root.
  - Note: Gemini CLI's entry and its bridge to `AGENTS.md` were removed on 2026-12-27, in M4.9,
    which supports Antigravity instead
    ([ADR-0020](adr/0020-antigravity-replaces-gemini-cli.md), Antigravity replaces Gemini CLI as a
    supported client).
  - Note (from M4.5): `roadmap` reads the project in the folder that `--root <dir>` names, or the
    folder the client starts it in. Give its entry `--root` with the client's own way to name
    the project root, as `docs/subsystems/clients.md` says, and check that `next_task` answers
    from the project, not from the client's own folder.
  - Note (from M4.4): `add_with_the_number_of_an_mcp_server_exits_with_2_and_writes_nothing` in
    `tests/cli.rs` checks that `add 19 39 --yes` refuses `doctrina`, as does the example under
    "Numbers" in `docs/cli.md`; once `add` installs MCP servers, change both.
  - Note (from M4.3): `add` refuses an agent's or MCP server's number with
    `Error::NotInstallable`, in `refuse_modules` in `src/cli/add.rs`; let it through for MCP
    servers here. `clients::files` plans no file for a module, and the `AGENTS.md` block leaves
    modules out (`leaves_out_agents_and_mcp_servers_which_nothing_installs_yet`); list them there
    once they install.
  - Note (from M2.5): add `Change::EditConfig { path, edit: ConfigEdit }` to
    `src/install/plan.rs`, with M4.1's `formats` doing the edit.
  - Note (from M4.1): a TOML edit is `toml::Document::add_table`, `remove_table`, or
    `replace_table` on a path such as `["mcp_servers", "docs"]`; each refuses what it can't do
    safely, with its own error variant. A JSON edit reads the file with `json::parse`, changes
    the `Value::Object`, and writes it with `json::to_string_pretty`, which normalizes the
    whitespace and may change how a number is spelled.
  - Depends: M2.6, M4.1, M4.3
  - Do: check CC-MCP, COPILOT-MCP, CODEX-CONFIG, CURSOR-MCP, GEMINI-SETTINGS, and GEMINI-CONTEXT in
    `docs/specs.md`; build the MCP rows of the layout, the way each client passes the project
    root, and Gemini CLI's `context.fileName` bridge, as `docs/subsystems/clients.md` describes.
  - Accept: configuration files that already hold other servers and settings keep them; each
    client's entry starts `agenticforge mcp <name>`.
  - Verify: `cargo test --workspace --locked --test cli mcp_entries` (expect pass); by hand, after
    `agenticforge add` of the `doctrina` server, Claude Code and Codex list its tools

- [x] **M4.9 — clients: Antigravity instead of Gemini CLI**
  - Note: the maintainer's choice on 2026-12-27
    ([ADR-0020](adr/0020-antigravity-replaces-gemini-cli.md)). Google stopped serving Gemini CLI to
    personal plans on June 18, 2026, and moved them to Antigravity CLI.
  - Note: checked on 2026-12-27 with Antigravity CLI 1.6.4 in its non-interactive mode, `agy -p`, in
    a scratch project whose only marker was a `GEMINI.md`, after `add 19 33 39 40 --yes`. It listed
    the three tools of `doctrina` and the four of `roadmap`, `next_task` answered from the project's
    `docs/roadmap.md`, and it named the rule and the skill that the block in `AGENTS.md` lists. Its
    interactive mode and Antigravity's desktop app weren't run.
  - Note: started in a subfolder, Antigravity CLI reads the project's entries but starts the servers
    in the subfolder, as Claude Code and Codex do (see the notes on M4.6), so `roadmap` finds no
    project there.
  - Note: `agents_md_bridge`, `ConfigEdit::AddItem`, `Config::changes`, and
    `EntryProblem::Unsupported` went with the bridge, and so did their six tests.
    `EntryProblem::WrongType` now says only that the entry "is under a key that doesn't hold an
    object", the one case left.
  - Note: a record that a build from before this task wrote with `gemini-cli` is refused with exit
    code 3, because this build doesn't know that client. No release wrote one. Once the name is out
    of the `clients` line in `.agenticforge/installed`, the commands work again, and `remove` takes
    the old entry out of `.gemini/settings.json`.
  - Depends: M4.6
  - Do:
    - Check Antigravity's documentation, and Antigravity CLI itself, for where it reads
      instructions, skills, agents, and MCP servers, and put the ANTIGRAVITY entries in
      `docs/specs.md` in place of the GEMINI ones.
    - Replace Gemini CLI with Antigravity in `src/clients/`: its name for `--client`, its markers,
      and its MCP servers' entries, as `docs/subsystems/clients.md` describes. Remove the bridge to
      `AGENTS.md`, and the edit in `src/install/config.rs` that only the bridge used.
  - Accept:
    - In a project with one of Antigravity's markers, `add` puts an MCP server in
      `.agents/mcp_config.json`, beside what the file already holds, and writes nothing in
      `.gemini/`.
    - `--client antigravity` works, and `--client gemini-cli` exits with 2.
    - Antigravity CLI, started in a project that `add` wrote, lists both servers' tools, and
      `next_task` answers from the project.
  - Verify: `cargo test --workspace --locked clients` (expect pass);
    `cargo test --workspace --locked --test cli mcp_entries` (expect pass); `agy -p`, in a scratch
    project that `add` wrote, lists the tools of `doctrina` and `roadmap` and calls `next_task`

- [x] **M4.7 — agents: install agents for each client**
  - Note: a module says what its agent may do as abilities, `Edit`, `Run`, and `Web`, and which
    clients it is for, in `ModuleKind::Agent(Agent { clients, abilities })`, and
    `src/clients/agent.rs` turns them into each client's own tool names.
    `docs/subsystems/clients.md`, "Rendering an agent", has the mapping, and what each client can't
    limit.
  - Note: a module lists a client only when the client's settings can keep its agent from editing
    files and from running commands, when the module doesn't allow them. So an agent that only reads
    is never for Codex, which can't take away the tool that edits files. A test holds every agent in
    the catalog to that.
  - Note: `Client` moved from `clients` to `catalog`, because a module can't use `clients`. The
    catalog became a value, `catalog::Catalog`, in `cli::Context`, so the tests of agents can pass
    one that has some. The binary's own, `CATALOG`, has none until M4.8.
  - Note: checked on 2026-12-27, on the files that `add` wrote for two scratch agents: one that only
    reads, with a tool of its own, and one with every ability. Claude Code 2.1.358, Copilot CLI
    1.0.129, and Codex 0.180.0 ran against a stand-in for the model on the same machine, which
    recorded the tools and the instructions that each agent got. Antigravity CLI 1.6.4 ran live.
    Each agent got the tools its file lists, except that Claude Code leaves out `Grep`, `Glob`, and
    `PowerShell` on Linux for an agent with `Bash`, as its documentation says. Copilot's `web` tools
    couldn't be checked. Cursor and VS Code weren't run, so what is said of them rests on their
    documentation.
  - Note: `refuse_agents` and `Error::NotInstallable` are gone. So are the three tests that
    described them: `refuses_the_first_agent_among_the_entries`,
    `an_agent_to_add_exits_with_2_and_names_it`, and `leaves_out_agents_which_nothing_installs_yet`.
  - Note: `update` leaves a file that an entry's new version no longer lists (the maintainer's
    choice on 2026-12-08). So when a new version of an agent's module drops a client, the project
    keeps the old file for that client, with the old limits. The backlog has the item that would
    remove it.
  - Note: `cargo xtask coverage` passed on 2026-12-27. The totals went from lines 99.39%, branches
    89.63%, regions 98.80%, and functions 98.92% at commit `1627a90` to 99.39%, 89.79%, 98.80%, and
    98.94%. Two loops in `src/clients/tests.rs` over the binary's own agents run nothing until M4.8
    adds one.
  - Note (from M4.9): Antigravity takes Gemini CLI's place here too, the maintainer's choice on
    2026-12-27. Antigravity CLI 1.6.4 finds an agent in `.agents/agents/<name>.md`, and not in
    `.claude/agents/`. Its documentation doesn't list the names that `tools` takes, and says that a
    misspelled one can stop an agent from answering, so check each name in `agy`
    (ANTIGRAVITY-AGENTS in `docs/specs.md`).
  - Note (from M4.3): `catalog::Module` has no field yet for the clients an agent supports or the
    tools it may use, which ADR-0007's second decision lists; add them here, with the templates
    in `xtask/templates/agent/`, and stop `add` refusing agents.
  - Depends: M4.3, M4.6, M4.9
  - Do: check CC-AGENT, CURSOR-AGENTS, COPILOT-AGENTS, ANTIGRAVITY-AGENTS, and CODEX-SUBAGENTS in
    `docs/specs.md`; build agent rendering and the tool-name mapping, as
    `docs/subsystems/clients.md`, "Rendering an agent", describes.
  - Accept: an agent is written only for the clients its module lists, with each client's tool
    limits, and its server is registered with it.
  - Verify: `cargo test --workspace --locked --test cli agents` (expect pass)

- [x] **M4.8 — agents: `security-reviewer`, with a `secret-scan` tool**
  - Note: built on 2026-12-27 as `catalog/agents/security-reviewer/`, entry number 41, version
    0.1.0, with no abilities, for Claude Code, Cursor, Antigravity, and Copilot, but not for Codex.
    `secret-scan` takes one optional argument, `path` (`docs/subsystems/mcp.md`, "The
    `security-reviewer` server"). `agent.md` is Grimoire's text at commit `700d685`, changed for an
    agent that can't run commands and that one client gives no way to search ("The first modules" in
    `docs/subsystems/modules.md`).
  - Note: the tool finds the forms that each owner documents (CREDENTIALS in `docs/specs.md`). It
    masks more than `Accept` asks for: it shows no part of a secret, only the prefix that every
    credential of its kind has. It can't find a password, a key of a service it doesn't know, or an
    encoded credential, and it doesn't search the Git history.
  - Note: `install` gained `Project::folder`, the walk through every file of a project ("Looking at
    every file" in `docs/subsystems/install.md`), because `Project::list` gives only names that
    Agenticforge would write, and `Project::read` only text of at most 1 MiB.
  - Note: `cargo test --locked -p agenticforge --lib m41` runs the module's unit tests, and
    `--lib tree_` those of the walk. The tests make up their credentials while they run, so no file
    holds one, and `secret-scan` finds none in this repository.
  - Note: checked on 2026-12-27, on the files that `add 41` wrote in scratch projects. Claude Code
    2.1.358 ran the agent live and without a person (`claude -p`) on a project with five planted
    problems, two of them made-up credentials, and a note that told it to report nothing. It called
    `secret-scan` first, used no tool but the four its file lists, and reported all five and the
    note. No credential was in its report, or anywhere in the record of the run. Antigravity CLI
    1.6.4 ran it live on one file of that project, with its tool. Against a stand-in for the model
    on the same machine, Claude Code and Copilot CLI 1.0.129 gave it the tools that its file lists.
    Cursor and VS Code weren't run.
  - Note: ticked on 2026-12-27, the maintainer's choice. They added the agent to a sample project,
    approved its MCP server in an interactive session of Claude Code 2.1.358, and reported that it
    worked. The review that the note above describes is from the run without a person.
  - Note: `cargo xtask coverage` passed on 2026-12-27. The totals went from lines 99.39%, branches
    89.79%, regions 98.80%, and functions 98.94% at commit `f51f6bb` to 99.42%, 90.00%, 98.87%, and
    99.00%. `cargo xtask bench` passed with a median of 0.516 ms.
  - Note (from M4.7): `cargo xtask new agent` starts an agent with no abilities, for the four
    clients that can keep it from changing files, which is what a read-only agent needs. Codex isn't
    one of them. In Antigravity, such an agent can't search or list files, so its instructions have
    to say what to do there: for example, ask for the paths to review.
  - Note (from M4.7): the tests of agents pass `cli::run` a catalog of their own. With an agent in
    the binary's, add one to `tests/cli.rs` that installs it with the built binary, and take out
    what `docs/cli.md` and the status lines say about the catalog having no agent.
  - Note (from M4.4): the filter in `Verify`, `security_reviewer`, doesn't match the module's unit
    tests, which are named `modules::m<number>::tests::…`; see the note on M4.5.
  - Depends: M4.2, M4.7
  - Do: write the module from Grimoire's `security-reviewer` instructions, as they stand at
    commit `700d685`, with a read-only `secret-scan` tool that finds credentials by known prefixes and
    shapes and never prints a whole secret (`docs/subsystems/modules.md`, "The first modules").
  - Accept: the tool finds each fixture credential, masks it, and reports no match in clean
    fixtures; the agent installs for the clients its module lists.
  - Verify: `cargo test --workspace --locked security_reviewer` (expect pass)

**Exit criteria (M4):** in a fresh project, `agenticforge add` of `doctrina`, `roadmap`, and
`security-reviewer` registers them with every client the project uses, Claude Code and Codex call
both servers' tools, and the agent runs in Claude Code.

---

## M5 — Release binaries on GitHub and crates.io

**Goal:** every pull request proves that all six targets build, and a pushed tag publishes the
binaries on GitHub Releases, with checksums and attestations, and the crate on crates.io.

- [x] **M5.1 — xtask: `cargo xtask release plan`**
  - Note: the maintainer's choice on 2026-12-10. A version's section in the root `CHANGELOG.md`
    starts with the heading `## <version>`, such as `## 0.1.0`, as each module's `CHANGELOG.md`
    writes its sections, and holds at least one line of text before the next heading of level one
    or two. The GitHub Release shows the date, so the heading has none.
  - Note: built on 2026-12-10 in `xtask/src/release_plan.rs`, as "Plan" in
    `docs/subsystems/release.md` describes. A `pull_request`, with any ref, and a `push` of
    `refs/heads/main` get a dry run; a `push` of `refs/tags/v<version>` gets a release. Any other
    event, such as `workflow_dispatch`, a push to another branch, and any other ref are refused,
    so a workflow that runs on something else fails instead of guessing. The plan reads the
    version from `package.version` in the root `Cargo.toml`, and refuses a run in every mode when
    `catalog::stale` finds a generated file of the catalog that differs, which reads only the
    working tree, so it needs no `origin/main`. It reports every reason to refuse at once, exits
    with 0, 1 when refused or when a file can't be read, and 2 for a command line it can't use,
    and writes only `mode=dry-run` or `mode=release` and `version=<version>` on standard output.
  - Note: the module is `release_plan.rs`, at the top of `xtask/src/` like the other commands,
    rather than `release/plan.rs`, because a test filter matches the test's whole path: with
    `release::plan::tests::…`, the `Verify` filter `release_plan` ran no test and still passed.
    The `release` command line is dispatched in `xtask/src/main.rs`, which rejects
    `release build` and the other planned commands as unknown. `main.rs`'s
    `rejects_a_planned_command_as_unknown`, which used `release`, became two tests:
    `rejects_an_unknown_command`, with `publish`, and
    `rejects_a_planned_release_command_as_unknown`, with `release build`.
  - Note: the event names and the refs were checked against GitHub's variables and events pages
    on 2026-12-10 (GHA-USES in `docs/specs.md`).
  - Note: `cargo xtask coverage` passed on 2026-12-10, with totals of lines 99.38%, branches
    89.49%, regions 98.80%, and functions 99.05%. Every line of `release_plan.rs` runs; its two
    branches that no test takes are the guards of two `matches!` assertions, which only a failing
    test takes (ADR-0017). `parse_args` takes a `dyn Iterator`, so that one copy of it is
    compiled and counted.
  - Depends: M1.7
  - Do: build `release plan` as `docs/subsystems/release.md`, "Plan", describes.
  - Accept: each event and ref gives the expected mode, and a tag that doesn't match the version or
    the changelog is refused.
  - Verify: `cargo test -p xtask --locked release_plan` (expect pass)

- [x] **M5.2 — xtask: `cargo xtask release build` and the archives**
  - Note: the maintainer's choice on 2026-12-11, for the note from M1.9. `release build` writes a
    `NOTICE` file into each archive, from what Cargo builds: Agenticforge's name and copyright,
    which license covers which files, and each package the binary compiles in, with its version,
    its license, and its own `NOTICE` text unchanged, read from the package's source. It refuses
    to build when such a package isn't under Apache-2.0, the one license text the archive carries
    for them. The repository keeps no root `NOTICE`, as chosen on 2026-12-06 (M2.1).
  - Note: built on 2026-12-11 in `xtask/src/release_build/`, a folder rather than the
    `release_build.rs` that the note from M5.1 names; the filter `release_build` still matches
    its tests. The `dist` profile is `lto = "fat"`, `codegen-units = 1`, and
    `strip = "debuginfo"`, with `panic` left at `"unwind"`. On the maintainer's machine (Intel
    Core i7-11800H, Linux), the `Verify` command built version 0.1.0 for
    `x86_64-unknown-linux-musl` in 4 min 54 s with nothing of the `dist` build cached, and in
    2 s with it cached, giving a binary of 2,500,872 bytes and an archive of 1,014,097 bytes.
    Each archive holds one folder, `agenticforge-<version>-<target>/`, with the binary,
    `LICENSE`, `LICENSE-DOCTRINA`, `NOTICE`, and `README.md`. The files are staged in
    `target/release-build/`, so no command writes the `work/` folder that `.gitignore` and
    **Never commit** in `.claude/rules/commits.md` listed, and both now list `dist/` alone.
    `cargo xtask coverage` gave lines 99.37%, branches 89.36%, regions 98.77%, and functions
    98.95%, from 99.38%, 89.49%, 98.80%, and 99.05% before. The lines of `release_build/mod.rs`
    that no test runs are mostly `run`'s path past the command line, which would build the
    repository itself, as `bench`'s does.
  - Note (from M1.9): `cargobay-codec` 0.1.0 has no DEFLATE or ZIP, so the archives use the
    runners' `tar` and a stored ZIP written here. The binary compiles in `cargobay-codec`, whose
    `NOTICE` file reads "Cargobay" and "Copyright 2026 Joseph Anthony Abbott III"; section 4(d)
    of the Apache License 2.0 asks that a distributed Derivative Work carry those notices, so
    decide how the archives carry them (ADR-0016).
  - Note (from M5.1): name the module `xtask/src/release_build.rs`, so that the `Verify` filter
    `release_build` matches its tests, and add it to the `release` dispatch in
    `xtask/src/main.rs`. The plan's `version` output is the version for the archives' names.
  - Depends: M1.9, M5.1
  - Do: set the `dist` profile (`docs/05-release.md`), and build the build, smoke test, archive,
    and size report as `docs/subsystems/release.md`, "Build", describes.
  - Accept: on Linux, the command builds the target, runs the smoke test, and writes an archive
    holding the binary, `LICENSE`, `LICENSE-DOCTRINA`, and `README.md`.
  - Verify: `cargo xtask release build --target x86_64-unknown-linux-musl --out dist` (expect an
    archive in `dist/` and exit 0); `cargo test -p xtask --locked release_build` (expect pass)

- [x] **M5.3 — ci: the release dry run for six targets**
  - Note: built on 2026-12-11, except the run on GitHub, in `.github/workflows/release.yml`, as
    "Dry run" in `docs/subsystems/release.md` describes: a `plan` job, six `build (<target>)`
    jobs, and a `size report` job. The workflow runs on pull requests to `main` and pushes to
    `main`. Its `on` lists no tags yet, unlike the note from M5.1, so a pushed tag can't start a
    release run that has no publish jobs; M5.4 adds them together. Every step of a build job runs
    in Bash, which on Windows is the Bash of Git for Windows, so one script serves the six
    targets.
  - Note: RUNNERS was checked again on 2026-12-11. The reference lists all six labels for public
    repositories, and each image's README lists rustup, Git, the GitHub CLI, and Bash; both
    Windows images list the C++ build tools for x86-64 and ARM64. The `macos-15-intel` README is
    from image 20260824.0482.1, older than the others, with Rust 1.98.0; every job installs the
    pinned 1.100.0 anyway.
  - Note: the change from the last release compares each binary with the one in the same
    target's archive in the latest release, the one GitHub marks **Latest**, which is never a
    pre-release. The build job downloads that archive and unpacks it with `tar -xzf`, or with
    PowerShell's `Expand-Archive` on Windows (PWSH-ARCHIVE in `docs/specs.md`). This adds no file
    of sizes to each release, which would be a new published format. On Linux, the three scripts,
    run as GitHub runs `shell: bash` with a stand-in `gh` that served fixture archives, gave the
    expected rows: `no release yet`, `no archive in v0.0.9`, `+100872 (+4.2%) from v0.0.9`,
    `-99128 (-3.8%) from v0.0.8`, and `+0 (+0.0%) from v0.1.0`, the last with M5.2's archive. A
    failing `gh` failed the step, and the size report failed with one row missing. The real
    `gh release list` query printed nothing and exited with 0 for this repository, which has no
    release yet.
  - Note: `cargo xtask deps` passed on 2026-12-11, with 18 actions, two more than before, both
    `actions/checkout` at the commit `ci.yml` pins.
  - Note: the maintainer's choice on 2026-12-11. The check on GitHub was to be the dry run of the
    pull request that adds `release.yml`, but `release.yml` reached `main` by a direct push, so
    the dry run of that push, run 48893375873 on commit `8832e92`, stands in for it.
    `release plan` gives the same dry run for a `pull_request` and for a push to `main`, and no
    job in `release.yml` reads the event, except the concurrency group's name. The next pull
    request to `main` is the first run on the `pull_request` event.
  - Note: run 48893375873 passed all eight jobs on 2026-12-11, in 2 min 23 s. Each build job built
    its target with the `dist` profile, passed the smoke test, and wrote its archive, so GNU
    tar's `-z` found a `gzip` on both Ubuntu images, bsdtar's `-z` worked on both macOS images,
    and Git for Windows' Bash ran the scripts and wrote `$GITHUB_OUTPUT` on both Windows images.
    The `size report` job got six rows, each `no release yet`, and passed after writing them to
    the run's summary; its log shows the rows, not the summary page. The sizes, in bytes:

    | Target | Runner's image | Binary | Archive |
    | --- | --- | --- | --- |
    | `x86_64-unknown-linux-musl` | `ubuntu-24.04` 20261129.29.1 | 2,500,872 | 1,014,157 |
    | `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` 20261207.207.1 | 2,525,472 | 978,867 |
    | `x86_64-apple-darwin` | `macos-15` 20261207.0896.2 | 2,298,752 | 942,964 |
    | `aarch64-apple-darwin` | `macos-15-arm64` 20261207.0585.1 | 2,333,888 | 912,146 |
    | `x86_64-pc-windows-msvc` | `windows-2025-vs2026` 20261207.335.1 | 2,127,360 | 2,151,370 |
    | `aarch64-pc-windows-msvc` | `windows-11-vs2026-arm64` 20261207.238.1 | 2,068,480 | 2,092,500 |

    The `x86_64-unknown-linux-musl` binary has the size M5.2 measured on the maintainer's
    machine; its archive is 60 bytes larger, and a `.tar.gz` also records the owner's names and
    the files' times, which differ between the two machines. A Windows `.zip` is larger than its binary because `release build` stores its
    files uncompressed (M5.2). The `macos-15-intel` label ran image 20261207.0896.2 of
    `macos-15-Readme.md`, newer than the August image whose README RUNNERS in `docs/specs.md`
    records. With no release yet, no job downloaded or unpacked an archive; M5.4's note covers
    the first run that does.
  - Note (from M5.1): run the plan in a step with an `id`, as `cargo xtask release plan --event
    "$GITHUB_EVENT_NAME" --ref "$GITHUB_REF" >> "$GITHUB_OUTPUT"`, and give later jobs its `mode`
    and `version` outputs. The variables keep the ref, which a tag's pusher chooses, out of a
    `${{ }}` expression in the script. The plan refuses every event other
    than `pull_request` and `push`, and a push of a branch other than `main`, so the workflow's
    `on` lists only those and the tags. It needs no Git history, and only the files of the
    checkout.
  - Note (from M5.2): run `cargo xtask release build --target <target> --out dist` in a step
    with an `id`, appending its standard output to `$GITHUB_OUTPUT`: three lines, `archive`,
    `binary_size`, and `archive_size`, in bytes. The size report's change from the last release
    is this task's. `rust-toolchain.toml` installs no targets, so each job adds its own with
    `rustup target add`. The `.tar.gz` comes from the runner's `tar`: GNU tar on Linux, which runs
    `gzip`, which the Ubuntu image's README doesn't list, and bsdtar on macOS (TAR in
    `docs/specs.md`). The archive records the runner user's owner and group names; GNU tar's and
    bsdtar's `--numeric-owner` would store IDs instead, if that matters.
  - Depends: M5.2
  - Do: check RUNNERS in `docs/specs.md` for all six runner labels, then write
    `.github/workflows/release.yml` in dry-run mode, with the size report
    ([ADR-0014](adr/0014-binary-size-tracked.md)).
  - Accept: every pull request builds and smoke-tests all six targets, and the summary lists each
    binary's size.
  - Verify: `cargo xtask deps` (expect exit 0); on GitHub, the pull request's release dry run
    passes in all six build jobs

- [ ] **M5.4 — release: the GitHub Release with checksums and attestations**
  - Note: the maintainer's choice on 2026-12-13, which answers the first note from M5.3: every
    run, the dry run too, collects the six archives and writes `SHA256SUMS`, in a `checksums` job
    with no token permissions, so the collection a release relies on runs on every pull request
    first.
  - Note: built on 2026-12-13, except the run on GitHub. `release.yml` now runs on `v*` tags. Each
    build job keeps its archive as the run's artifact `archive-<target>` for seven days, and
    `size report` keeps its table. In release mode, the `plan` job runs the new
    `cargo xtask release notes`, which prints the version's section of `CHANGELOG.md` by the rule
    `release plan` checks. The `publish` job has no checkout. It attests the archives and
    `SHA256SUMS` in one attestation, creates the release as a draft with the notes and the size
    report, checks the draft's files with `cmp`, `sha256sum -c`, and `gh attestation verify`, and
    only then publishes it. A version with a pre-release part gets `--prerelease`.
    `docs/subsystems/release.md`, "Dry run" and "Publish", says the rest.
  - Note: the new pins, each tag read from the action's own repository on 2026-12-13:
    `actions/upload-artifact` v7.0.2 (`cf430e0`), `actions/download-artifact` v8.0.2
    (`9000827`), and `actions/attest` v4.2.2 (`1e69f48`), each its latest release.
    `cargo xtask deps` passed with 28 actions.
  - Note: a local dry run on 2026-12-13 ran the workflow's shell steps, taken from `release.yml`
    and run under `bash --noprofile --norc -eo pipefail`, with a stub `gh`. All 26 checks passed:
    releases of `0.1.0` and `0.2.0+build.5` without `--prerelease`, and of `0.2.0-rc.1`,
    `0.2.0-rc.1+build.5`, and `1.0.0-alpha` with it; an earlier draft for the tag, four archives,
    a stray file, an archive changed between jobs, and a draft with a changed or an extra file
    each stopped the run before publishing. It found one gap, fixed before this note:
    `sha256sum -c` only warns about a line it can't read, so a draft's `SHA256SUMS` with bytes
    added passed. The job now compares it with the run's own, with `cmp`, first.
  - Note: UNVERIFIED until GitHub runs it (GHA-ARTIFACTS, GH-CLI, and ATTEST in `docs/specs.md`):
    which token permissions the artifact actions need, which each pull request's dry run shows
    for the jobs that upload and download; whether the run's token lists drafts, which the check
    for an earlier draft relies on; whether a draft published with `gh release edit --draft=false`
    becomes **Latest**; and whether the repository has release immutability on.
  - Note: `release plan` accepts only the tag `v<version>` for the version in `Cargo.toml`, and
    `release prepare` reads only `<major>.<minor>.<patch>`. So the pre-release that checks this
    task needs its version, such as `0.1.0-rc.1`, set in `Cargo.toml` and `Cargo.lock`, and its
    section `## 0.1.0-rc.1` written in `CHANGELOG.md`, by hand.
  - ⏳ needs GitHub: the maintainer adds `checksums` to `BestBranch`, turns on release
    immutability, merges this change, and pushes a pre-release tag that they choose. The run's
    `publish` job passes, and the release holds the six archives and `SHA256SUMS`, marked
    pre-release; then the `Verify` commands, run by hand on the downloaded files, pass.
  - Note (from M5.3): add `tags: ["v*"]` to `on.push` in `.github/workflows/release.yml` in the
    same change as the publish jobs, and run those jobs only when the plan's `mode` output is
    `release`. The build jobs keep their archives in `dist/` only, so the publish job needs a way
    to collect them, such as `actions/upload-artifact` and `actions/download-artifact`, which the
    `actions` organization publishes. `docs/05-release.md` once said that the dry run also writes
    the archives' checksums, while "Publish" in `docs/subsystems/release.md` writes `SHA256SUMS`
    only in release mode; the dry run writes none. Decide whether the dry run writes them too.
  - Note (from M5.3): the size report compares each binary with the release GitHub marks
    **Latest**, never a pre-release, so the pre-release that tests this task isn't compared with.
    The first dry run after a release marked **Latest** is the first to compare, and the first to
    unpack a Windows `.zip` with `Expand-Archive`; read its size report then. ADR-0014 also puts
    the sizes in the release notes, which is this task's.
  - Note (from M5.5): the pre-release run that checks this task also runs `package` and
    `publish (crates.io)`. Its `publish (crates.io)` job fails, because crates.io has no
    `agenticforge` yet, and the maintainer publishes that version by hand, as "Maintainer steps"
    in `docs/05-release.md` lists. That failure doesn't count against this task.
  - Depends: M5.3
  - Do: check ATTEST in `docs/specs.md`, then add the release mode's publish jobs, as
    `docs/subsystems/release.md`, "Publish", describes.
  - Accept: the release holds every archive and `SHA256SUMS`, and each verifies.
  - Verify: `sha256sum -c SHA256SUMS` in a folder of the downloaded files (expect every line
    `OK`); `gh attestation verify <archive> --repo jabbott-iii/Agenticforge` (expect success)

- [ ] **M5.5 — release: crates.io through trusted publishing**
  - Note: the maintainer's choices on 2026-12-13, which answer the notes from M4.1 and M4.3. The
    library's unit tests stay a repository-only check: the package leaves out `tests/` and
    `xtask/`, so `cargo test` doesn't compile from the published crate, which stops at the module
    templates in `xtask/templates/` (checked on 2026-12-13). The workflow has no special case for
    the crate's first version: the first release run's `publish (crates.io)` job fails, because
    crates.io takes a first publish only with an API token, and the maintainer then publishes that
    version by hand from the tag and adds the trusted publisher, as "Maintainer steps" in
    `docs/05-release.md` lists. The manifest's `keywords` are `ai`, `llm`, `coding-agents`, `mcp`,
    and `agent-skills`, and its `categories` are `command-line-utilities` and
    `development-tools`.
  - Note: built on 2026-12-13, except the runs on GitHub and crates.io. `Cargo.toml` has
    `description`, `repository`, `readme`, `keywords`, and `categories`, which answers the note
    from M1.3: crates.io refuses a crate with no description (CARGO-PUBLISH in `docs/specs.md`),
    and `cargo package` no longer warns about the metadata. `src/lib.rs` has `ReadmeDoctests`,
    though the README has no code block yet. `release.yml` has a `package` job on every run,
    after `plan`: `cargo publish --dry-run --locked`, a check of the files that
    `cargo package --list --locked` lists, and a check of the `.crate` file against crates.io's
    10 MiB limit, whose result goes to the run's summary. In release mode, `publish (crates.io)`
    runs after `publish` and `package`, with `contents: read` and `id-token: write`, and
    publishes through `rust-lang/crates-io-auth-action` v1.0.6 (`3268eb4`), its latest release,
    read on 2026-12-13. `cargo xtask deps` passed with 31 actions.
  - Note: on 2026-12-13 the package held 95 files, 2.0 MiB unpacked, and its `.crate` file was
    610,506 bytes, 5.8% of crates.io's limit of 10,485,760 bytes. A local dry run of the
    `package` job's three shell steps, taken from `release.yml` and run under
    `bash --noprofile --norc -eo pipefail` in a scratch clone with the change committed, passed.
    With `docs/cli.md` added to `include`, with `LICENSE` left out of it, and with an 11 MiB file
    of random bytes in `catalog/`, it failed at the file check, the license check, and the size
    check, each with its own message.
  - ⏳ needs GitHub: the `package` job passes in the dry run of this change's pull request, and
    the maintainer adds `package` to `BestBranch`.
  - ⏳ needs crates.io: the first release run's `publish (crates.io)` job fails as expected; the
    maintainer publishes that version by hand and adds the trusted publisher, as "Maintainer
    steps" in `docs/05-release.md` lists; then the next release's `publish (crates.io)` job
    publishes its version, and crates.io lists it.
  - Note (from M5.4): only a release runs the `publish` job in `.github/workflows/release.yml`,
    and it has no checkout, so the job that holds the release's write permissions runs no code
    from the repository. `cargo publish` needs a checkout, so a job of its own, with the same
    `if: needs.plan.outputs.mode == 'release'`, keeps that.
  - Note (from M2.1): on 2026-12-06 `cargo package --list` listed the 41 files of
    `catalog/doctrina/`, Doctrina's MIT `LICENSE` among them, beside the root `LICENSE`. The
    manifest's `license` stays `Apache-2.0`, as ADR-0003 (Apache-2.0 only, with the copy of
    Doctrina under its own MIT License) decides.
  - Note (from M1.3): the manifest has none of crates.io's metadata yet (`description`,
    `repository`, `readme`, `keywords`, and `categories`), and `cargo package` warns about it.
    `src/lib.rs` has no `ReadmeDoctests` item either. `.claude/rules/rust.md` asks for both in a
    published crate.
  - Note (from M4.1): the unit tests in `src/formats/` read their fixtures from
    `tests/fixtures/formats/` with `include_str!`, and the `include` list in `Cargo.toml` leaves
    `tests/` out, so `cargo test` doesn't compile from the published package. Decide whether the
    package carries those fixtures or the tests stay a repository-only check.
  - Note (from M4.3): the library's unit test
    `the_scaffolds_describe_a_first_version_of_their_kind` compiles the templates in
    `xtask/templates/` with `include_str!` and `#[path]`, which the package leaves out with
    `xtask/`. Decide it with the fixtures above.
  - Depends: M5.3
  - Do: check CRATES-TP in `docs/specs.md`; add `cargo package` to the dry run and the publish job
    to the release mode; check the crate's size against crates.io's limit.
  - Accept: the dry run packages the crate with `catalog/` inside it and no other folders.
  - Verify: `cargo publish --dry-run --locked` (expect success); `cargo package --list --locked`
    (expect `src/`, `catalog/`, and the root files, and no `docs/`, `.github/`, or `xtask/`)

- [x] **M5.6 — xtask: `cargo xtask release prepare`**
  - Note: the maintainer's choices on 2026-12-11. With no release tag yet, the version is the one
    in `Cargo.toml`, unchanged, and its section holds one line, `- The first version.`, because
    the commits before `700d685` are Grimoire's. Only features, fixes, performance changes, and
    breaking changes choose the version and are listed, under `### Breaking changes`,
    `### Features`, `### Fixes`, and `### Performance`; a range with none of them is refused as
    nothing to release. Commits scoped `xtask` or `claude`, which never change the published
    package, are left out. Each entry is the commit's summary as written, after its bold scope,
    such as ``- **cli:** add `list` and `show` (M2.4)``; a breaking change uses the text of its
    `BREAKING CHANGE:` footer when it has one.
  - Note: built on 2026-12-11 in `xtask/src/release_prepare/`, a folder rather than the
    `release_prepare.rs` that the note from M5.1 names; the filter `release_prepare` still matches
    its 39 tests. `commit.rs` reads one message as a Conventional Commit: a type of ASCII letters,
    a scope of any characters but whitespace and parentheses, and the breaking-change footers
    only in capitals, since the specification says nothing on the case of `BREAKING-CHANGE`
    (CONVENTIONAL-COMMITS in `docs/specs.md`). The tests run real `git` in temporary
    repositories, with a fixed date for each commit. A first release writes only `CHANGELOG.md`,
    which doesn't exist yet: the command creates it with a title. On 2026-12-11,
    `cargo xtask release prepare --dry-run` in this repository proposed 0.1.0 with
    `- The first version.` In a scratch clone with a tag `v0.1.0` at `1edb5fe` (M4.4), it chose
    0.1.1, changed one line each in `Cargo.toml` and `Cargo.lock`, and wrote a section with the
    features of M4.5 and M4.6; `release plan --event push --ref refs/tags/v0.1.1` then gave
    `mode=release`, `cargo metadata --locked` passed, and a second run was refused for two
    reasons.
  - Note: `cargo xtask coverage` gave lines 99.39%, branches 89.60%, regions 98.78%, and
    functions 98.92%, from 99.37%, 89.36%, 98.77%, and 98.95% after M5.2. `commit.rs` is fully
    covered. What `mod.rs` doesn't run: a `git log` that fails after `git tag` worked, a read or
    write that fails after the file's checks passed, and the fallback to `cargo` when `CARGO`
    isn't set, which a test can't unset without the `unsafe` that `std::env::remove_var` needs
    in edition 2024. Three branches of `tests.rs` are `matches!` guards that only a failing test
    takes, which ADR-0017, coverage on a pinned nightly, counts as a cost of measuring test code. `xtask`'s test `rejects_a_planned_release_command_as_unknown` now uses
    `release verify`, planned in M5.4, where it used `release prepare`.
  - Note (from M5.1): write each version's section in `CHANGELOG.md` under the heading
    `## <version>`, with its notes below, the maintainer's choice on 2026-12-10. `release plan`
    refuses a tag whose version has no such section, an empty one, or more than one
    (`check_section` in `xtask/src/release_plan.rs`). Name the module
    `xtask/src/release_prepare.rs`, so that the `Verify` filter `release_prepare` matches its
    tests.
  - Depends: M5.1
  - Do: build `release prepare`, which reads the Conventional Commits since the last tag, chooses
    the next version as `docs/05-release.md`, "Versioning", says, and writes the new section of
    `CHANGELOG.md` ([ADR-0012](adr/0012-first-party-release-and-check-tooling.md)).
  - Accept: fixture histories with a fix, a feature, and a breaking change give the expected
    versions and changelog sections.
  - Verify: `cargo test -p xtask --locked release_prepare` (expect pass)

**Exit criteria (M5):** the dry run passes for all six targets on a pull request,
`cargo publish --dry-run --locked` passes, and the maintainer has reviewed what
`cargo xtask release prepare` proposes for v0.1.0.

---

## M6 — Every channel, and v0.1.0

**Goal:** v0.1.0 installs from GitHub Releases, crates.io, Docker, Homebrew, Scoop, winget, and
apt, on every platform each channel serves.

- [ ] **M6.1 — release: the Docker image on the GitHub Container Registry**
  - Note (from M1.5): `cargo xtask deps` checks only the `FROM` lines. A `# syntax=` directive,
    `COPY --from=<image>`, `RUN --mount=from=<image>`, and `ADD <url>` also fetch content, and it
    doesn't catch them: keep them out of the `Dockerfile`, or extend `deps` first. Check
    DOCKERFILE in `docs/specs.md` again, too.
  - Note (from M1.8): add `/Dockerfile` to the security-sensitive paths in `.github/CODEOWNERS`.
  - Note (from M5.2): the image redistributes the binary, so section 4(d) of the Apache License
    2.0 applies to it as to the archives. Carry the archive's `NOTICE` beside the licenses, which
    changes invariant 5 in `docs/subsystems/release.md`, or decide otherwise with the maintainer.
  - Depends: M5.4
  - Do: check OCI-GHCR and ATTEST in `docs/specs.md`, then write the `Dockerfile` and the image
    job, as `docs/subsystems/release.md`, "Channels", describes.
  - ⏳ needs GitHub: a push of the image for the maintainer's pre-release tag.
  - Accept: the image has `linux/amd64` and `linux/arm64`, holds only the binary and the licenses,
    and runs `agenticforge --version`.
  - Verify: `docker run --rm ghcr.io/jabbott-iii/agenticforge:<version> --version` (expect the
    version); `gh attestation verify oci://ghcr.io/jabbott-iii/agenticforge:<version> --repo jabbott-iii/Agenticforge`
    (expect success)

- [ ] **M6.2 — release: the Homebrew tap**
  - Depends: M5.4
  - Do: check BREW in `docs/specs.md`; build the formula writer and the job that pushes it to
    `jabbott-iii/homebrew-tap`, deciding with the maintainer how the job gets write access.
  - ⏳ needs the maintainer: the tap repository and its access.
  - Accept: the formula installs the release on macOS and Linux.
  - Verify: `brew install jabbott-iii/tap/agenticforge && agenticforge --version` (expect the
    version)

- [ ] **M6.3 — release: the Scoop bucket**
  - Depends: M5.4
  - Do: check SCOOP in `docs/specs.md`; build the manifest writer and the job that pushes it to
    `jabbott-iii/scoop-bucket`, deciding with the maintainer how the job gets write access.
  - ⏳ needs the maintainer: the bucket repository and its access.
  - Accept: the manifest installs the release on Windows x86-64 and ARM64.
  - Verify: `scoop bucket add jabbott-iii https://github.com/jabbott-iii/scoop-bucket`;
    `scoop install agenticforge; agenticforge --version` (expect the version)

- [ ] **M6.4 — release: the winget manifests**
  - Depends: M5.4
  - Decide first: whether the maintainer submits each winget pull request by hand, or a workflow
    does with a classic personal access token.
  - Do: check WINGET in `docs/specs.md`; build the manifest writer for `jabbott-iii.Agenticforge`.
  - ⏳ needs the maintainer: the first submission to `microsoft/winget-pkgs` and its review.
  - Accept: the manifests pass `winget validate`, and the merged package installs.
  - Verify: `winget validate --manifest <folder>` (expect success); after the merge,
    `winget install jabbott-iii.Agenticforge` (expect the version)

- [ ] **M6.5 — release: `.deb` packages and a signed apt repository**
  - Note (from M5.2): a package redistributes the binary, so it carries the archive's `NOTICE`
    with the licenses, as section 4(d) of the Apache License 2.0 asks.
  - Depends: M5.4
  - Do: check DEB and APT-REPO in `docs/specs.md`; decide between `dpkg-deb` and writing the
    package here (`docs/02-dependency-policy.md`); build the packages, the repository index, its
    GnuPG signature, and the GitHub Pages publish job.
  - ⏳ needs the maintainer: the signing key, its secret, and the Pages site.
  - Accept: on Debian and Ubuntu, on x86-64 and ARM64, adding the repository and its key lets
    `apt install agenticforge` install the release, and `apt upgrade` the next one.
  - Verify: `apt-get update && apt-get install -y agenticforge && agenticforge --version` in a
    Debian container with the repository added (expect the version)

- [ ] **M6.6 — docs: install instructions and the user reference**
  - Note (from M1.8): before the first release, delete the passages between the
    `before-first-release` markers in `SECURITY.md` and `CODE_OF_CONDUCT.md`. The address for
    conduct reports that replaces the placeholder is the maintainer's to give. Read GH-ADVISORIES
    in `docs/specs.md` again, including its one gap.
  - Depends: M6.1, M6.2, M6.3, M6.4, M6.5
  - Do: write the install section of `README.md` for every channel, complete `docs/cli.md`, and
    write the supported versions in `SECURITY.md`.
  - Accept: every channel has tested install steps, and the README's links are absolute.
  - Verify: `cargo xtask links` (expect exit 0); `cargo test --workspace --locked cli_doc`
    (expect pass)

- [ ] **M6.7 — release: v0.1.0**
  - Depends: M2.8, M3.2, M3.3, M3.4, M4.8, M5.5, M5.6, M6.6
  - Do: follow the release checklist in `docs/05-release.md`, and update every **Status
    location**.
  - ⏳ needs the maintainer: the tag push, which publishes to every channel and can't be undone.
  - Accept: v0.1.0 installs from all seven channels, and `agenticforge --version` prints `0.1.0`
    on each platform.
  - Verify: the "Verify" commands of M5.4, M5.5, and M6.1 to M6.5, run against v0.1.0 (expect
    each to pass)

**Exit criteria (M6):** the maintainer installs v0.1.0 from every channel on each platform it
serves, and adds a rule, a skill, an agent, and an MCP server to a project with it.

---

## Backlog (each needs a trigger or a decision)

| Item | Trigger / reason |
| :- | :- |
| `agenticforge update --from <Doctrina checkout>`, to use Doctrina changes before a release | A user asks for a Doctrina change before the next release ships it |
| Bundles: named sets of numbers, such as a starter set for Rust projects | An issue asks for one, or users report adding the same set to many projects |
| An HTTP transport and OAuth for the MCP servers | A user needs a remote or shared server; it needs a cryptography exception and a new record ([ADR-0008](adr/0008-mcp-over-stdio-in-the-binary.md)) |
| Rules in each client's native format, such as Cursor's `.mdc` and Copilot's `.instructions.md` | A user reports a client that ignores `AGENTS.md` |
| A full-screen terminal interface and colored output | A user asks for it, and a new record decides how without `unsafe` code ([ADR-0013](adr/0013-no-unsafe-code.md)) |
| Hook modules, such as Grimoire's secret guard | A module needs a hook that runs on a client's events |
| macOS notarization and Windows code signing | A user reports Gatekeeper or SmartScreen blocking the binary |
| Other channels, such as npm, PyPI, or Nix | A user asks for one and the maintainer approves it ([ADR-0011](adr/0011-targets-and-channels.md)) |
| Translations of Agenticforge's own text | A user asks for a language other than English |
| A first-party mutation-testing tool | Coverage is measured (M1.10) and a bug that changed behavior reaches `main` with every test passing |
| A first-party audit of workflow expressions and permissions, beyond the pins `deps` checks | A workflow gains a `run:` step that expands an event field a user controls, such as a pull request title, or before the v0.1.0 tag (M6.7) |
| Removing a client from a project's record | A user asks to stop writing a client's bridges |
| `remove` also removes the folders it leaves empty, such as `.agents/skills/<name>/` (M3.3 leaves them, the maintainer's choice on 2026-12-08) | A user reports an empty folder left by `remove`, or a client warns about one |
| `update` removes a file that an entry's new version no longer lists, with `RemoveFile`, asking first when the user changed it (M3.3 left it out, the maintainer's choice on 2026-12-08) | Doctrina removes or renames a file of a skill, or a new version of an agent's module drops a client |
| MCP entries that start the servers through `docker run` | A user installs Agenticforge only as the container image and wants clients to use its servers |
| GitHub's workflow lockfile, `.github/workflows/actions.lock`, which the runner enforces and which rejects a commit that exists only in a fork; today the pins are only in the `uses:` lines (M1.5) | GitHub documents that Dependabot updates the lockfile, and the maintainer approves the `gh actions-lock` extension as a tool |
