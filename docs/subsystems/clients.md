# Subsystem: `clients`

Where each kind of entry goes, so that any LLM coding agent can use it: a standard layout that
every agent can follow through `AGENTS.md`, Agent Skills, and MCP, plus bridges for the five
clients whose own locations differ ([ADR-0004](../adr/0004-standard-conventions-for-any-llm.md),
standard conventions for any LLM). This module turns entries into a plan of changes for
[`install.md`](install.md) to check and apply. Nothing here is built yet: tasks M2.6, M4.6, and
M4.7 build it.

## Why a standard layout plus bridges

No single file is read by every client, but `AGENTS.md` comes close: in November 2026 its site
listed 23 supporting tools. `.agents/skills/` is Agent Skills' cross-client convention, and MCP
is shared by every client named here. Writing those first serves agents Agenticforge has never
heard of. Bridges then cover the clients that read elsewhere, so each of them loads entries
natively. Rules keep the one location Doctrina's own skills expect, `.claude/rules/`, and keep
one copy, so a user fills in **Project details** once. What this trades away: a rule's `paths`
scope works natively only in Claude Code, and other agents rely on the `AGENTS.md` block to tell
them the scope.

## Which clients a project uses

When `add` runs, a client counts as used if the project has one of its markers, or if `--client`
names it. Markers are files a user or the client creates, never ones Agenticforge writes, so a
first `add` doesn't switch on a bridge by itself:

| Client | `--client` | Markers |
| --- | --- | --- |
| Claude Code | `claude-code` | `CLAUDE.md`, `.claude/settings.json`, `.claude/settings.local.json` |
| Codex | `codex` | `.codex/` |
| Cursor | `cursor` | `.cursor/` |
| Gemini CLI | `gemini-cli` | `.gemini/`, `GEMINI.md` |
| GitHub Copilot | `copilot` | `.github/copilot-instructions.md`, `.github/instructions/`, `.github/agents/`, `.github/skills/` |

The record of installed entries keeps the set of clients, and later commands add to it, never
remove from it (removing a client is in the backlog). The markers are to check in M2.6.

## The layout

Planned. Each row names the register entries in [`docs/specs.md`](../specs.md) it relies on, which
the task checks again before writing the code.

| Kind | Standard location | Bridges | Register | Task |
| --- | --- | --- | --- | --- |
| Rule | `.claude/rules/<name>.md`, copied as is | none | CC-MEM, AGENTSMD | M2.6 |
| Skill | `.agents/skills/<name>/`, copied as is | Claude Code: `.claude/skills/<name>/` | SKILLS, CC-SKILL, CODEX-SKILLS, CURSOR-SKILLS, GEMINI-SKILLS, COPILOT-SKILLS | M2.6 |
| Agent | `.claude/agents/<name>.md` | Copilot: `.github/agents/<name>.agent.md`; Gemini CLI: `.gemini/agents/<name>.md`; Codex: `.codex/agents/<name>.toml`, only if the module lists Codex | CC-AGENT, CURSOR-AGENTS, COPILOT-AGENTS, GEMINI-AGENTS, CODEX-SUBAGENTS | M4.7 |
| MCP server | `.mcp.json` | Codex: `.codex/config.toml`; Cursor: `.cursor/mcp.json`; Gemini CLI: `.gemini/settings.json` | CC-MCP, COPILOT-MCP, CODEX-CONFIG, CURSOR-MCP, GEMINI-SETTINGS | M4.6 |
| All | the managed block in `AGENTS.md` | Gemini CLI: `"AGENTS.md"` added to `context.fileName` in `.gemini/settings.json` | AGENTSMD, GEMINI-CONTEXT | M2.6 |

## The `AGENTS.md` block

The block tells any agent what is installed and how to use it. A sketch; M2.6 settles the
wording:

```markdown
<!-- agenticforge:begin -->
## Installed by Agenticforge

Read every rule below before you plan, edit, or run project checks. A rule with "Applies to"
patterns applies only when your work touches a file that matches one of them.

| Rule | File | Applies to |
| --- | --- | --- |
| `writing` | `.claude/rules/writing.md` | every file |
| `rust` | `.claude/rules/rust.md` | `**/*.rs`, `**/Cargo.toml`, … |

Skills are in `.agents/skills/`: `next-task`, `fix-doc-drift`.
Agents: `security-reviewer`, in `.claude/agents/security-reviewer.md`.
MCP servers: `doctrina`, started with `agenticforge mcp doctrina`.
<!-- agenticforge:end -->
```

The "Applies to" patterns come from each rule's `paths` front matter.

## Rendering an agent

One agent module renders a file for each client it allows ([`modules.md`](modules.md)). The tool
list in `mod.rs` maps to each client's own tool names; the mapping is settled in M4.7, after the
names are checked:

| Client | Front matter written | How tools are limited |
| --- | --- | --- |
| Claude Code (also read by Cursor and Copilot in VS Code) | `name`, `description`, `tools`, and `readonly` for Cursor, which Claude Code ignores as an unknown field | `tools` lists only the allowed tools; Cursor's `readonly` |
| GitHub Copilot | `name`, `description`, `tools` | `tools` |
| Gemini CLI | `name`, `description`, `tools` | `tools` |
| Codex | TOML: `name`, `description`, `developer_instructions`, and `features.*` switches | feature switches only, so most limits can't hold, and the module decides |

## MCP server entries

Every entry starts the same command, `agenticforge mcp <name>`, found on the user's `PATH`. The
key is the module's name. An existing entry with that key that Agenticforge didn't write is a
conflict ([`install.md`](install.md)).

| File | Entry, as planned |
| --- | --- |
| `.mcp.json` | `"mcpServers": { "<name>": { "command": "agenticforge", "args": ["mcp", "<name>"] } }` |
| `.codex/config.toml` | a `[mcp_servers.<name>]` table with `command` and `args` |
| `.cursor/mcp.json` | `"mcpServers": { "<name>": { "type": "stdio", "command": …, "args": … } }` |
| `.gemini/settings.json` | `"mcpServers": { "<name>": { "command": …, "args": … } }` |

A server that reads the project, such as `roadmap`, also needs the project root. Each client
passes it differently, for example `${CLAUDE_PROJECT_DIR:-.}` in Claude Code's arguments, Codex's
`cwd` key, and `${workspaceFolder}` in Cursor's. M4.6 checks each one and records the choice here.
For a client Agenticforge doesn't write, `add` prints the command and its arguments.

## Invariants

1. Every installed entry appears in the `AGENTS.md` block, and the block lists nothing that isn't
   installed.
2. A bridge is written only for a client the project uses.
3. An agent is written only for the clients its module lists.
4. Configuration entries that Agenticforge didn't write are never changed.
5. Every path and key in the layout matches the register entry it cites, as last checked.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | end-to-end tests that compare the block with the record after `add`, `update`, and `remove` (M2.7, M3.3) |
| 2, 3 | end-to-end tests on a fixture project for each client, and for none (M2.6, M4.7) |
| 4 | unit tests on configuration files that hold other servers and settings, which must come back unchanged (M4.6) |
| 5 | a review step: each task that changes the layout updates `docs/specs.md` in the same change |
