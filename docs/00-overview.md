# 00 — Overview

Agenticforge is a command-line tool that copies Doctrina's rules and skills, and its own agents and
MCP servers, into a project by number, so that any AI coding agent can use them. Nothing is built
yet: `docs/roadmap.md` holds the status and the plan, and this document holds what the plan aims
at.

## Purpose

Agenticforge is for developers who work with an LLM coding agent, such as Claude Code, OpenAI
Codex, Cursor, Antigravity, or GitHub Copilot, and want their agent to follow good rules and have
useful skills, agents, and tools. It embeds:

- **rules and skills from Doctrina** (<https://github.com/jabbott-iii/Doctrina>), the maintainer's
  library of portable rules and skills for coding agents. A rule is a Markdown file of standards
  an agent follows, with a **Project details** section the project fills in; a skill is a folder
  with a `SKILL.md` file that tells an agent how to do one job;
- **agents**: named sets of instructions that a client runs as a separate assistant, often
  limited to some tools, with any code they need;
- **MCP servers**: tools that an agent calls through the Model Context Protocol (MCP).

`agenticforge list` shows every entry under a number, and `agenticforge add 3 7 12-14` copies
those entries into the project in the current folder, where agents read them
([ADR-0004](adr/0004-standard-conventions-for-any-llm.md), standard conventions for any LLM).

**The one rule:** everything Agenticforge builds, runs, tests, or ships is first party, from the
maintainer's accounts, or part of the platform; no third-party code
([ADR-0002](adr/0002-no-third-party-code.md)).

## Goals

1. `agenticforge list` shows every Doctrina rule and skill and every agent and MCP server module,
   each with a number that never changes and is never reused across releases
   ([ADR-0005](adr/0005-stable-entry-numbers.md)).
2. `agenticforge add <numbers>`, or typing numbers at its prompt, writes the chosen entries into
   the locations that `docs/subsystems/clients.md` lists, and writes nothing outside the current
   folder ([ADR-0010](adr/0010-writes-confined-to-the-project-root.md)).
3. Every installed entry is named in one block that Agenticforge manages in `AGENTS.md`, and
   Claude Code, Codex, Cursor, Antigravity, and GitHub Copilot load each entry from their own
   locations too ([ADR-0020](adr/0020-antigravity-replaces-gemini-cli.md), Antigravity replaces
   Gemini CLI as a supported client).
4. `agenticforge update` brings a project's Doctrina copies to the version in the binary, and
   keeps every value the user filled in under **Project details**
   ([ADR-0006](adr/0006-embedded-doctrina.md)).
5. Each release embeds one recorded Doctrina commit, and a weekly workflow opens a pull request
   within 7 days of a change to Doctrina's `main`.
6. A new agent or MCP server is one folder under `catalog/`, which `cargo xtask new` scaffolds and
   CI checks ([ADR-0007](adr/0007-agent-and-mcp-server-modules.md)).
7. `cargo xtask deps` passes on every change: the package tree holds only the workspace and
   packages from the maintainer's accounts, every workflow action comes from the platform, and the
   image is built `FROM scratch`.
8. `unsafe_code = "forbid"` holds for every crate ([ADR-0013](adr/0013-no-unsafe-code.md)).
9. v0.1.0 ships for six targets on GitHub Releases, with checksums and attestations, and on
   crates.io, Homebrew, Scoop, winget, apt, and the GitHub Container Registry (GHCR)
   ([ADR-0011](adr/0011-targets-and-channels.md)).

## Non-goals

- **Network access at run time**, including fetching a newer Doctrina: no TLS without third-party
  code ([ADR-0006](adr/0006-embedded-doctrina.md)).
- **An HTTP transport or OAuth for the MCP servers**; stdio only
  ([ADR-0008](adr/0008-mcp-over-stdio-in-the-binary.md)).
- **npm, PyPI, or any channel beyond the seven**
  ([ADR-0011](adr/0011-targets-and-channels.md)).
- **Third-party crates, actions, tools, or base images**, with no approved exceptions
  ([ADR-0002](adr/0002-no-third-party-code.md)).
- **A full-screen terminal interface or colored output**
  ([ADR-0013](adr/0013-no-unsafe-code.md)).
- **A hard limit on binary size** ([ADR-0014](adr/0014-binary-size-tracked.md)).
- **Installing into a user's home folder**, such as `~/.claude/`
  ([ADR-0004](adr/0004-standard-conventions-for-any-llm.md)).
- **Grimoire's hooks and tools, bundles, per-asset versions and lock files, and plugin
  marketplace** ([ADR-0001](adr/0001-agenticforge-replaces-grimoire.md)).

## Budgets

| Budget | Target |
| :- | :- |
| `agenticforge list`, wall time from start to exit | 20 ms or less on an Intel Core i7-11800H (16 threads, 16 GB) under Linux, the maintainer's machine. `cargo xtask bench` (task M2.8) runs it 50 times and fails when the median is over the limit. |
| Binary size | Not a budget: reported for each target in every release dry run, and never failed on ([ADR-0014](adr/0014-binary-size-tracked.md)) |

## Assumptions

Revisit these if any turns out to be wrong.

- Doctrina keeps its layout, `rules/<name>.md` and `skills/<name>/SKILL.md`, its MIT License, and
  a **Project details** section at the top of each rule, as at commit `d115223` (2026-12-03).
- The clients keep reading the locations recorded in `docs/specs.md`, as checked on 2026-11-16 and
  2026-11-17.
- GitHub has hosted runners for all six targets, ARM64 Windows and x86-64 macOS included. Task
  M5.3 checks this.
- Users run `agenticforge` from the root folder of their project.
- The maintainer creates the repositories, the GitHub Pages site, the signing key, and the trusted
  publishers that the channels need, and makes every release.

## Scope estimate

Sizes are for one person: **S** takes a day or less, **M** two to five days, **L** one to three
weeks, and **XL** more than three weeks.

| Area | Size | Why |
| :- | :- | :- |
| Workspace reset (M1.1 to M1.4) | M | Removes 45,900 lines and builds a skeleton with the old lints and toolchain |
| First-party checks (M1.5, M1.6, M1.10) | M | Three small `xtask` commands with tests |
| CI and community files (M1.7, M1.8) | M | Workflows on three operating systems with platform actions only |
| Formats (M1.9, M4.1) | M | A wrapper around `cargobay-codec` for JSON and TOML, with limits, a check for repeated keys, and TOML table removal ([ADR-0016](adr/0016-cargobay-codec-for-json-and-toml.md)) |
| Catalog and Doctrina sync (M2.1, M2.2) | M | Copying, the number register, and a generated index |
| CLI (M2.3, M2.4, M2.7, M3.2, M3.3) | M | An argument parser and five commands |
| Writes in a project (M2.5, M3.1) | L | Root confinement without `openat`, managed blocks, and the update merge |
| Client layouts (M2.6, M4.6, M4.7) | L | Five clients, each with its own files to verify and write |
| MCP runtime and servers (M4.2, M4.4, M4.5) | L | JSON-RPC over stdio for two protocol versions, and two servers |
| Modules and the first agent (M4.3, M4.8) | M | The module format, its scaffold, and one agent with a tool |
| Release pipeline (M5.1 to M5.6) | L | Six targets, archives, attestations, crates.io, and the changelog |
| Channels (M6.1 to M6.5) | XL | Five package formats, including a signed apt repository |

## Top risks and mitigations

| Risk | Mitigation |
| :- | :- |
| Client file formats change monthly, so a layout can stop working | Check each entry in `docs/specs.md` against its source before the task that relies on it, as `AGENTS.md` requires, and keep the layout in one spec |
| Writing every parser and writer here takes longer than adopting a package | Evaluate the maintainer's own crates first (M1.9), and write only the subsets Agenticforge needs |
| Without `openat`, a process can swap a folder for a symlink between the check and the write | Check every path part right before writing, write through a temporary file and a rename, and document the race ([ADR-0010](adr/0010-writes-confined-to-the-project-root.md)) |
| MCP's protocol changed shape in version 2026-07-28 while clients still use 2025-11-25 | Support both, and check what each client speaks in M4.2 |
| Unsigned macOS and Windows binaries trigger Gatekeeper and SmartScreen warnings | Point users to Homebrew, Scoop, and winget; signing is in the backlog with its trigger |
| Doctrina changes its layout or its **Project details** shape | `sync-doctrina` refuses shapes it doesn't know, and the weekly pull request shows the change before it ships |
| A renamed Doctrina entry gets a new number and breaks users' notes | The sync reports renames, and the maintainer decides whether the number carries over ([ADR-0005](adr/0005-stable-entry-numbers.md)) |
