# ADR-0007 — Agents and MCP servers are modules of Markdown and first-party Rust

- **Status:** Accepted (the user said on 2026-12-03 that agents are modules that include both
  Markdown and any code they need, and approved this format in the blueprint the same day)
- **Date:** 2026-12-03

## Context

Beyond Doctrina's rules and skills, Agenticforge installs agents and MCP servers into a project,
and the user wants more of both added over time. An agent, called a subagent by some clients, is a
named set of instructions that a client runs as a separate assistant, often limited to some
tools. Clients store agents as Markdown with front matter (Claude Code, Cursor, Gemini CLI, and
Copilot) or as TOML (Codex). An MCP server is a program, so it needs code.

The user said agents are modules that include both Markdown and any code they need, such as a
tool the agent calls. [ADR-0002](0002-no-third-party-code.md) allows only first-party code, and
[ADR-0009](0009-one-published-package.md) ships one package.

## Decision

**Decision** (the user approved this format on 2026-12-03):

1. A **module** is one folder: `catalog/agents/<name>/` for an agent, or
   `catalog/mcp-servers/<name>/` for an MCP server.
2. Every module has a `README.md`, which `agenticforge show` prints, a `CHANGELOG.md`, and a
   `mod.rs` that describes it to the binary: its name, a one-line summary, the files it installs,
   and, for an agent, the clients whose tool limits can hold it.
3. An agent module also has `agent.md`, the agent's instructions with front matter, which the
   client bridges render for each client ([ADR-0004](0004-standard-conventions-for-any-llm.md)).
4. A module's code is Rust in its folder, compiled into the `agenticforge` binary. Code that an
   agent calls is served as MCP tools, by `agenticforge mcp <name>`
   ([ADR-0008](0008-mcp-over-stdio-in-the-binary.md)), and is registered with the client when the
   agent is installed.
5. `cargo xtask new agent <name>` and `cargo xtask new mcp-server <name>` scaffold a module, and
   `cargo xtask catalog` gives it the next number ([ADR-0005](0005-stable-entry-numbers.md)) and
   adds it to the generated index (tasks M2.2 and M4.3).
6. A module's installed content follows SemVer: a change to what it installs needs a version bump
   and a `CHANGELOG.md` entry.

## Consequences

- Good: adding a capability is one folder and one scaffold command, and CI checks every module
  the same way.
- Good: an agent ships with the tools it needs, and nothing extra must be downloaded.
- Bad: every module grows the one binary, whatever a user installs. The size is reported, not
  limited ([ADR-0014](0014-binary-size-tracked.md)).
- Bad: module code is Rust only, so contributors need Rust to add a server.
- Follow-up: task M4.3 builds the format and the scaffold; tasks M4.4, M4.5, and M4.8 add the
  first three modules.

## Alternatives considered

- **Agents as Markdown only.** Rejected by the user's answer: agents may need code.
- **A separate binary for each server**, as Grimoire built. Rejected: each binary would need its
  own release on every channel.
- **Scripts in another language**, such as shell or Python. Rejected: they would depend on what
  the user has installed, and Rust is the project's language.

## Revisit when

The binary's size or build time stops users from installing it, or a module needs code that
can't run inside the binary.
