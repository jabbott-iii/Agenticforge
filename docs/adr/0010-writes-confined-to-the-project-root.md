# ADR-0010 — Writes stay inside the project root and never follow a symbolic link

- **Status:** Accepted (approved in the blueprint on 2026-12-03)
- **Date:** 2026-12-03

## Context

`agenticforge` writes into the project in the current folder ([ADR-0004](0004-standard-conventions-for-any-llm.md)).
A project is hostile input: it may come from someone else, and a symbolic link (symlink), a file
that points to another path, can send a write to `.claude/rules/rust.md` somewhere outside the
project, such as a user's shell profile.

Grimoire confined writes with `cap-std`, which opens each path part relative to a directory handle
and refuses symlinks without a race. `cap-std` is third party, and Rust's standard library has no
safe API for opening a file relative to a directory handle (`openat`); calling it directly needs
`unsafe` or a third-party crate, which [ADR-0013](0013-no-unsafe-code.md) and
[ADR-0002](0002-no-third-party-code.md) rule out.

## Decision

**Decision** (approved on 2026-12-03):

1. Every path Agenticforge writes is relative to the project root, built from fixed parts and the
   names of catalog entries, and checked to contain no `..`, no root or drive prefix, and only the
   characters `docs/subsystems/install.md` allows.
2. Right before each write, every existing part of the path, from the root down, is checked with
   `std::fs::symlink_metadata`. A symlink anywhere stops the whole operation, before anything is
   written.
3. A file is written to a new temporary file in the same folder, then renamed over the target, so
   a reader never sees half a file.
4. A file that Agenticforge didn't write before is never replaced without the user's consent.
5. The plan for an operation lists every file it will write, and is shown before anything is
   written.
6. The remaining race is documented in `docs/subsystems/install.md`: a process that swaps a folder
   for a symlink between the check and the write can still redirect it. Such a process already
   controls the project.

## Consequences

- Good: no third-party code and no `unsafe` code in the write path.
- Good: a planted symlink in a cloned project can't redirect a write.
- Bad: the check and the write aren't atomic. The window is one system call long, and closing it
  needs `openat`.
- Follow-up: task M2.5 builds the write path with tests for each hostile case.

## Alternatives considered

- **An exception for `cap-std`.** Rejected: [ADR-0002](0002-no-third-party-code.md) approves none,
  and the risk is a local race, not one of the reasons the rule accepts.
- **`openat` through the C library.** Rejected: it needs `unsafe`.

## Revisit when

Rust's standard library gains a safe way to open a file relative to a directory handle without
following symlinks.
