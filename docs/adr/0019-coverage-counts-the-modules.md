# ADR-0019 — Coverage also counts the modules in `catalog/`

- **Status:** Accepted (the user's choice on 2026-12-10)
- **Date:** 2026-12-10

## Context

[ADR-0017](0017-coverage-on-a-pinned-nightly.md) (coverage is measured on a pinned nightly
toolchain) decided that `cargo xtask coverage` counts every file under `src/`, `xtask/src/`, and
`tests/`. Task M4.3 later added modules
([ADR-0007](0007-agent-and-mcp-server-modules.md), agents and MCP servers as modules): each one is
a folder in `catalog/agents/` or `catalog/mcp-servers/` whose `mod.rs` the library compiles in
through `src/modules.rs`, the file that `cargo xtask catalog` generates. Task M4.4 added the first
one, `catalog/mcp-servers/doctrina/mod.rs`.

The tests ran that module's code, but the report left it out, so no floor held it. Read from the
same profile with `llvm-cov report` on 2026-12-09, it had 474 of 475 lines and 29 of 30 branches
covered.

Two things kept it out. It isn't under the three folders. And `src/modules.rs` includes it with
`#[path = "../catalog/mcp-servers/doctrina/mod.rs"]`, so the compiler records its path as
`<root>/src/../catalog/mcp-servers/doctrina/mod.rs`. With LLVM 23.1.7 on 2026-12-10, giving
`llvm-cov export` the folder `catalog/` matched no module, and adding
`--path-equivalence=<root>,<root>`, which maps the root to itself, made it match (LLVM-COV in
`docs/specs.md`). LLVM's guide lists that option only for `llvm-cov show`.

## Decision

**Decision** (the user chose to measure the module code under `catalog/` on 2026-12-10):

1. The report counts every file under `catalog/` too, beside `src/`, `xtask/src/`, and `tests/`,
   test code included, and excludes nothing. This replaces decision 3 of ADR-0017, and its other
   decisions stand.
2. `cargo xtask coverage` gives `llvm-cov export` and `llvm-cov show`
   `--path-equivalence=<root>,<root>`, so that a module's path through `src/..` matches
   `catalog/`.
3. The table names each file with each `folder/..` removed, so the module appears as
   `catalog/mcp-servers/doctrina/mod.rs`.
4. The floors stay as ADR-0017 set them: lines 98%, branches 85%, regions 97%, and functions 98%.

## Consequences

- Good: each module's code counts toward the totals and the floors, like the rest of the
  workspace, so a module whose tests leave code unrun lowers them.
- Good: the HTML report shows each module line by line.
- Good: on 2026-12-10, the totals went from lines 99.32%, branches 88.70%, regions 98.70%, and
  functions 98.80%, measured on 2026-12-09, to 99.33%, 88.87%, 98.72%, and 98.83%.
- Bad: `export` accepting `--path-equivalence` is observed, not documented. If a nightly bump
  makes `export` refuse it, the command fails. If `export` ignores it instead, the modules drop
  out of the totals without an error. After a bump, check that the report still lists each
  module.
- Bad: `llvm-cov` reads the option's value as two paths split at a comma, so in a checkout whose
  path holds a comma, the modules drop out of the report and the rest stays. Observed with an
  extra comma in the value.
- Bad: a module's tests count too, with the assertion guards that ADR-0017 describes, whose
  failing side runs only when a test fails.

## Alternatives considered

- **Measuring each module by hand with `llvm-cov report`,** as task M4.4 did. It depends on
  someone remembering, and no floor holds the result.
- **Rewriting the recorded paths with rustc's `--remap-path-prefix`.** It changes the paths that
  `file!()`, panic messages, and debug information carry in the instrumented build, which the
  tests then run on, to fix a report.
- **Naming `catalog/agents/` and `catalog/mcp-servers/` instead of `catalog/`.** It counts the
  same files today, because `catalog/doctrina/` holds no Rust, but would miss Rust in a folder
  for a new kind of module.

## Revisit when

- After a nightly bump, the report no longer lists a module, or `llvm-cov export` refuses
  `--path-equivalence`.
- `src/modules.rs` stops including the modules through `src/..`, for example if they move under
  `src/`.
