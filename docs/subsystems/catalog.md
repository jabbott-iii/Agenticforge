# Subsystem: `catalog`

The catalog is everything Agenticforge can install: Doctrina's rules and skills, copied from one
recorded Doctrina commit, and Agenticforge's own agent and MCP server modules. It gives every
entry a number that never changes ([ADR-0005](../adr/0005-stable-entry-numbers.md)) and compiles
the content into the binary, so nothing is read from disk or the network at run time
([ADR-0006](../adr/0006-embedded-doctrina.md)). It lives in `catalog/` and `src/catalog/`, inside
the one published package ([ADR-0009](../adr/0009-one-published-package.md)). Nothing here is
built yet: tasks M2.1, M2.2, and M4.3 build it.

## Why an embedded catalog with a number register

A user types numbers, so a number must mean the same entry in every release; positions in a
sorted list would shift whenever Doctrina adds a rule. A register file that only `xtask` writes
keeps each number with its entry forever. Embedding the content means one download holds
everything, with no network code and no third-party TLS. The cost is that a Doctrina change
reaches users only with a release.

## The Doctrina copy

Planned in M2.1. `cargo xtask sync-doctrina --from <checkout>` copies a local Doctrina checkout:

```text
catalog/doctrina/
  SOURCE              # one line: the repository URL and the full commit hash
  LICENSE             # Doctrina's license file, as is (ADR-0003)
  README.md           # Doctrina's README, read only for the summaries of rules
  rules/<name>.md
  skills/<name>/SKILL.md, and any other files in the skill's folder
```

- It reads the checkout's commit with `git -C <checkout> rev-parse HEAD` and refuses a checkout
  with uncommitted changes.
- It copies only `rules/*.md`, `skills/*/`, `LICENSE`, and `README.md`, and refuses a symbolic
  link, a file over 1 MiB, text that isn't UTF-8, and a name outside `[a-z0-9-]`.
- It reports each entry added, removed, or changed, and each removal that looks like a rename (an
  added entry whose text is mostly the removed one's).
- `--check` compares `catalog/doctrina/` with a checkout of the commit in `SOURCE`, and fails on
  any difference. CI checks out Doctrina at that commit for it (task M2.1 adds the command and its
  job in `ci.yml`).

## Entries and numbers

Planned in M2.2. Each entry has a kind, a name, a number, a one-line summary, and its files:

```rust
pub enum Kind { Rule, Skill, Agent, McpServer }

pub struct Entry {
    pub number: u32,
    pub kind: Kind,
    pub name: &'static str,     // file or folder name: [a-z0-9-]
    pub summary: &'static str,  // one line, for `list`
    pub files: &'static [File], // relative path and content, embedded with include_str!
}
```

`catalog/numbers.txt` is the register. One line per number, in order, written only by
`cargo xtask catalog`:

```text
# Written by `cargo xtask catalog`. Never edit by hand.
1 rule android
2 rule c
…
26 skill apply-apache-license
…
41 retired rule example-removed
```

- `cargo xtask catalog` gives each new entry the next number after the highest ever used, marks
  an entry that left the catalog `retired`, and never renumbers. Keeping a number across a rename
  is an explicit flag, `--rename <old> <new>`, which the maintainer passes after reviewing the
  sync's report.
- The first run numbers Doctrina's rules, then its skills, then the modules, each in alphabetical
  order.

## Summaries

- **A rule:** the text after the colon in the rule's bullet in the "Rules" list of Doctrina's
  `README.md`, up to the first period. Doctrina's own `AGENTS.md` keeps that bullet's shape,
  because its website reads it. When a rule has no bullet, the first sentence of the rule's first
  paragraph.
- **A skill:** its `description` front matter, cut at the first period.
- **A module:** the `summary` in its `mod.rs` ([`modules.md`](modules.md)).

`list` shortens a summary to fit one line of 100 columns; `show` prints the whole entry.

## The generated index

Planned in M2.2. `cargo xtask catalog` writes `src/catalog/index.rs` and, from M4.3,
`src/modules.rs`, from the register and the files. They are checked in and never edited by hand;
`--check` fails when they differ from what the command would write. The index embeds every file
with `include_str!`, so a missing file fails the build.

## Invariants

1. Every entry in `catalog/` has exactly one number, and every number belongs to one entry or is
   retired.
2. A number never changes and is never given to another entry, across every commit of
   `numbers.txt`.
3. `src/catalog/index.rs` and `src/modules.rs` match what `cargo xtask catalog` would write.
4. `catalog/doctrina/` matches Doctrina at the commit in `SOURCE`, byte for byte.
5. Every embedded file is UTF-8, at most 1 MiB, and has a name in `[a-z0-9-]` plus its extension.
6. `catalog/doctrina/` holds no symbolic link.

## Tests

| Invariant | Test |
| --- | --- |
| 1, 3 | `cargo xtask catalog --check` in CI (M2.2) |
| 2 | a unit test that compares `numbers.txt` with its version on `origin/main` and fails on a changed or reused number (M2.2) |
| 4 | `cargo xtask sync-doctrina --check` in CI (M2.1) |
| 5, 6 | unit tests of `sync-doctrina` on fixture checkouts with a symbolic link, an oversized file, text that isn't UTF-8, and a bad name (M2.1) |
| summaries | unit tests on fixture READMEs, rules, and skills (M2.2) |
