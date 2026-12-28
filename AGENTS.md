# Agenticforge: conventions for contributors and coding agents

Agenticforge will be a Rust command-line tool (CLI), `agenticforge`, that lists the rules and skills
of [Doctrina](https://github.com/jabbott-iii/Doctrina) under numbers that never change, and copies
the ones a user types into the project in the current folder. It will also install agents and MCP
servers, which it carries as modules, into a project. MCP is the Model Context Protocol, which AI
coding agents use to call tools that another program provides.

Most of Agenticforge's features aren't built yet. Agenticforge replaces Grimoire, the project this
repository held before ([ADR-0001](docs/adr/0001-agenticforge-replaces-grimoire.md)). Task M1.1
removed Grimoire's code and files, which remain readable in Git history.

- [`docs/00-overview.md`](docs/00-overview.md) to [`docs/05-release.md`](docs/05-release.md) are
  the core documents: the overview, the architecture, the dependency policy, the platforms,
  quality, and releasing. Read them in order.
- [`docs/roadmap.md`](docs/roadmap.md) has the milestones, their tasks, and the backlog. It is the
  only place that reports what is built.
- [`docs/subsystems/`](docs/subsystems/) has a spec for each part of the system. Read the spec of
  the part you change.
- [`docs/adr/`](docs/adr/) has the decisions, as architecture decision records (ADRs) that also
  give the reasons. Numbering restarted at ADR-0001 for Agenticforge.
- [`docs/specs.md`](docs/specs.md) has the external specifications (specs) that Agenticforge
  relies on, such as each client's file locations, MCP, and each release channel's format, as
  verified at their sources.

## Working rules

- **Verify formats before implementing them.** The agent ecosystem's formats change monthly.
  Before you implement or change code against any external format, re-read the primary source and
  update its entry in `docs/specs.md`: version, URL, date checked. Never fill gaps from memory;
  mark what you couldn't verify as UNVERIFIED.
- **Use no third-party code.** Everything comes from the Rust toolchain, the platforms, or the
  maintainer's own accounts, as `.claude/rules/dependencies.md` defines them
  ([ADR-0002](docs/adr/0002-no-third-party-code.md)). That covers crates, CI actions, test tools,
  and base images. Ask before anything else, and expect the answer to be no.
- **Write no `unsafe` code.** `unsafe_code = "forbid"` covers every crate
  ([ADR-0013](docs/adr/0013-no-unsafe-code.md)); an exception needs a new record first.
- **Report only what you ran.** Never claim a command, test, build, or scan passed unless you ran
  it and saw the result. Say which checks you did not run.
- **Leave Git and publishing to the maintainer.** Don't commit, push, tag, release, publish, or
  create repositories, environments, or secrets unless the maintainer explicitly asks in this
  session. Propose a Conventional Commits message instead.
- **Never handle credentials.** Don't hard-code or log credentials, tokens, or keys. Secrets appear
  only as environment-variable *names*.
- **Never weaken checks.** Don't weaken lints, tests, type checks, or security controls to get
  something passing. Fix the cause.
- **Keep changes small.** Prefer the smallest complete change. Write an ADR in `docs/adr/` for
  significant or hard-to-reverse decisions.

## Rules and skills adopted from Doctrina

[Doctrina](https://github.com/jabbott-iii/Doctrina) is the maintainer's library of portable rules
and skills for coding agents. Agenticforge uses it in two separate ways: this repository follows
some of its rules and skills while it is built, and the finished CLI will offer all of them to
users from the copy in `catalog/doctrina/`, which `cargo xtask sync-doctrina` writes (task M2.1).

Claude Code and Codex share seven rules in `.claude/rules/`: `writing.md`, `commits.md`,
`rust.md`, `testing.md`, `roadmap-and-docs.md`, `dependencies.md`, and `pair-programming.md`.
The last one says how to work with the maintainer on a change: say the plan first, ask before the
decisions that are theirs, and review your own diff before you report. Each rule's **Project
details** section holds Agenticforge's values. All 13 of Doctrina's skills are in
`.claude/skills/`, with a copy for Codex in `.agents/skills/`.

- **Read the shared rules before starting work.** Claude Code loads the rules by scope. In Codex
  or another agent, read every Markdown file in the repository's `.claude/rules/` directory before
  planning, editing, or running project checks. Follow rules without `paths` front matter
  throughout the task. Follow rules with `paths` when work touches a matching file, including files
  added to the task later.
- **Use the shared rule paths in Codex skills.** Read, edit, and link to the adopted Markdown rules
  in `.claude/rules/`. Codex uses `.codex/` for project configuration and `.codex/rules/` for
  command approval policies.
- **This file and the ADRs win** where a rule's general text says otherwise, for example on the
  shape of a decision record, which follows the **Decision log** in `roadmap-and-docs.md`.
- **Claude Code offers the skills as slash commands**, such as `/next-task` and `/fix-doc-drift`.
  Each one sets `disable-model-invocation: true`, so it starts only when someone types it.
  `build-course` relies on Doctrina's `teaching-materials.md`, which this repository hasn't
  adopted.
- **Keep the copies in step with Doctrina.** Change a rule's general text or a skill in Doctrina
  first, then copy it here. Change only **Project details** here. The copies match Doctrina's
  `main` at commit `1f21b08`, checked on 2026-12-06. The `Verify` line of task M1.2 in
  `docs/roadmap.md` has the two commands that compare them, with Doctrina checked out at
  `../Doctrina`.

## Repository layout

| Path | What | State |
| --- | --- | --- |
| `docs/` | The planning and design documents ([ADR-0015](docs/adr/0015-roadmap-and-docs-document-set.md)): the core documents `00-overview.md` to `05-release.md`, in reading order; `roadmap.md`; one spec for each part in `subsystems/`; the records in `adr/`; and the register of external formats, `specs.md` | Written |
| `docs/cli.md` | The user reference: commands, flags, exit codes, and output. The tests in `tests/cli_doc.rs` fail when it and the code disagree | Written, M2.3 |
| `.claude/rules/`, `.claude/skills/`, `.agents/skills/` | The rules and skills adopted from Doctrina for work on this repository (see above). They aren't part of the catalog | Present |
| `rust-toolchain.toml`, `clippy.toml`, `.cargo/config.toml` | The pinned toolchain, clippy's settings, and the `cargo xtask` alias, kept for the new package | Present |
| `Cargo.toml`, `Cargo.lock`, `src/` | The workspace and the one published package, `agenticforge`: a library and the binary ([ADR-0009](docs/adr/0009-one-published-package.md)) | Present, with the `catalog`, `cli`, `clients`, `formats`, `install`, and `mcp` modules |
| `src/formats/` | JSON and TOML readers and writers, wrapping the maintainer's `cargobay-codec` crate ([ADR-0016](docs/adr/0016-cargobay-codec-for-json-and-toml.md)), and the sections of a Markdown rule. The YAML front matter subset is read in `xtask` only, by `xtask/src/front_matter.rs` | Present: JSON and TOML, which `xtask` also uses (M4.1), the compact JSON writer for MCP messages (M4.2), and the **Project details** section of a rule, in `markdown.rs` (M3.1) |
| `src/catalog/` | Entry types, numbers, and the generated index of embedded content, `index.rs`, which `cargo xtask catalog` writes; `Module`, the description each agent and MCP server module exports, with `MODULES` and `servers()`; `Agent`, the clients an agent is for and what it may do; and `Catalog`, a whole catalog as one value | Present (M2.2), with Doctrina's rules and skills; the module kinds and `Module` (M4.3); `Agent`, `Catalog`, the agents' descriptions in the index, and `fixture.rs`, two agents compiled only for the library's tests (M4.7) |
| `src/install/` | Root-confined reads and writes ([ADR-0010](docs/adr/0010-writes-confined-to-the-project-root.md)), plans, managed blocks (the marked sections Agenticforge owns in shared files such as `AGENTS.md`), the record of installed entries, and the update merge | Present: paths, plans, the checks before writing, and the writer (M2.5), the managed block in `AGENTS.md` (M2.6), the record and `Project::read` (M2.7), the update merge, `merge_rule` (M3.1), `general_hash`, the hash of a rule without its **Project details** values, which the record keeps (M3.2), `Change::RemoveFile`, the removal of a file the record lists (M3.3), `Project::list`, the listing of a folder, which the `roadmap` server reads through (M4.5), `Change::EditConfig`, the edits to entries in a client's JSON or TOML configuration file, in `config.rs`, with the record's module versions and configuration entries (M4.6), and `Project::folder`, the walk through every file of a project, in `tree.rs`, which the `secret-scan` tool of `security-reviewer` searches through (M4.8) |
| `src/clients/` | Where each kind of entry goes for each client ([ADR-0004](docs/adr/0004-standard-conventions-for-any-llm.md)), for the clients found by their markers ([ADR-0018](docs/adr/0018-clients-detected-by-markers.md)), and the text of the `AGENTS.md` block | Present: detection, rules, skills, and the block (M2.6), and MCP servers' entries in each client's configuration file (M4.6), with Antigravity in Gemini CLI's place (M4.9, [ADR-0020](docs/adr/0020-antigravity-replaces-gemini-cli.md)); and agents, in `agent.rs`, a file for each client the agent's module lists, with that client's tool limits (M4.7) |
| `src/mcp/` | The MCP runtime over standard input and output ([ADR-0008](docs/adr/0008-mcp-over-stdio-in-the-binary.md)): the loop, the JSON-RPC messages, MCP 2025-11-25 and 2026-07-28, and the tool registry. The servers built into the binary are the modules', from `catalog::servers()` | Present (M4.2), serving `doctrina` (M4.4), and `roadmap`, with `Context`, which gives each tool the project root that `--root` names (M4.5) |
| `src/cli/` | Arguments, the number prompt, commands, output, and exit codes | Present: the arguments, `--help`, `--version`, the output, and exit codes 0 to 2 (M2.3), `agenticforge mcp <name>` (M4.2), `agenticforge list` and `show` (M2.4), `agenticforge add`, the number syntax, the prompt, and exit codes 3 and 4 (M2.7), `agenticforge update`, with the plan, the question, and the writing it shares with `add` in `planned.rs` (M3.2), `agenticforge remove` (M3.3), `agenticforge mcp`'s `--root` (M4.5), and MCP servers (M4.6) and agents (M4.7) in `add`, `update`, and `remove` |
| `src/temp_project.rs` | `TempProject`, the temporary-project helper, compiled only for the library's tests (`docs/04-quality.md`) | Present, M2.5 |
| `src/modules.rs` | The list of agent and MCP server modules compiled into the binary, `MODULES`, with each module's `mod.rs` included by its path. Written only by `cargo xtask catalog` | Present (M4.3), with three modules, `doctrina` (M4.4), `roadmap` (M4.5), and `security-reviewer` (M4.8) |
| `src/test_rng.rs` | `TestRng`, the seeded generator for property tests, compiled only for the library's tests (`docs/04-quality.md`) | Present, M4.1 |
| `catalog/doctrina/` | The copy of Doctrina's rules and skills, its license and README, and `SOURCE`, the commit it came from ([ADR-0006](docs/adr/0006-embedded-doctrina.md)). Written only by `cargo xtask sync-doctrina` | Present (M2.1) |
| `catalog/numbers.txt` | The number register: one number per entry, never reused ([ADR-0005](docs/adr/0005-stable-entry-numbers.md)). Written only by `cargo xtask catalog` | Present (M2.2) |
| `catalog/agents/<name>/`, `catalog/mcp-servers/<name>/` | The agent and MCP server modules ([ADR-0007](docs/adr/0007-agent-and-mcp-server-modules.md)), each with its own version and `CHANGELOG.md`, in the format `docs/subsystems/modules.md` describes | The format and `cargo xtask new` present (M4.3); `catalog/mcp-servers/doctrina/`, the tools that list, read, and search Doctrina's rules and skills, present (M4.4); `catalog/mcp-servers/roadmap/`, the tools that read a project's roadmap tasks and decision records, present (M4.5); `catalog/agents/security-reviewer/`, the agent that reviews code without changing it, with `secret-scan`, the tool that finds credentials in the project's files, present (M4.8) |
| `tests/` | Integration and end-to-end tests, shared helpers in `tests/common/`, and fixture projects in `tests/fixtures/` | `cli.rs`, the end-to-end tests of the built binary, and `cli_doc.rs`, the check of `docs/cli.md`, present (M2.3); `mcp.rs`, the MCP conversation tests, present (M4.2); the client configuration files that the `formats` tests edit, in `tests/fixtures/formats/`, present (M4.1); the snapshot helper and `TempProject` in `tests/common/`, the snapshots in `tests/snapshots/`, and the fixture project `tests/fixtures/projects/claude-code/`, present (M2.7); `merge.rs`, the merge tests on Doctrina's real rules, and the rules as Doctrina first added them, which those tests read, in `tests/fixtures/rules/`, with the commit of each in `SOURCE`, present (M3.1); the fixture projects `tests/fixtures/projects/roadmap/` and `roadmap-decisions/`, which the `roadmap` server's tests in `mcp.rs` read, present (M4.5); the `mcp_entries_` tests in `cli.rs`, on the configuration files in `tests/fixtures/formats/`, present (M4.6); the `agents_` tests in `cli.rs`, on a catalog of their own with two agents, present (M4.7); the `security_reviewer_` tests in `cli.rs` and `mcp.rs`, on the binary's own agent and its server, present (M4.8) |
| `xtask/` | `cargo xtask` commands: the dependency and link checks, the Doctrina sync, catalog generation, the benchmark, scaffolding, and the release pipeline ([ADR-0012](docs/adr/0012-first-party-release-and-check-tooling.md)) | Present, with `deps` (M1.5), `links` (M1.6), `coverage` (M1.10), `sync-doctrina` with its front matter reader (M2.1), `catalog` (M2.2), `bench` (M2.8), `new`, with its templates in `xtask/templates/` (M4.3), `release plan` (M5.1), `release build`, with its stored ZIP writer, in `xtask/src/release_build/` (M5.2), and `release prepare`, with its Conventional Commits reader, in `xtask/src/release_prepare/` (M5.6), and `release notes` (M5.4); the channel commands are planned, M6.1 to M6.5 |
| `.github/workflows/` | CI (`ci.yml`), CodeQL's scan (`codeql.yml`), the weekly Doctrina sync, and the release workflow, using only the `actions` and `github` organizations' actions and crates.io's `rust-lang/crates-io-auth-action` | `ci.yml` (M1.7, with the coverage job from M1.10, the Doctrina copy job from M2.1, and the catalog job from M2.2), `codeql.yml`, the sync, `doctrina-sync.yml` (M3.4, not yet run on GitHub), and the release workflow, `release.yml`, with its dry run (M5.3), its `checksums` and `publish` jobs (M5.4, the publish job not yet run on GitHub), and its `package` and `publish (crates.io)` jobs (M5.5, neither yet run on GitHub), present |
| `Dockerfile` | The container image, `FROM scratch` ([ADR-0011](docs/adr/0011-targets-and-channels.md)) | Planned, M6.1 |
| `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md` | The community files, at the root. `README.md` is also the crates.io page of `agenticforge` | Written; the last three rewritten for Agenticforge in M1.8 |

## Everyday commands

Each comment names the task that makes the command work. Until a `cargo xtask` command exists,
`cargo xtask` rejects it with a usage error and exit code 2, so it can't appear to pass.

```bash
cargo fmt --all --check                                               # M1.3
cargo clippy --workspace --all-targets --locked -- -D warnings        # M1.3
cargo test --workspace --locked --no-fail-fast                        # M1.3
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked   # M1.3: the API docs; a broken intra-doc link fails
cargo +<MSRV> check --workspace --all-targets --locked                # M1.7: the minimum supported Rust version (MSRV), the workspace rust-version
cargo xtask deps                     # M1.5: every package, action, and base image against dependencies.md
cargo xtask links                    # M1.6: every relative link and anchor, and the README's absolute links
cargo xtask coverage                 # M1.10: line and branch coverage on a pinned nightly (ADR-0017)
cargo xtask sync-doctrina --from ../Doctrina   # M2.1: copy Doctrina into catalog/doctrina/; --check compares
cargo xtask catalog                  # M2.2: assign numbers and write the generated files; --check in CI, --rename <old> <new>
cargo xtask bench                    # M2.8: fail when `agenticforge list` is over its budget
cargo xtask new mcp-server <name>    # M4.3: write a module from its template and number it; also `new agent <name>`
cargo xtask release prepare [--dry-run]   # M5.6: choose the next version and write it, with its CHANGELOG.md section
cargo xtask release notes            # M5.4: print the release's notes, its version's section of CHANGELOG.md
cargo xtask release plan --event <event> --ref <ref>   # M5.1: decide whether a release run is a dry run or a release
cargo xtask release build --target <target> --out dist   # M5.2: build, smoke-test, and archive one release target
```

## Code conventions

- **Toolchain and lints:** Rust edition 2024. The toolchain is pinned in `rust-toolchain.toml`,
  and the MSRV is the workspace `rust-version`. Lints are configured once, in the root
  `Cargo.toml` (`unsafe_code = "forbid"`, clippy pedantic), from task M1.3. CI treats warnings as
  errors.
- **Library code never prints.** The CLI writes through one output module, and an MCP server's
  standard output carries only protocol messages (`.claude/rules/rust.md`, **Logging**).
- **Every outcome has one exit code**, listed in `docs/cli.md` (task M2.3). Each module returns its
  own error enum, and tests assert on the exact variant.
- **The filesystem is hostile input.** Never follow symbolic links in a user's project or in a
  Doctrina checkout, and write in a project only through `src/install/`, which keeps every write
  inside the project root ([ADR-0010](docs/adr/0010-writes-confined-to-the-project-root.md)).
  Writing through a link would put content somewhere the user didn't expect.
- **Numbers are never reused.** An entry keeps its number for life, and a removed entry's number
  is retired in `catalog/numbers.txt` ([ADR-0005](docs/adr/0005-stable-entry-numbers.md)).
- **Generated files are checked in, with a `--check` mode in CI.** `catalog/doctrina/`, the
  catalog index, and `src/modules.rs` are regenerated, never edited by hand.
- **Snapshots are reviewed, never accepted unread.** The first-party snapshot helper (task M2.7)
  writes new output beside the old; read the difference before replacing the stored file.
- **The installer's guarantees are tested end to end** in `tests/cli.rs` (task M2.7). A change to
  planning, writing, updating, or removal needs a test there.

## Documentation

- **The design documents follow the code** (`.claude/rules/roadmap-and-docs.md`). In the same
  change:
  - a change in a part's behavior or design updates its spec in `docs/subsystems/`;
  - a decision made or changed gets a record in `docs/adr/`;
  - a finished roadmap task is ticked in `docs/roadmap.md`, and the status locations agree with
    it: the roadmap's `**Status:**` line, the `**Status:**` line of `docs/05-release.md`, and the
    `## Status` section of `README.md`;
  - a new module, command, or adopted rule gets its row in this file;
  - a change to a policy updates its core document: dependencies in
    `docs/02-dependency-policy.md`, platforms in `docs/03-platforms.md`, tests and checks in
    `docs/04-quality.md`, versions and releases in `docs/05-release.md`;
  - code written against an external format updates that format's entry in `docs/specs.md`;
  - a change to the checks, the toolchain, or how to contribute updates `CONTRIBUTING.md` and
    the pull request template, `.github/pull_request_template.md`.

  "Update the documents in the same change" in `CONTRIBUTING.md` lists the same updates for
  contributors, so a change to this list changes that one too.
- **The user reference follows the code.** From task M2.3, a change to a command, flag, or exit
  code updates `docs/cli.md`, and a test fails when the two disagree.
- **The crate docs follow the code.** `src/lib.rs` opens with crate docs that say what the package
  is and where each module fits (task M1.3). A change to a module's job updates them.
- **The root `README.md` uses absolute links only**
  (`https://github.com/jabbott-iii/Agenticforge/blob/main/…`), and `cargo xtask links` enforces
  it (task M1.6). Relative links break where the file is republished: crates.io resolves
  them against the package, and the release archives hold no `docs/`.
- **Keep one copy of each community file.** `README.md`, `CONTRIBUTING.md`, `SECURITY.md`, and
  `CODE_OF_CONDUCT.md` live at the root. Never add one in `.github/` or `docs/`, where GitHub also
  looks for them: GitHub reads `.github/` first, so a copy there would replace the root file on
  GitHub.
- **Each module has its own `README.md` and `CHANGELOG.md`** (`docs/subsystems/modules.md`).

## Adding an agent or MCP server

Run `cargo xtask new agent <name>` or `cargo xtask new mcp-server <name>`, then follow
`docs/subsystems/modules.md`. Any change to what a module installs needs a version bump and an
entry in its `CHANGELOG.md`, which `cargo xtask catalog --check` enforces ([ADR-0007](docs/adr/0007-agent-and-mcp-server-modules.md);
"Versioning" in [`docs/05-release.md`](docs/05-release.md#versioning)).

Rules and skills come only from Doctrina. To change one, change it in Doctrina, then let the sync
bring it in ([ADR-0006](docs/adr/0006-embedded-doctrina.md)).

## Commits

Use Conventional Commits (`feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, `test:`), as
`.claude/rules/commits.md` describes. `cargo xtask release prepare` (task M5.6) chooses each
version and writes the root `CHANGELOG.md` from them
([ADR-0012](docs/adr/0012-first-party-release-and-check-tooling.md)).

Mark a breaking change with `!` (`feat!: …`) or a `BREAKING CHANGE:` footer. That includes a
change to anything in "The public API" in `docs/05-release.md`, such as a command, an exit code,
or an entry number, and, while Agenticforge is 0.x, an MSRV bump. Nothing else catches an unmarked
one.
