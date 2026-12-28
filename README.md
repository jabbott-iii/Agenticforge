# Agenticforge

Agenticforge will be a command-line tool (CLI), `agenticforge`, that lists the rules and skills of
[Doctrina](https://github.com/jabbott-iii/Doctrina) under fixed numbers and copies the ones you
type into the project in the current folder. It will also install agents and Model Context
Protocol (MCP) servers into a project. Rules and skills are Markdown instructions for AI coding
agents, and an MCP server is a program that gives an agent tools to call.

## Status

Early development. Only `agenticforge list`, `show`, `add`, `update`, and `remove` are built, and
nothing is released yet.
Task M1.1 removed the code of Grimoire, the project this repository held before
([ADR-0001](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0001-agenticforge-replaces-grimoire.md)).
Task M1.2 brought the rules and skills this repository follows in line with Doctrina. Task M1.3
created the `agenticforge` package, and task M1.4 licensed it under the Apache License 2.0 only.
Task M1.5 added `cargo xtask deps`, the check that keeps third-party code out, and task M1.6
added `cargo xtask links`, the check of the links in the Markdown files. Task M1.9 chose the
maintainer's `cargobay-codec` crate to read and write JSON and TOML. Task M2.3 gave
`agenticforge` its argument parser, `--help`, `--version`, and the exit codes that the
[command reference](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md) lists.
Task M2.5 built the code that writes files in your project for later commands; it refuses any
path that leads outside the project and any symbolic link on the way. Task M4.1 built the JSON
and TOML readers and writers, around that crate, that later commands use to edit each client's
configuration. Task M4.2 built the runtime for Model Context Protocol (MCP)
servers, which `agenticforge mcp <name>` runs over standard input and output. Task M1.7 set up CI, which runs the checks on Linux, macOS, and Windows, and the
repository requires them to pass before a pull request merges. Task M1.8 rewrote the contributor
guide, the security policy, and the code of conduct for Agenticforge. Task M1.10 added a
coverage check that fails when the tests run less of the code than its floors allow. Task M2.1
copied Doctrina's rules and skills into the repository from one recorded Doctrina commit, and
CI checks that the copy still matches that commit. Task M2.2 gave each of the 38 rules and
skills a number that never changes, and compiled them into the library. Task M2.4 added
`agenticforge list`, which prints each rule and skill with its number, and
`agenticforge show <number>`, which prints the text of one; `agenticforge --version` also names
the Doctrina commit they come from. Task M2.6 taught the library where each coding agent reads
rules and skills: it finds the agents a project uses by files such as `CLAUDE.md` or `.codex/`,
and plans a section in `AGENTS.md` that lists what is installed, leaving the rest of that file as
it was. Task M2.7 added `agenticforge add` and the number prompt, which install rules and skills
in a project and record what is installed, with its tests passing on Linux, macOS, and Windows.
Task M2.8 added `cargo xtask bench`, which checks that `agenticforge list` takes 20 ms or less
on the maintainer's machine. Task M3.1 built the merge that `agenticforge update` uses: it
carries the values you filled into a rule's **Project details** section into the rule's new text.
Task M3.2 added `agenticforge update`, which brings the rules and skills installed in a project
to the binary's Doctrina commit with those values kept, and asks before it replaces a file you
changed. Task M3.3 added `agenticforge remove`, which deletes the files that `add` wrote for the
entries you name, updates the section in `AGENTS.md` and the record, and asks before it deletes a
file you changed, including a rule whose values you filled in. Task M4.3 built the format of the
agent and MCP server modules that Agenticforge carries, each with a version of its own, and the
command that starts a new one. Task M4.4 added the first module, the MCP server `doctrina`:
`agenticforge mcp doctrina` lets a coding agent list, read, and search the rules and skills in
the binary, even ones the project hasn't installed. Task M4.5 added the second, the MCP server
`roadmap`: `agenticforge mcp roadmap` lets a coding agent read the project's roadmap tasks and
decision records, such as the next task it can start, without reading the whole roadmap.
Task M4.6 lets `agenticforge add` put both servers in the configuration file of each client the
project uses, and task M4.9 made Google's Antigravity one of those clients, instead of Gemini CLI.
Claude Code, Codex, and Antigravity CLI start the servers from those files. Task M4.7 lets
`agenticforge add` install agents, each only for the clients that can keep it to what it may do.
Task M4.8 added the first one, `security-reviewer`: it reviews code for security problems without
changing anything, and its `secret-scan` tool finds credentials in the project's files and never
shows them. Task M5.1 added the first step of the release pipeline, which decides whether a run of
the release workflow only checks the build or publishes a release, and refuses a release whose tag,
version, or changelog don't agree. Task M5.2 added the second, which builds the binary for one
platform, checks that it runs, and packs it into the archive a release will publish, with the
licenses and a `NOTICE` file that names the code compiled into it.
Task M5.3 runs those two steps on GitHub for every pull request and every push to `main`: they
build, check, and pack the binary for all six platforms, and report each binary's size.
Task M5.4, which still needs a first release on GitHub to check it, publishes a release when the
maintainer pushes a version tag: the six archives, a `SHA256SUMS` file of their checksums, and a
signed attestation of the workflow run that built them, which `gh attestation verify` checks.
Task M5.5, which still needs its first runs on GitHub and crates.io to check it, packages the crate
on every pull request, checks that it holds only the source, the catalog, the README, and the
licenses, and
publishes it on crates.io after each release's GitHub Release; the maintainer publishes the first
version by hand, because crates.io needs that before it accepts the workflow.
Task M5.6 added the step before a release, which chooses its version from the commit messages
since the last release and writes that version's section of the changelog.
The [roadmap](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md)
lists every task and what is done.

## What Agenticforge does

Each item names the roadmap task that builds it. All of them are built except for one part of the
fourth, the weekly pull request from Doctrina, which is planned.

- **It numbers every entry for good.** `agenticforge list` prints each Doctrina rule and skill
  with a number that never changes and is never reused, and `agenticforge show <number>` prints
  its text (M2.4). Agents and MCP servers are listed with their modules too: the module format
  is built (M4.3), and the MCP servers `doctrina` and `roadmap` and the agent `security-reviewer`
  are listed as numbers 39, 40, and 41 (M4.4, M4.5, M4.8).
- **It copies what you type.** Run `agenticforge`, type numbers such as `1 4 7-9` at its prompt,
  or run `agenticforge add 1 4 7-9`. It shows every file it will write, asks, and then writes
  them (M2.7). `agenticforge remove 4` deletes the files it wrote for an entry, and asks first
  when you changed one (M3.3).
- **It works with any coding agent.** Rules go to `.claude/rules/`, skills to `.agents/skills/`,
  agents to `.claude/agents/`, and MCP servers to `.mcp.json`, with a section in `AGENTS.md` that
  lists them for any agent that reads it. For each of Claude Code, OpenAI Codex, Cursor, Google's
  Antigravity, and GitHub Copilot that your project uses, found by files such as `CLAUDE.md` or
  `.codex/`, it also writes the files that agent reads. It installs an agent only for clients
  that can keep it from changing files and running commands when its job doesn't call for that
  ([ADR-0004](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0004-standard-conventions-for-any-llm.md),
  [ADR-0018](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0018-clients-detected-by-markers.md),
  [ADR-0020](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0020-antigravity-replaces-gemini-cli.md);
  M2.6, M4.6, M4.7, and M4.9).
- **It stays in line with Doctrina.** A weekly pull request brings Doctrina's changes into the
  catalog (M3.4), each release carries them, and `agenticforge update` brings a rule's new text
  into your project while keeping the values you filled into its **Project details** section
  (M3.1, M3.2).
- **It runs its own MCP servers.** `agenticforge mcp <name>` runs a server built into the binary:
  `doctrina`, which lets an agent list, read, and search Doctrina's rules and skills, and
  `roadmap`, which lets it read the project's roadmap tasks and decision records (M4.2, M4.4,
  M4.5).
