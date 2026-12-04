# ADR-0015 — Plan and document Agenticforge with the roadmap-and-docs document set

- **Status:** Accepted (the user approved the proposed default on 2026-12-03)
- **Date:** 2026-12-03

## Context

The repository adopted Doctrina's `roadmap-and-docs.md` rule on 2026-11-24, for Grimoire. On
2026-12-03 the maintainer deleted Grimoire's documents (commit `700d685`) and asked for the
documents of Agenticforge to be built with the rule's `build-roadmap-and-docs` skill.

## Decision

**Decision** (the user approved the default on 2026-12-03):

1. **Core documents:** all six, `docs/00-overview.md` to `docs/05-release.md`.
2. **Roadmap:** `docs/roadmap.md`, with milestones M1 to M6 planned in full up to v0.1.0, a
   backlog after them, and free-form exit criteria instead of gates.
3. **Decision log:** one file per record in `docs/adr/`, numbered again from ADR-0001.
4. **Specs:** one file for each part in `docs/subsystems/`, and the package's crate docs.
5. **Register of external formats:** `docs/specs.md`, as `AGENTS.md` requires. Entries from
   Grimoire's register that Agenticforge relies on carry over with their original check dates,
   and each is checked again by the task that relies on it.
6. **User reference:** `docs/cli.md`, from task M2.3.
7. **Feature list:** none. The README says what users get.

## Consequences

- Good: a new contributor, human or agent, finds what is built, what is next, and why, in the
  places the rule describes.
- Bad: the documents describe a product that doesn't exist yet, so every sentence about it names
  the task that builds it, until that task is done.
- Follow-up: every task updates the documents it affects, as "Documentation" in `AGENTS.md` says.

## Alternatives considered

- **Keep Grimoire's record numbers.** Rejected: those records decided Grimoire's design, which
  Agenticforge replaces.

## Revisit when

The maintainer asks for gates, a feature list, or diagrams.
