# ADR-0017 — Coverage is measured on a pinned nightly toolchain

- **Status:** Accepted (the user's choice on 2026-12-05, in task M1.10, with the branch floor
  chosen on 2026-12-06); [ADR-0019](0019-coverage-counts-the-modules.md) adds `catalog/` to the
  folders that decision 3 counts
- **Date:** 2026-12-05

## Context

`.claude/rules/testing.md` asks for line and branch coverage, and task M1.10 builds
`cargo xtask coverage` on the `llvm-tools` component of the Rust toolchain, the only coverage tool
that [ADR-0002](0002-no-third-party-code.md) (no third-party code) leaves.

Rust's instrumentation-based coverage (LLVM-COV in `docs/specs.md`, read on 2026-12-05) has two
levels that matter here:

- `-C instrument-coverage` is stable. It counts regions (spans of code that run as one, such as
  the arms of a `match`), lines, and functions, but not branches.
- `-Z coverage-options=branch` adds a counter for each way a condition can go. It is an unstable
  option, and the pinned Rust 1.100.0 refuses it: "the option `Z` is only accepted on the nightly
  compiler". Measuring the doctests also needs unstable flags:
  `-Z unstable-options --persist-doctests`.

On 2026-12-05, before this task's code, the workspace's tests covered 7,652 of 7,795 lines
(98.16%), 9,033 of 9,249 regions (97.66%), 954 of 973 functions (98.04%), and, with the branch
option, 626 of 726 branches (86.22%), counting `src/`, `xtask/src/`, and `tests/`. The doctests
added nothing to those counts.

## Decision

**Decision** (the user chose a pinned nightly and floors at the totals rounded down on
2026-12-05, and a branch floor of 85% on 2026-12-06):

1. `cargo xtask coverage` builds and runs every test of the workspace, the doctests included,
   with one dated nightly toolchain from rustup, `nightly-2026-12-04` (rustc 1.102.0-nightly
   `5989b83b1`, LLVM 23.1.7). It instruments the code with
   `-C instrument-coverage -Z coverage-options=branch`, and measures with that toolchain's own
   `llvm-profdata` and `llvm-cov`. The nightly is named once, as `TOOLCHAIN` in
   `xtask/src/coverage/mod.rs`.
2. The pinned stable toolchain in `rust-toolchain.toml` still builds, lints, tests, and releases
   everything. The nightly only measures coverage.
3. The report counts every file under `src/`, `xtask/src/`, and `tests/`, test code included,
   and excludes nothing.
4. The command fails below these floors on the totals: lines 98%, branches 85%, regions 97%, and
   functions 98%. They are the totals after task M1.10's own code and tests, rounded down to whole
   percents. The user first chose 86% for branches, the total before the task. The task's new
   tests added 11 assertion guards whose failing side never runs (see "Consequences"), which took
   the total to 85.87%, so on 2026-12-06 the user chose 85%.
5. The `coverage` job in `.github/workflows/ci.yml` reads `TOOLCHAIN` from that file and installs
   the nightly with `llvm-tools`, on `ubuntu-24.04`.
6. A person bumps the nightly by hand, because Dependabot's `rust-toolchain` ecosystem reads only
   `rust-toolchain.toml`.

## Consequences

- Good: branch coverage is measured, as `testing.md` asks, and the doctests count too.
- Good: every run uses the same compiler, so a change in the totals comes from the code, not from
  a new nightly.
- Bad: a second toolchain to install, locally and in CI, and to bump by hand.
- Bad: coverage is built by a newer compiler than the one the tests run on in the other jobs,
  1.102.0-nightly against 1.100.0, so a difference in how each compiles the code goes unnoticed
  by coverage. The `test` jobs still run every test on the pinned stable toolchain.
- Bad: the flags are unstable, and rustup's book says the `llvm-tools` component "has not been
  stabilized". A nightly bump can change or remove them, and the `coverage` job fails until
  `xtask` follows.
- Bad: test code counts. Each assertion that checks an enum variant with a guard, such as
  `matches!(error, Error::Shape { field, .. } if field == "type")`, or with `let … else`, adds a
  branch whose false side runs only when the test fails, so the branch total understates how much
  of the code under test runs. `assert_eq!` adds no branch.
- Bad: coverage is measured on Linux only, so code compiled only for macOS or Windows isn't
  counted.
- Follow-up: the maintainer adds `coverage` to the required status checks of the branch ruleset,
  `BestBranch` (`docs/05-release.md`, "Maintainer steps").

## Alternatives considered

- **Stable only, without branch coverage.** Not chosen by the user: it falls short of
  `testing.md`, which asks for branch coverage, not only line coverage.
- **`RUSTC_BOOTSTRAP=1` on the pinned stable toolchain.** Not chosen by the user. It makes the
  stable compiler accept unstable flags, which keeps one compiler for tests and coverage and needs
  no extra download. But a stable release can then break the coverage build with a change to an
  unstable flag, while the toolchain's name still says stable.
- **Leaving test code out of the count.** Not chosen on 2026-12-06: it would mark every
  `#[cfg(test)]` module with the unstable `coverage(off)` attribute, under a `cfg` that only
  coverage runs set, which touches every file with tests and is a coverage exclusion that
  `testing.md` asks the user to agree to.
- **A third-party coverage tool**, such as `cargo-llvm-cov`, `grcov`, or `cargo-tarpaulin`.
  Ruled out by ADR-0002.

## Revisit when

- A stable Rust release that the pinned toolchain reaches accepts branch coverage without `-Z`.
  Then coverage moves to the pinned toolchain and the nightly goes away.
- A nightly bump fails the `coverage` job because a flag changed or was removed.
- A floor fails because of assertion guards in tests, not because code under test went unrun.