- **It brings an agent of its own.** `agenticforge add 41` installs `security-reviewer`, which
  reviews code and changes for vulnerabilities and changes nothing. Its `secret-scan` tool finds
  private keys and the API keys and tokens of 10 services in the project's files, and gives each
  one's file, line, and kind, never the secret (M4.8).
- **It writes only inside your project.** It refuses any path that leads outside the folder you
  run it in, and any symbolic link on the way, and it never replaces a file it didn't write
  unless you agree
  ([ADR-0010](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0010-writes-confined-to-the-project-root.md);
  M2.5).
- **It works offline.** Everything it installs is built into the binary, and it sends nothing
  over the network
  ([ADR-0006](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0006-embedded-doctrina.md)).

Agenticforge is written in Rust with no `unsafe` code and no third-party code: every package,
build tool, and CI action comes from the Rust toolchain, the operating systems, GitHub, or the
maintainer's own accounts
([ADR-0002](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0002-no-third-party-code.md)).

## Where it will be published

From v0.1.0 (M6.7), Agenticforge will be published on crates.io, Homebrew, Scoop, winget, apt, and
the GitHub Container Registry as a Docker image. Each GitHub Release will hold binaries for
Linux, macOS, and Windows on x86-64 and ARM64, with checksums and attestations
([ADR-0011](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0011-targets-and-channels.md)).

## Documentation

- [Overview](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/00-overview.md): goals,
  non-goals, and budgets
- [Architecture](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/01-architecture.md):
  the modules and how a command runs
- [Roadmap](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md): milestones
  and tasks
- [Decision records](https://github.com/jabbott-iii/Agenticforge/tree/main/docs/adr): each
  decision and its reasons
- [Contributor guide](https://github.com/jabbott-iii/Agenticforge/blob/main/AGENTS.md): the
  conventions for people and coding agents

## License

Agenticforge is licensed under the
[Apache License, Version 2.0](https://github.com/jabbott-iii/Agenticforge/blob/main/LICENSE),
only
([ADR-0003](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0003-apache-2-license.md)).
The copy of Doctrina that Agenticforge carries, in `catalog/doctrina/`, keeps Doctrina's own
[MIT License](https://github.com/jabbott-iii/Agenticforge/blob/main/catalog/doctrina/LICENSE).
