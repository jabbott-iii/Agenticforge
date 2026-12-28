# Contributing to Agenticforge

Agenticforge is a Rust command-line tool (CLI), `agenticforge`, that lists the rules and skills
of [Doctrina](https://github.com/jabbott-iii/Doctrina) under numbers that never change, and
copies the ones a user types into a project. It also installs agents and Model Context Protocol
(MCP) servers, which it carries as modules. MCP is the protocol that AI coding agents use to call
tools that another program provides. Agenticforge isn't finished, and the
[roadmap](docs/roadmap.md) says what is built. Agenticforge has one maintainer. This file says how
to make a contribution that can be merged.

- [`AGENTS.md`](AGENTS.md) holds the working rules for everyone who changes this repository,
  people and coding agents alike, with the repository layout and the everyday commands.
- [`docs/00-overview.md`](docs/00-overview.md) to [`docs/05-release.md`](docs/05-release.md) are
  the core documents. [`docs/subsystems/`](docs/subsystems/) has a spec for each part of the
  system, and [`docs/adr/`](docs/adr/) has the decisions, each with its reasons.

## What to contribute

- **Bug fixes** in `agenticforge`, in `xtask` (the repository's own checks), in the workflows, or
  in the docs.
- **Client format updates.** A client is an AI coding assistant, such as Claude Code or Cursor,
  that reads the files Agenticforge writes. Clients change their file formats often. A fix that
  follows such a change, with the client's own docs or source as evidence, keeps Agenticforge's
  output right ([Verify external formats first](#verify-external-formats-first)).
- **Agents and MCP servers.** Each one is a module: one folder under `catalog/agents/` or
  `catalog/mcp-servers/`, compiled into the binary
  ([ADR-0007](docs/adr/0007-agent-and-mcp-server-modules.md), agents and MCP servers as modules).
  Propose one with the "Module request" form first, so the maintainer can say whether it fits.
  Then write it as "Adding an agent or MCP server" below describes. `agenticforge add` installs
  an MCP server in each client's configuration file (task M4.6), and an agent as a file for each
  client that its module lists (task M4.7).
- **Docs** that are wrong, missing, or hard to follow.

Two kinds of change don't belong here:

- **Rules and skills come only from Doctrina.** Agenticforge carries a copy of Doctrina, in
  `catalog/doctrina/`, that only `cargo xtask sync-doctrina` writes, so nobody edits it by hand
  ([ADR-0006](docs/adr/0006-embedded-doctrina.md), the embedded Doctrina). The rules and skills
  that this repository follows, in `.claude/` and `.agents/`, are copies too. To add or change
  one, open an issue or a pull request in
  [Doctrina](https://github.com/jabbott-iii/Doctrina/issues/new/choose). The one exception is a
  rule's **Project details** section, which holds this repository's own values.
- **Third-party code.** Every package, build tool, test tool, and CI action comes from the Rust
  toolchain, the operating systems, GitHub, or the maintainer's own accounts
  ([ADR-0002](docs/adr/0002-no-third-party-code.md), no third-party code).
  [`.claude/rules/dependencies.md`](.claude/rules/dependencies.md) says what counts as a
  dependency, and [`docs/02-dependency-policy.md`](docs/02-dependency-policy.md) lists the
  approved exceptions: none.

[Open an issue](https://github.com/jabbott-iii/Agenticforge/issues/new/choose) with one of the
forms: "Bug report", "Module request", "Client format change", or "Propose a change". The fifth
form, "Ask for a private contact", is only for someone who needs a private channel for a security
or conduct report, and it must not describe the problem ([Security issues](#security-issues)).

Issues labeled `good first issue` or `help wanted` are a good place to start.

**Open an issue before you start a large change**, so that you don't spend time on something that
can't be merged. Use the "Propose a change" form, or "Module request" for a new agent or MCP
server. Large changes include:

- a new command or flag, or a change to an exit code;
- a change to the files Agenticforge writes in a project, or to where it writes them
  ([ADR-0004](docs/adr/0004-standard-conventions-for-any-llm.md), standard conventions for any
  LLM);
- a new client, agent, or MCP server;
- a new dependency, which the policy above refuses unless it is impossible to avoid;
- anything that needs an architecture decision record (ADR), a short document in `docs/adr/` that
  records a significant or hard-to-reverse decision and its reasons.

Small fixes can go straight to a pull request.

## Setting up

1. **Install Rust with [rustup](https://rustup.rs/)**, the Rust toolchain installer.
   [`rust-toolchain.toml`](rust-toolchain.toml) pins the toolchain: Rust 1.100.0, with clippy,
   Rust's linter, and rustfmt, its code formatter. In the checkout, run `rustup toolchain install`
   to install exactly that, as continuous integration (CI) does.
2. **Install the MSRV toolchain.** The minimum supported Rust version (MSRV) is the workspace
   `rust-version` in [`Cargo.toml`](Cargo.toml), 1.100, and every target (each library, binary,
   and test) must still build with it. CI's `MSRV` job reads that value and runs the same check as
   these commands:

   ```bash
   rustup toolchain install 1.100 --profile minimal
   cargo +1.100 check --workspace --all-targets --locked
   ```

3. **Install nothing else.** Every check runs on the toolchain alone. `cargo xtask` runs the
   repository's own checks, from [`xtask/`](xtask/)
   ([ADR-0012](docs/adr/0012-first-party-release-and-check-tooling.md), first-party release and
   check tooling). The one exception is `cargo xtask coverage`, which also needs a dated nightly
   toolchain from rustup, with its `llvm-tools` component, because branch coverage needs an
   unstable compiler option
   ([ADR-0017](docs/adr/0017-coverage-on-a-pinned-nightly.md), coverage is measured on a pinned
   nightly). When that nightly is missing, the command prints the `rustup` command that installs
   it.
4. **Fork the repository**, clone your fork, and add this repository as `upstream`:

   ```bash
   git remote add upstream https://github.com/jabbott-iii/Agenticforge.git
   git fetch upstream
   ```

## Checking a change

These are the checks that CI runs today, and each must pass before a pull request merges.
[`AGENTS.md`](AGENTS.md#everyday-commands) lists every command, with the task that adds each one
still to come.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo +1.100 check --workspace --all-targets --locked
cargo xtask deps
cargo xtask links
cargo xtask coverage
cargo xtask sync-doctrina --check --from ../Doctrina
cargo xtask catalog --check
```

- A passing run exits with code 0 from every command. The tests print `test result: ok.` for
  each test binary, and the `cargo xtask` commands each end with a line that starts
  `cargo xtask deps: passed;`, `cargo xtask links: passed;`, `cargo xtask coverage: passed;`,
  `cargo xtask sync-doctrina: passed;`, or `cargo xtask catalog: passed;`.
- `cargo fmt --all`, without `--check`, formats the code for you.
- `cargo xtask` is a Cargo alias, set in [`.cargo/config.toml`](.cargo/config.toml).
  `cargo xtask deps` checks every package, workflow action, and base image against the dependency
  policy, and `cargo xtask links` checks every relative link and anchor in the Markdown files
  without going online. `cargo xtask coverage` runs every test again, instrumented, prints the
  line, branch, region, and function coverage of each file, and fails when a total is below its
  floor in [`.claude/rules/testing.md`](.claude/rules/testing.md). Its HTML report,
  `target/coverage/html/index.html`, marks each line and branch that no test ran. A `cargo xtask`
  command that isn't built yet exits with code 2, so it can't seem to pass.
- `cargo xtask sync-doctrina --check` needs a clone of
  [Doctrina](https://github.com/jabbott-iii/Doctrina) beside this repository, checked out at the
  commit that `catalog/doctrina/SOURCE` records, and checks that `catalog/doctrina/` matches it.
  Without `--check`, the command copies whatever commit the clone has checked out, so a pull
  request that changes the copy is a sync of a new Doctrina commit, never a hand edit.
- `cargo xtask catalog --check` checks that `catalog/numbers.txt`, the register of entry numbers,
  and the files generated from it, `src/catalog/index.rs` and `src/modules.rs`, match the
  catalog; that every number in the register on `main` keeps its entry; and that every module
  that changed since `main` has a new version. It compares with `origin/main`, so run
  `git fetch origin main` first. After a sync, run `cargo xtask catalog`, without
  `--check`, to number each new rule or skill and retire each one that left. When the sync's
  report says that a rule or skill looks renamed, and it was, add
  `--rename <old name> <new name>` so it keeps its number. Never edit these files by hand.
- `cargo xtask bench` times `agenticforge list` 50 times and fails when the median is over the
  20 ms budget in [`docs/00-overview.md`](docs/00-overview.md#budgets). That budget is set for the
  maintainer's machine, so the command isn't one of the checks above and CI doesn't run it; the
  maintainer runs it before each release.
- CI treats warnings as errors. The lints are set once, in the root `Cargo.toml`. They include
  `unsafe_code = "forbid"`, which rejects any `unsafe` Rust
  ([ADR-0013](docs/adr/0013-no-unsafe-code.md), no `unsafe` code), and clippy pedantic, clippy's
  group of stricter lints.
- **Never weaken a check to get a change through.** Don't relax a lint, skip or loosen a test, or
  turn off a check. Fix the cause. [`.claude/rules/testing.md`](.claude/rules/testing.md), under
  "Before finishing", gives two `git diff` commands that find a weakened test.

## Changing the code

Read the spec of the part you change, in [`docs/subsystems/`](docs/subsystems/), before you start.
[`.claude/rules/rust.md`](.claude/rules/rust.md) says how the code is written, and
[`.claude/rules/testing.md`](.claude/rules/testing.md) how it is tested.

- **Write the tests with the code.** Unit tests go beside the code, in a
  `#[cfg(test)] mod tests`. End-to-end tests, which run the built binary with real arguments, go
  in [`tests/cli.rs`](tests/cli.rs). A bug fix comes with a test that fails without the fix.
- **A failing test means the code is wrong.** Never change a test's expectation to match what the
  code now does, unless the maintainer agrees that the test itself is wrong.
- **Read a changed snapshot before you keep it.** Some end-to-end tests compare output with a file
  in `tests/snapshots/`. When the output changes, the test fails and writes the new output to
  `<name>.new` beside the snapshot, which Git ignores. Compare the two, for example with
  `git diff --no-index tests/snapshots/<name> tests/snapshots/<name>.new`, and replace the
  snapshot with the `.new` file only if every difference is one you meant.
- **The filesystem is hostile input.** Never follow a symbolic link in a user's project, and
  write in a project only through `src/install/`, which keeps every write inside the project root
  ([ADR-0010](docs/adr/0010-writes-confined-to-the-project-root.md), writes confined to the
  project root). A change to how Agenticforge plans, writes, updates, or removes files in a
  project needs an end-to-end test in `tests/cli.rs`.
- **Library code never prints.** The CLI writes through one output module, and an MCP server's
  standard output carries only protocol messages.
- **Every outcome has one exit code**, listed in [`docs/cli.md`](docs/cli.md). Each module returns
  its own error enum, and tests assert on the exact variant.
- **A new Rust or TOML file, or a new workflow, starts with the Apache-2.0 header** that the other
  files of its kind carry.

### Adding an agent or MCP server

1. Run `cargo xtask new agent <name>` or `cargo xtask new mcp-server <name>`. It writes the module
   folder from its template, gives the module the next number, and writes `src/modules.rs` and the
   index.
2. Write the module's `summary` in its `mod.rs`, what it does in its `README.md`, and, for an
   agent, its instructions in `agent.md`. An agent's `mod.rs` also says what it may do besides
   reading files, which is nothing at first, and which clients it is for: only those that can hold
   it to that, as "Rendering an agent" in
   [`docs/subsystems/clients.md`](docs/subsystems/clients.md#rendering-an-agent) says. An MCP
   server's tools go in `mod.rs` or in other Rust files in its folder;
   [`docs/subsystems/mcp.md`](docs/subsystems/mcp.md) says what a tool may do.
3. Run the checks in [Checking a change](#checking-a-change).

Once a module is on `main`, any change to a file in its folder other than `README.md` and
`CHANGELOG.md` needs a higher version: raise `version` in its `mod.rs`, and add a section for that
version at the head of its `CHANGELOG.md`. `cargo xtask catalog --check` fails until both are
done. [`docs/subsystems/modules.md`](docs/subsystems/modules.md) describes the whole format.

### Update the documents in the same change

This list and "Documentation" in [`AGENTS.md`](AGENTS.md#documentation) say which documents each
kind of change updates, so a change to one updates the other. Each change below also updates the
documents named after it:

- a change in a part's behavior or design: its spec in `docs/subsystems/`, and the crate docs at
  the top of `src/lib.rs` when a module's job changes;
- a decision made or changed: a record in `docs/adr/`, in the shape that
  [`.claude/rules/roadmap-and-docs.md`](.claude/rules/roadmap-and-docs.md) gives;
- a command, flag, or exit code: [`docs/cli.md`](docs/cli.md), which the tests in
  `tests/cli_doc.rs` compare with the code;
- code written against an external format: that format's entry in
  [`docs/specs.md`](docs/specs.md);
- a change to a policy: its core document, which is `docs/02-dependency-policy.md` for
  dependencies, `docs/03-platforms.md` for platforms, `docs/04-quality.md` for tests and checks,
  and `docs/05-release.md` for versions and releases;
- a new module, command, or adopted rule: its row in `AGENTS.md`;
- a change to the checks, the toolchain, or how to contribute: this file and the pull request
  template, `.github/pull_request_template.md`;
- a finished roadmap task: its tick in [`docs/roadmap.md`](docs/roadmap.md), and the status lines
  that must agree with it: the roadmap's `**Status:**` line, the `**Status:**` line of
  `docs/05-release.md`, and the `## Status` section of `README.md`.

The root `README.md` uses only absolute links, such as
`https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md`, because crates.io and the
release archives show it without the rest of the repository. `cargo xtask links` enforces this.

## Verify external formats first

The agent ecosystem's formats change monthly. Before you implement or change code against any
external format, such as a client's files, MCP, Agent Skills, a package registry, or a CI service:

1. Re-read its primary source, not a summary and not your memory.
2. Update its entry in [`docs/specs.md`](docs/specs.md) in the same change, with the version or
   revision you read, the URL, and the date you checked it.
3. Mark anything you couldn't confirm as UNVERIFIED, and don't implement it.

If you see a client change but can't fix it yourself, open a "Client format change" issue.

## Commits

- **Use [Conventional Commits](https://www.conventionalcommits.org/)**, a message format that
  starts with the type of change: `feat:`, `fix:`, `docs:`, `chore:`, `ci:`, `refactor:`, or
  `test:`.
- **[`.claude/rules/commits.md`](.claude/rules/commits.md) has the details**: the scopes, such as
  `cli`, `install`, `mcp`, and `xtask`; how to name a roadmap task, such as `Refs: M2.4`; and the
  changes that land in the same commit, such as a command and its entry in `docs/cli.md`.
  [`.claude/rules/writing.md`](.claude/rules/writing.md) covers the text of commit messages,
  docs, and comments.
- **Every commit message counts.** Pull requests merge with merge commits only, so each commit on
  your branch reaches `main` as you wrote it. Before you ask for review, squash each fix-up commit
  into the commit it fixes, and reword unclear messages.
- **Mark every breaking change** with `!` after the type (`feat!:`) or a `BREAKING CHANGE:`
  footer. A breaking change is one to anything in
  ["The public API"](docs/05-release.md#the-public-api) in `docs/05-release.md`: the commands,
  flags, and exit codes; the entry numbers; the files and locations Agenticforge writes in a
  project; and the MCP servers' tool names and arguments. While Agenticforge is 0.x, an MSRV bump
  is breaking too.
- **Why the mark matters.** `cargo xtask release prepare` (task M5.6) reads the marks to choose
  the next version, and writes the root `CHANGELOG.md` from the messages: each `feat`, `fix`, and
  `perf` commit's summary, and each breaking change, except commits scoped `xtask` or `claude`.
  Nothing else catches an unmarked break.

## Pull requests

- **Work from a fork.** Only the maintainer has write access to this repository. Push a branch to
  your fork, and open the pull request against `main` here.
- **Keep it to one change**, as small as it can be while complete. Fill in the template, and
  delete the sections that don't apply.
- **Open it as a draft while you're still working.** GitHub doesn't ask code owners, the reviewers
  that [`.github/CODEOWNERS`](.github/CODEOWNERS) names, to review a draft. Mark it ready for
  review when it is.
- **Say which checks you ran, and which you didn't.**

### Review

- The ruleset on every branch, `BestBranch`, requires a pull request, one approving review, and
  approval from a code owner. [`.github/CODEOWNERS`](.github/CODEOWNERS) names the maintainer for
  every path, so a pull request from anyone else can't merge without the maintainer's approval.
- A push that changes the pull request dismisses earlier approvals, and it then needs approving
  again.
- GitHub doesn't let authors approve their own pull requests, so the maintainer's own pull
  requests merge through the ruleset's bypass.
- The repository admin role and some GitHub Apps, Dependabot among them, can bypass the ruleset,
  which also lets them push to `main` without a pull request. **Not every change on `main` has
  been reviewed by a second person.**

### CI

These workflows run on every pull request to `main` and every push to `main`:

- **CI** ([`ci.yml`](.github/workflows/ci.yml)), with one job for each check in
  [Checking a change](#checking-a-change): `rustfmt`, `clippy`, `test (ubuntu-24.04)`,
  `test (macos-15)`, `test (windows-2025)`, `MSRV`, `API docs`, `deps`, `links`,
  `Doctrina copy`, and `coverage`.
- **CodeQL** ([`codeql.yml`](.github/workflows/codeql.yml)): CodeQL, GitHub's code analysis
  engine, runs its `security-extended` queries on the workflows, as `Analyze (actions)`, and on
  the Rust code, as `Analyze (rust)`. It also runs every week.
- **Release** ([`release.yml`](.github/workflows/release.yml)), the release dry run: `plan`,
  then a `build (<target>)` job for each of the six release targets, such as
  `build (x86_64-unknown-linux-musl)`, which builds, smoke-tests, and archives the binary,
  `size report`, which lists each binary's size in the run's summary, `checksums`, which
  writes the archives' `SHA256SUMS`, and `package`, which packages the crate and checks its files
  and size. It publishes nothing. A pushed tag `v<version>` runs the same jobs, then `publish`,
  which publishes the GitHub Release, and `publish (crates.io)`, which publishes the crate.

The ruleset requires 11 of these jobs to pass before a pull request merges: every one but
`coverage` and `Doctrina copy`, which tasks M1.10 and M2.1 added, and the release dry run's jobs,
which tasks M5.3, M5.4, and M5.5 added. Each is required once the maintainer adds it to the ruleset. A branch
doesn't need to be up to date with `main` first. Dependabot proposes updates to the actions, the crates, and the
pinned toolchain each week, and its pull requests run the same checks. Each Monday, the Doctrina
sync ([`doctrina-sync.yml`](.github/workflows/doctrina-sync.yml)) copies Doctrina's `main` with
`cargo xtask sync-doctrina` and `cargo xtask catalog`, and opens a pull request from the
`doctrina-sync` branch when anything changed, or refreshes the one that is open. GitHub holds that
pull request's checks until the maintainer approves them on it. `docs/04-quality.md` says
what each check covers, and the tasks that will add more.

## Coding agents

Contributions written with a coding agent are held to the same standard as any other. Every agent
must verify formats first, report only what it ran, never handle credentials, never weaken checks,
and keep changes small.

- [`AGENTS.md`](AGENTS.md) is the agent guide: it says when each rule applies and how agents load
  it. Claude Code imports it through [`CLAUDE.md`](CLAUDE.md).
- Claude Code and OpenAI Codex follow the same rules, in [`.claude/rules/`](.claude/rules/).
- The skills in [`.claude/skills/`](.claude/skills/), with a copy for Codex in
  [`.agents/skills/`](.agents/skills/), start only when someone types them, such as
  `/next-task`.

You are responsible for every line you submit, so read it all and run the checks yourself.

## Security issues

**Never report a vulnerability in a public issue or pull request.** Report it privately with
GitHub's
[private vulnerability reporting](https://github.com/jabbott-iii/Agenticforge/security/advisories/new).
[`SECURITY.md`](SECURITY.md) explains the process. If you can't use that form, the "Ask for a
private contact" issue form asks the maintainer for a private channel. Say nothing there about the
problem itself.

## License

Agenticforge is licensed under the [Apache License 2.0](LICENSE) only
([ADR-0003](docs/adr/0003-apache-2-license.md)). There is no contributor license agreement and no
Developer Certificate of Origin (DCO) sign-off.

When you submit a contribution, you license it under the same terms, `Apache-2.0`, with no extra
conditions, as section 5 of the license says. Submit only work that you have the right to license
this way.

## Code of conduct

Everyone who takes part in Agenticforge follows its code of conduct.
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) says what it covers and how to report a problem.
