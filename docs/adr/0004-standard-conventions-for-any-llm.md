# ADR-0004 — Standard conventions, so any LLM coding agent can use what Agenticforge installs

- **Status:** Accepted (the user asked on 2026-12-03 that Agenticforge work with any LLM through
  standard conventions, and approved this layout in the blueprint the same day). Which clients a
  project uses is decided by markers instead of folders, from
  [ADR-0018](0018-clients-detected-by-markers.md), and Antigravity replaces Gemini CLI among the
  clients, from [ADR-0020](0020-antigravity-replaces-gemini-cli.md).
- **Date:** 2026-12-03

## Context

The user asked that Agenticforge be compatible with any large language model (LLM) coding agent,
and that every agent can work with it through standard conventions. Three conventions are shared
across clients:

- **`AGENTS.md`**, a Markdown file at the repository root with instructions for coding agents.
  Its site listed 23 supporting tools on 2026-11-16, including Codex, Cursor, Gemini CLI,
  GitHub Copilot, Zed, Aider, and Windsurf.
- **Agent Skills**, an open format in which a skill is a folder with a `SKILL.md` file. Its
  specification doesn't fix where skills live, but calls `<project>/.agents/skills/` "a
  widely-adopted convention for cross-client skill sharing".
- **MCP**, for tools that a separate program serves.

The clients differ in what they read. As Grimoire's register recorded on 2026-11-16 and
2026-11-17 (now `docs/specs.md`):

| Client | Instructions | Skills | Agents | MCP servers |
| --- | --- | --- | --- | --- |
| Claude Code | `CLAUDE.md`, `.claude/rules/`; `AGENTS.md` only when no `CLAUDE.md` exists | `.claude/skills/` | `.claude/agents/` | `.mcp.json` |
| Codex | `AGENTS.md` | `.agents/skills/` | `.codex/agents/*.toml`, limited only by feature switches | `.codex/config.toml` |
| Cursor | `AGENTS.md`, `CLAUDE.md`, `.cursor/rules/*.mdc` | `.agents/skills/`, `.claude/skills/` | `.cursor/agents/`, `.claude/agents/` | `.cursor/mcp.json` |
| Gemini CLI | `GEMINI.md`, or `AGENTS.md` when `context.fileName` names it | `.agents/skills/` | `.gemini/agents/` (preview) | `.gemini/settings.json` |
| GitHub Copilot | `AGENTS.md`, `.github/copilot-instructions.md` | `.agents/skills/`, `.claude/skills/`, `.github/skills/` | `.github/agents/*.agent.md`; VS Code also reads `.claude/agents/` | `.mcp.json` |

Doctrina's own adoption steps copy a rule into `.claude/rules/`, and tell an agent that doesn't
read that folder to name the rules in `AGENTS.md`. Doctrina's skills refer to rules by that path;
for example, `build-roadmap-and-docs` edits "the copy of `roadmap-and-docs.md` in
`.claude/rules/`".

## Decision

**Decision** (the user approved this layout on 2026-12-03):

1. **A standard layout, always written**, in the project's root folder:

   | Kind | Location | Who reads it |
   | --- | --- | --- |
   | Rules | `.claude/rules/<name>.md` | Claude Code, natively; every other agent through the `AGENTS.md` block |
   | Skills | `.agents/skills/<name>/` | Codex, Cursor, Gemini CLI, and Copilot |
   | Agents | `.claude/agents/<name>.md` | Claude Code, Cursor, and Copilot in VS Code |
   | MCP servers | `.mcp.json` | Claude Code and Copilot |
   | All of them | a block in `AGENTS.md` that Agenticforge manages | every agent that reads `AGENTS.md` |

   The `AGENTS.md` block names each installed rule with its path and the files its `paths` front
   matter scopes it to, each skill, each agent, and each MCP server with the command that starts
   it. It tells the agent to read every rule before planning, as Doctrina's own `AGENTS.md`
   does. Text outside the block is never changed.
2. **Bridges**, written for a client the project uses, put an entry where that client reads
   instead:

   | Client | Bridge |
   | --- | --- |
   | Claude Code | skills in `.claude/skills/<name>/` |
   | Codex | MCP servers in `.codex/config.toml`; agents in `.codex/agents/<name>.toml`, only for an agent whose module says Codex's feature switches keep its limits |
   | Cursor | MCP servers in `.cursor/mcp.json` |
   | Gemini CLI | MCP servers and `context.fileName` in `.gemini/settings.json`; agents in `.gemini/agents/<name>.md` |
   | GitHub Copilot | agents in `.github/agents/<name>.agent.md` |

   A project uses a client when the client's folder already exists (`.claude/`, `.codex/`,
   `.cursor/`, `.gemini/`, or `.github/`) or when `--client` names it.
3. **Any other agent** gets the standard layout and the `AGENTS.md` block, and `agenticforge add`
   prints the exact command that registers each MCP server, for clients whose configuration
   Agenticforge doesn't write.
4. **Project folders only.** Agenticforge writes only inside the folder it runs in, never in a
   user's home folder, such as `~/.claude/` or `~/.codex/`.
5. Every location in these tables is checked against its primary source again before the code
   that writes it (tasks M2.6, M4.6, and M4.7), and `docs/subsystems/clients.md` keeps the
   current table.

## Consequences

- Good: any agent that reads `AGENTS.md` can find and follow what was installed, with no
  client-specific code.
- Good: rules keep one copy, in the place Doctrina's skills expect, so a user fills in each
  rule's **Project details** once.
- Bad: a skill has two copies when the project uses Claude Code, because Claude Code doesn't read
  `.agents/skills/`. Skills have no **Project details**, so `agenticforge update` keeps the
  copies identical.
- Bad: a rule's `paths` scope works natively only in Claude Code. Other agents rely on the
  `AGENTS.md` block telling them the scope.
- Bad: Claude Code ignores `AGENTS.md` when a `CLAUDE.md` exists. It still reads the rules,
  skills, agents, and MCP servers from its own locations, so it loses nothing it needs.
- Follow-up: tasks M2.6 (rules, skills, and the block), M4.6 (MCP servers), and M4.7 (agents).

## Alternatives considered

- **Only Claude Code and Codex**, the two clients Doctrina targets. Rejected: the user asked for
  any LLM.
- **Rules in `.agents/rules/`**, a folder no client claims. Rejected: Doctrina's skills refer to
  `.claude/rules/`, and no client reads `.agents/rules/` natively.
- **Each client's native rule format**, such as Cursor's `.mdc` files and Copilot's
  `.instructions.md` files. Rejected for now: it doubles every rule, and the copies' **Project
  details** would drift apart. The backlog holds it, with its trigger.
- **User-level installs.** Rejected: a project's agents should travel with the project.

## Revisit when

A client named here stops reading a location in the tables, or a user reports an agent that reads
none of `AGENTS.md`, `.claude/rules/`, or its own bridge.
