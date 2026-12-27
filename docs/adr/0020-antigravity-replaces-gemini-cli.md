# ADR-0020 — Antigravity replaces Gemini CLI as a supported client

- **Status:** Accepted (the user's choice on 2026-12-27, after the checks in the clients for task
  M4.6)
- **Date:** 2026-12-27

## Context

[ADR-0004](0004-standard-conventions-for-any-llm.md) (standard conventions for any LLM) names five
clients whose own locations Agenticforge writes to, and
[ADR-0018](0018-clients-detected-by-markers.md) (clients detected by markers) lists the files that
show that a project uses each one. One of the five is Google's Gemini CLI.

On June 18, 2026, Google stopped serving Gemini CLI to its Google AI Pro, Ultra, and free personal
plans, and [moved them to Antigravity CLI](https://developers.googleblog.com/en/an-important-update-transitioning-gemini-cli-to-antigravity-cli/),
whose command is `agy`. Gemini CLI still works with a Gemini Code Assist Standard or Enterprise
license and with a paid API key. Asked on 2026-12-27 whether to add Antigravity as a sixth client,
the user chose to support it instead of Gemini CLI.

Antigravity reads other files than Gemini CLI does. Its documentation, and Antigravity CLI 1.6.4,
gave these locations in a project on the same day (the ANTIGRAVITY entries in
[`docs/specs.md`](../specs.md)):

| Kind | Where Antigravity reads it |
| --- | --- |
| Instructions | `AGENTS.md` and `GEMINI.md`, in the folder it starts in and each folder above it, up to the root of the Git repository |
| Skills | `.agents/skills/` |
| Agents | `.agents/agents/`, and not `.claude/agents/` |
| MCP servers | `.agents/mcp_config.json`, and neither `.mcp.json` nor `.gemini/settings.json` |

## Decision

**Decision** (the user chose the first point on 2026-12-27; the others apply ADR-0004 and ADR-0018
to it):

1. Antigravity takes Gemini CLI's place among the five clients. `--client` takes `antigravity`, and
   no longer `gemini-cli`.
2. Its markers are `GEMINI.md`, `.agents/mcp_config.json`, `.agents/rules/`, `.agents/agents/`, and
   `.agent/`, an older name for `.agents/` that Antigravity still reads. `.agents/` itself isn't a
   marker, because the standard layout puts every skill in `.agents/skills/`. Neither is
   `.gemini/`, which holds Gemini CLI's settings.
3. Its bridges are MCP servers in `.agents/mcp_config.json` and, from task M4.7, agents in
   `.agents/agents/<name>.md`. It needs none for `AGENTS.md` or for skills, which it reads where
   the standard layout puts them.
4. Agenticforge writes nothing in `.gemini/`. The bridge that added `AGENTS.md` to Gemini CLI's
   `context.fileName` goes, with the kind of edit that only it used.

## Consequences

- Good: Agenticforge supports the Google client that personal plans can use.
- Good: every entry that `add` puts in a client's configuration file is now in the record of
  installed entries, so `agenticforge remove` takes out all of them. The bridge to `AGENTS.md`
  stayed behind.
- Bad: someone who still uses Gemini CLI gets only what it reads by itself: skills in
  `.agents/skills/`, and `AGENTS.md` if they name it in `context.fileName`. They add the MCP
  servers by hand.
- Bad: it is a breaking change, because `--client gemini-cli` and the entries in
  `.gemini/settings.json` are part of the public API. No release had them: nothing has been
  published yet.
- Bad: a project whose record lists `gemini-cli`, which only a build of this repository could have
  written, is refused until someone takes that name out of `.agenticforge/installed`.
- Bad: Antigravity starts a server in the folder that it was started in itself, as Claude Code and
  Codex do, so `roadmap` finds a project only when Antigravity is started in its root.
- Follow-up: task M4.9 makes this change, and task M4.7 adds the agents.

## Alternatives considered

- **Antigravity as a sixth client, beside Gemini CLI.** Not chosen: the user asked for Antigravity
  instead. It would have kept Gemini CLI for the plans that still have it, at the cost of one more
  client whose formats need checking.
- **`gemini-cli` as another name for `antigravity`.** Rejected: they are two programs that read
  different files, so a script that asks for `gemini-cli` should fail instead of getting files that
  Gemini CLI never reads.
- **`.gemini/` as a marker.** Rejected: it would count a project that uses only Gemini CLI. A
  project with a `GEMINI.md` does count, because Antigravity reads that file.
- **Rules in `.agents/rules/`, which Antigravity reads by itself.** ADR-0004 rejected that folder
  because Doctrina's skills refer to `.claude/rules/` and no client read it. The first reason
  still holds, and Antigravity's files there need front matter of their own, with a `trigger`, so
  they would be a second copy of every rule. Rules in each client's native format stay in the
  roadmap's backlog.

## Revisit when

Antigravity reads `.mcp.json`, stops reading `AGENTS.md` or `.agents/skills/`, or documents a
variable for the project's folder; or someone who still has Gemini CLI asks for it.
