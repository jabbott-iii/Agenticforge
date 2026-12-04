# ADR-0001 — Agenticforge replaces Grimoire

- **Status:** Accepted (the user's request on 2026-12-03)
- **Date:** 2026-12-03

## Context

This repository held Grimoire: a catalog of AI-agent assets (rules, skills, agents, tools, and MCP
servers) and a Rust CLI, `grimoire`, that installed them for six AI coding clients. By
2026-12-03 Grimoire had about 45,900 lines of Rust in 11 crates, and its `Cargo.lock` listed 256
third-party packages. Its catalog held its own assets, not the rules and skills of Doctrina, the
maintainer's library of portable rules and skills for coding agents
(<https://github.com/jabbott-iii/Doctrina>).

On 2026-12-03 the maintainer deleted Grimoire's documents (commit `700d685`) and asked for the
project to be recreated as Agenticforge:

- a CLI that lets a user browse Doctrina's rules and skills, each under a number, and copy the
  ones whose numbers they type into the folder they are in;
- MCP servers and agents that it also installs into a project, with more added over time;
- rules and skills that follow Doctrina as it changes;
- only first-party code ([ADR-0002](0002-no-third-party-code.md));
- still in Rust, compatible with any LLM coding agent
  ([ADR-0004](0004-standard-conventions-for-any-llm.md)).

The Model Context Protocol (MCP) is the open protocol through which an AI client calls tools
that a separate program, an MCP server, provides.

## Decision

Agenticforge is one Rust CLI, `agenticforge`, that:

1. embeds Doctrina's rules and skills, and its own agent and MCP server modules;
2. lists every entry under a number that never changes ([ADR-0005](0005-stable-entry-numbers.md));
3. copies the entries whose numbers the user types into the project in the current folder, in
   the locations that AI coding agents read ([ADR-0004](0004-standard-conventions-for-any-llm.md));
4. updates the copies when a newer release carries a newer Doctrina
   ([ADR-0006](0006-embedded-doctrina.md)).

Grimoire's code is removed (task M1.1) and not carried forward. Its designs remain readable in
Git history and may be reused when a task rebuilds the same part with first-party code.

Grimoire's other asset kinds are dropped: hooks and tools as separate binaries, bundles (named
sets of assets), version ranges and a lock file per asset, and the generated Claude Code plugin
marketplace.

## Consequences

- Good: one small product with one job, which a user learns from `agenticforge list`.
- Good: Doctrina stays the single source of the rules and skills; Agenticforge only distributes
  them.
- Bad: none of Grimoire's 45,900 lines is reused as is, because each depends on third-party
  crates. The roadmap rebuilds what Agenticforge needs from M1 on.
- Bad: users of `grimoire` lose the dropped asset kinds. No release of Grimoire was published,
  so no user depends on them.
- Follow-up: task M1.1 removes the code; task M1.8 rewrites the community files.

## Alternatives considered

- **Keep Grimoire and add Doctrina as a source.** Rejected: Grimoire's 256 third-party packages
  conflict with [ADR-0002](0002-no-third-party-code.md), and its version-resolution machinery
  is more than copying Markdown files by number needs.
- **Replace the crates one at a time.** Rejected: the product changes shape, so most of the
  crates would be replaced rather than kept.

## Revisit when

A user asks for one of the dropped asset kinds, or for a Grimoire feature that the roadmap's
backlog doesn't hold.
