# ADR-0018 — A project uses a client when it has one of the client's markers

- **Status:** Accepted (the user's choice on 2026-12-06, in task M2.6). Antigravity and its markers
  replace Gemini CLI and its own, from [ADR-0020](0020-antigravity-replaces-gemini-cli.md).
- **Date:** 2026-12-06

## Context

[ADR-0004](0004-standard-conventions-for-any-llm.md) (standard conventions for any LLM) writes a
standard layout for every project, plus a bridge for each client the project uses whose own
locations differ. Its decision says that a project uses a client "when the client's folder
already exists (`.claude/`, `.codex/`, `.cursor/`, `.gemini/`, or `.github/`) or when `--client`
names it". `docs/subsystems/clients.md`, written the same day, used marker files instead, so the
two disagreed from the start. Task M2.6 builds the detection, so it had to pick one.

Two of those folders don't show that a project uses the client:

- **`.claude/`** is where the standard layout puts every rule, `.claude/rules/<name>.md`, for
  every project. A project with no `.claude/` before its first `add` would have one after it, so
  its second `add` would switch on Claude Code's skill bridge, `.claude/skills/<name>/`, which the
  first didn't write. The same command would plan different files depending on how often it had
  run.
- **`.github/`** holds workflows, issue forms, and `CODEOWNERS` in most repositories on GitHub,
  whether or not anyone uses GitHub Copilot. From task M4.7, Copilot's bridge writes agents to
  `.github/agents/`.

On 2026-12-06 the clients' documentation was read again (CC-MEM, CODEX-AGENTS, CURSOR-SKILLS,
GEMINI-CONTEXT, COPILOT-INSTR, and the other entries in `docs/specs.md`). It names project files
that only the user or the client creates: Claude Code reads `CLAUDE.md`, `.claude/CLAUDE.md`, and
`CLAUDE.local.md`, and its settings are `.claude/settings.json` and `.claude/settings.local.json`;
Codex reads `AGENTS.override.md` before `AGENTS.md`, and its project configuration is in
`.codex/`; Gemini CLI reads `GEMINI.md` and keeps its settings in `.gemini/`; and Copilot reads
`.github/copilot-instructions.md`, `.github/instructions/`, `.github/agents/`, and
`.github/skills/`.

## Decision

**Decision** (the user chose markers, recorded in a new record, on 2026-12-06):

1. A project uses a client when it has at least one of the client's markers, or when `--client`
   names it (task M2.7):

   | Client | Markers |
   | --- | --- |
   | Claude Code | `CLAUDE.md`, `CLAUDE.local.md`, `.claude/CLAUDE.md`, `.claude/settings.json`, `.claude/settings.local.json` |
   | Codex | `.codex/`, `AGENTS.override.md` |
   | Cursor | `.cursor/` |
   | Gemini CLI | `.gemini/`, `GEMINI.md` |
   | GitHub Copilot | `.github/copilot-instructions.md`, `.github/instructions/`, `.github/agents/`, `.github/skills/` |

2. A marker is a file or folder that the user or the client creates. Agenticforge never writes
   one, except as a bridge for a client the project already uses: `.codex/`, `.gemini/`, and
   `.github/agents/` are written only for Codex, Gemini CLI, and Copilot.
3. A marker counts only under its exact name, in the same case, on every operating system. A
   marker that is a symbolic link counts, and isn't followed; a marker inside a folder that is a
   symbolic link doesn't count, because Agenticforge never looks through one
   ([ADR-0010](0010-writes-confined-to-the-project-root.md), writes confined to the project
   root).
4. The rest of ADR-0004 stands: the standard layout, the bridges, and the `AGENTS.md` block.

## Consequences

- Good: the files a command plans depend only on the project as the user made it and on
  `--client`, never on what an earlier `add` wrote.
- Good: a repository on GitHub doesn't count as using Copilot only because it has workflows.
- Good: the record of installed entries (task M2.7) keeps the set of clients, so a client found
  once stays.
- Bad: a project that uses a client but has none of its markers yet, such as a fresh checkout
  used only with Claude Code's defaults, gets no bridge until the user passes `--client` or adds
  a marker. The standard layout still reaches that client through `AGENTS.md`, except Claude Code
  when a `CLAUDE.md` exists, and that case has a marker.
- Bad: a marker that a client stops using, or a new one it starts reading, needs a change here.
- Follow-up: `--client` in task M2.7; the bridges for MCP servers and agents in tasks M4.6 and
  M4.7 use the same detection.

## Alternatives considered

- **ADR-0004's folders, as written.** Rejected: `.claude/` is created by Agenticforge itself, so
  the skill bridge would appear only from the second `add`, and `.github/` is in nearly every
  repository on GitHub.
- **Ask the user which clients they use on every `add`.** Rejected: the prompt already asks for
  numbers and a confirmation, and `--client` covers a project with no marker.
- **Write every bridge for every project.** Rejected: it fills projects with folders for clients
  they don't use, which ADR-0004 avoided.

## Revisit when

A client's documentation drops one of these markers or adds a project file of its own, or a user
reports a project whose client Agenticforge didn't find.
