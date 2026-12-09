<!--
Thanks for contributing. CONTRIBUTING.md explains each item below.
Never fix an unreported vulnerability in a public pull request: report it privately first (SECURITY.md).
Tick each check you ran that passed, and each item that is true. Delete the sections that don't apply.
Every box you leave unticked needs a line under "Not run": the check, and why it wasn't run or didn't pass, or why the item doesn't apply.
-->

## What changed and why

<!-- The change, and the problem it solves. Link the issue it closes, such as "Closes #123", and name the roadmap task it does, such as "M2.4". -->

## Checks

- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo test --workspace --locked --no-fail-fast` pass.
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` and `cargo +1.100 check --workspace --all-targets --locked`, the MSRV (minimum supported Rust version) check, pass.
- [ ] `cargo xtask deps` passes: no third-party package, action, tool, or image was added.
- [ ] `cargo xtask links` passes.
- [ ] `cargo xtask coverage` passes: every coverage total meets its floor.
- [ ] `cargo xtask sync-doctrina --check --from ../Doctrina` passes, with Doctrina checked out at the commit in `catalog/doctrina/SOURCE`; `catalog/doctrina/` changed only through a sync.
- [ ] `cargo xtask catalog --check` passes, after `git fetch origin main`; `catalog/numbers.txt`, `src/catalog/index.rs`, and `src/modules.rs` changed only through `cargo xtask catalog`, `cargo xtask new`, or a sync.
- [ ] Each agent or MCP server module that changed has a higher version in its `mod.rs` and a section for it at the head of its `CHANGELOG.md`.
- [ ] No test was weakened: the two `git diff` checks in "Before finishing" in `.claude/rules/testing.md` print nothing.
- [ ] The title and every commit message follow Conventional Commits. Pull requests merge with merge commits, so each commit reaches `main` as written.
- [ ] Breaking changes are marked with `!` or a `BREAKING CHANGE:` footer: any change to "The public API" in `docs/05-release.md`, and, while Agenticforge is 0.x, a raise of the MSRV.

Not run: <!-- each box you left unticked, in any section, and why -->

## Documents

- [ ] The documents this change affects are updated, as "Changing the code" in `CONTRIBUTING.md` lists them.
- [ ] A command, flag, or exit code that changed is in `docs/cli.md`.
- [ ] Every external format this relies on was re-read at its source, and its `docs/specs.md` entry updated.
- [ ] A significant or hard-to-reverse decision has an architecture decision record (ADR) in `docs/adr/`.
- [ ] A roadmap task this finishes is ticked in `docs/roadmap.md`, and the status lines agree with it.

## Writes in a project

- [ ] A test in `tests/cli.rs` covers any change to how files are planned, written, updated, or removed.
- [ ] Every write goes through `src/install/`, and no symbolic link is followed.
