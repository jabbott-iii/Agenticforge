# ADR-0013 — No unsafe code, and prompts one line at a time

- **Status:** Accepted (the user asked on 2026-12-03 for no `unsafe` code unless absolutely
  necessary, and approved forbidding it everywhere the same day)
- **Date:** 2026-12-03

## Context

`unsafe` Rust turns off some of the compiler's memory-safety checks. The user asked for no
`unsafe` code unless absolutely necessary. Grimoire already set `unsafe_code = "forbid"` for the
whole workspace.

Two features would need `unsafe` without a third-party crate:

- a full-screen terminal interface, which puts the terminal in raw mode through the C library on
  Unix and the console API on Windows;
- opening files relative to a directory handle, which
  [ADR-0010](0010-writes-confined-to-the-project-root.md) works around.

Rust's standard library can tell whether standard input or output is a terminal
(`std::io::IsTerminal`) without `unsafe`.

## Decision

**Decision** (the user approved the default on 2026-12-03):

1. `unsafe_code = "forbid"` applies to every crate in the workspace. No exception exists; adding
   one needs a new record that shows why it is necessary.
2. Browsing uses line-by-line prompts: `agenticforge` prints the numbered list and reads a line of
   numbers, in any terminal, with no raw mode.
3. Output is plain text with no colors.

## Consequences

- Good: no memory-safety bugs from `unsafe` code in Agenticforge.
- Bad: no arrow-key navigation, search as you type, or colors. The backlog holds a full-screen
  interface, with its trigger.
- Follow-up: task M1.3 sets the lint; task M2.7 builds the prompt.

## Alternatives considered

- **Allow `unsafe` in one terminal module.** Rejected: line prompts meet the need.

## Revisit when

A feature can't be built without `unsafe`, or users ask for a full-screen interface.
