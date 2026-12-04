# ADR-0014 — Binary size is tracked, not limited

- **Status:** Accepted (the user's answer on 2026-12-03)
- **Date:** 2026-12-03

## Context

The blueprint proposed a budget of 4 MiB for the release binary for `x86_64-unknown-linux-musl`.
The user answered that the size budget shouldn't be a hard limit once the application grows to
include many MCP servers and agents, which add to its size
([ADR-0007](0007-agent-and-mcp-server-modules.md)). The embedded Doctrina text was about 1.0 MB on
2026-12-03 (739 KB of rules and 292 KB of skills).

## Decision

**Decision** (the user chose this on 2026-12-03):

1. Binary size isn't a budget, and no check fails because of it.
2. The release dry run reports each target's binary size and the change from the last release in
   the workflow's summary (task M5.3), and the release notes include the sizes.

## Consequences

- Good: adding a module never needs a budget change.
- Bad: size can grow unnoticed unless someone reads the report.
- Follow-up: task M5.3.

## Alternatives considered

- **A hard limit of 4 MiB.** Rejected by the user.
- **A limit on the binary without its modules.** Rejected: the modules and the core are compiled
  together, so the split can't be measured.

## Revisit when

A channel rejects the package for its size, or users report that the download is too large.
