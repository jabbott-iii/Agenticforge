# ADR-0006 — Doctrina is embedded from a pinned commit, and updates keep each rule's Project details

- **Status:** Accepted (the user approved the proposed default on 2026-12-03)
- **Date:** 2026-12-03

## Context

The user asked that Agenticforge update its rules and skills in line with Doctrina. Doctrina is
first party (`https://github.com/jabbott-iii/Doctrina`) and changes often: on 2026-12-03 its
`main` was at commit `d115223`, and this repository's own adopted copies of `rust.md`,
`commits.md`, and five skills already differed from it.

Fetching Doctrina at run time would need HTTPS, and Rust's standard library has no Transport
Layer Security (TLS). `dependencies.md` treats a homemade TLS implementation as impossible to
write safely, and [ADR-0002](0002-no-third-party-code.md) approves no exceptions.

Each Doctrina rule has a **Project details** section, which a repository fills in when it adopts
the rule; the rest of the rule is general text. Doctrina's own `AGENTS.md` says a copy matches
its source everywhere except **Project details**. Skills have no **Project details**.

## Decision

**Decision** (the user approved the default on 2026-12-03):

1. Each release embeds Doctrina's `rules/*.md` and `skills/<name>/` from one recorded commit, in
   `catalog/doctrina/`. Agenticforge makes no network requests at run time.
2. `cargo xtask sync-doctrina` copies a Doctrina checkout into `catalog/doctrina/` and records
   its commit (task M2.1). CI checks that the copy matches the recorded commit.
3. A scheduled workflow checks Doctrina's `main` every week and opens a pull request when it has
   changed (task M3.4). Each merged sync ships in the next release.
4. `agenticforge update` brings a project's copies to the binary's version (tasks M3.1 and M3.2).
   For a rule, it replaces the general text and keeps the values in the project's
   **Project details** section; a value Doctrina adds arrives as its `[FILL IN: …]` placeholder.
   For a skill, it replaces the folder, unless the project changed it, in which case it asks
   first.

## Consequences

- Good: no network code, so no TLS and no exception.
- Good: a release is reproducible: the same version always installs the same text.
- Good: users keep the values they filled in when the general text changes.
- Bad: a Doctrina change reaches users only with a release, at least a week later unless the
  maintainer syncs by hand.
- Bad: the merge depends on Doctrina's section shape. A rule whose **Project details** section
  can't be found is reported, not changed.
- Follow-up: tasks M2.1, M3.1, M3.2, and M3.4.

## Alternatives considered

- **Fetch Doctrina at run time over HTTPS.** Rejected: it needs third-party TLS or a call to a
  program such as `git` or `curl`, which would be a dependency on whatever is installed.
- **Read a local Doctrina checkout at run time.** Deferred to the backlog: it needs no network,
  but most users have no checkout.
- **Replace rules whole.** Rejected: it would erase every value the user filled in.

## Revisit when

Users ask for Doctrina changes sooner than releases deliver them, or Doctrina changes the shape of
its **Project details** sections.
