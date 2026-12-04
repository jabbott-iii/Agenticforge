# Subsystem: `modules`

A module is an agent or an MCP server that Agenticforge ships: one folder of Markdown and
first-party Rust under `catalog/agents/` or `catalog/mcp-servers/`, compiled into the binary
([ADR-0007](../adr/0007-agent-and-mcp-server-modules.md)). Modules are how Agenticforge grows:
adding a capability is adding a folder. Nothing here is built yet: tasks M4.3, M4.7, and M4.8
build it.

## Why modules in one binary

The user asked that agents include both Markdown and any code they need, and that more agents and
MCP servers be added over time. Compiling each module into the one binary means installing a
module never downloads anything, an agent's tools are always the same version as the agent, and
every module goes through the same checks. The cost is a larger binary, which is reported and not
limited ([ADR-0014](../adr/0014-binary-size-tracked.md)), and Rust as the only language for module
code.

## The folder

```text
catalog/agents/<name>/
  agent.md        # the agent's instructions, with front matter (agents only)
  README.md       # for people: what it does, what it may touch, its tools; `show` prints it
  CHANGELOG.md    # one section per version
  mod.rs          # describes the module, and holds its code or declares its submodules
catalog/mcp-servers/<name>/
  README.md, CHANGELOG.md, mod.rs
```

`<name>` is 1 to 64 characters of `[a-z0-9-]`, with no leading, trailing, or double hyphen, the
Agent Skills rule for names, so it is valid in every client's file and tool names.

## `mod.rs`

Planned in M4.3. Each module exports one description, which the generated `src/modules.rs`
gathers:

```rust
pub const MODULE: Module = Module {
    name: "security-reviewer",
    version: "0.1.0",
    summary: "Reviews code and changes for security vulnerabilities, reading only",
    kind: ModuleKind::Agent {
        tools: &[Tool::Read, Tool::Search, Tool::Mcp("secret-scan")],
        // Clients whose own settings can hold the agent to `tools` (see clients.md)
        clients: &[Client::ClaudeCode, Client::Cursor, Client::GeminiCli, Client::Copilot],
    },
    server: Some(server), // the MCP tools this module serves, if any
};
```

The exact types are settled in M4.3 and recorded here.

## `agent.md`

The agent's instructions, in Markdown, with front matter that `xtask` reads and the client
bridges render ([`clients.md`](clients.md)):

```markdown
---
name: security-reviewer
description: Reviews code and changes for security vulnerabilities. Use it before merging.
---

You are a security reviewer. …
```

Only `name` and `description` are written in `agent.md`; the tools come from `mod.rs`, so one list
drives every client's rendering.

## Code and MCP tools

A module's code serves MCP tools through the runtime in [`mcp.md`](mcp.md). `agenticforge mcp
<name>` runs the module's server. When an agent with tools is installed, its server is
registered with each client as well, and the agent's tool list names those tools.

## Scaffolding

`cargo xtask new agent <name>` and `cargo xtask new mcp-server <name>` write the folder from
templates in `xtask/templates/`, then run `cargo xtask catalog` so the module gets the next number
(M4.3).

## The first modules

| Module | Kind | Code | Task |
| --- | --- | --- | --- |
| `doctrina` | MCP server | tools to list and read the embedded rules and skills | M4.4 |
| `roadmap` | MCP server | tools to read a project's roadmap and decision records | M4.5 |
| `security-reviewer` | agent | a `secret-scan` MCP tool that finds credentials in files, by their known prefixes and shapes | M4.8 |

`security-reviewer`'s instructions start from Grimoire's
`catalog/agents/security-reviewer/agent.md` as it stands at commit `700d685`, before task M1.1
deletes it. Its tool limits are checked again for each client in M4.7.

## Invariants

1. Every module folder has `README.md`, `CHANGELOG.md`, and `mod.rs`, and an agent also has
   `agent.md`.
2. The name in `mod.rs`, the folder name, and `agent.md`'s `name` are the same.
3. A module's version in `mod.rs` matches the newest section of its `CHANGELOG.md`.
4. A change to what a module installs comes with a version bump.
5. An agent is installed only for the clients its `mod.rs` lists.

## Tests

| Invariant | Test |
| --- | --- |
| 1 to 3 | a unit test over every module in the generated index (M4.3) |
| 4 | `cargo xtask catalog --check --base origin/main` in CI, which compares each changed module's version with the base (M4.3) |
| 5 | end-to-end tests that install an agent into fixture projects for each client (M4.7) |
| each tool | unit tests for every argument and every error, and an MCP conversation test (M4.4, M4.5, M4.8) |
