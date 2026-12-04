# ADR-0005 — Entry numbers never change and are never reused

- **Status:** Accepted (the user approved the proposed default on 2026-12-03)
- **Date:** 2026-12-03

## Context

The user asked that the rules and skills be individually numbered, so a user can type the numbers
of what they want copied. On 2026-12-03 Doctrina had 25 rules and 12 skills. Agenticforge adds
agents and MCP servers ([ADR-0007](0007-agent-and-mcp-server-modules.md)), and both catalogs
grow. If numbers followed alphabetical order, a new Doctrina rule would shift every number after
it, and a command such as `agenticforge add 19` in a script or a note would copy something else
after an update.

## Decision

**Decision** (the user approved the default on 2026-12-03):

1. One sequence of numbers, starting at 1, covers all four kinds: rules, skills, agents, and MCP
   servers. `agenticforge list` shows the entries grouped by kind, each with its number.
2. An entry gets the next free number when it first appears in the catalog. Its number never
   changes.
3. When an entry leaves the catalog, its number is retired and never given to another entry.
   `agenticforge add` of a retired number says which entry it belonged to and that it was
   removed.
4. A register file in `catalog/`, which only `cargo xtask` commands write, maps every number to its
   kind and name (task M2.2). When Doctrina renames an entry, the sync reports it, and the
   maintainer decides whether the new name keeps the old number.
5. The numbers are part of the public API (`docs/05-release.md`).

## Consequences

- Good: a number means the same entry in every release, so instructions such as "run
  `agenticforge add 19`" stay correct.
- Good: one sequence is the simplest thing to type: no prefixes or ranges.
- Bad: numbers aren't alphabetical, and kinds can interleave as entries are added. The grouped
  listing hides this.
- Bad: a retired number leaves a gap.
- Follow-up: task M2.2 builds the register and its check.

## Alternatives considered

- **Number by position at run time.** Rejected: numbers would shift between releases.
- **A fixed range for each kind**, such as rules from 1 to 199. Rejected: any fixed range can
  fill up, and moving a kind to a new range would break its numbers.
- **Letter prefixes**, such as `R19`. Rejected: the user asked for numbers.

## Revisit when

The register reaches 9,999 entries, or users report that the order of the listing makes entries
hard to find.
