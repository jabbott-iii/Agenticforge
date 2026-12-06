# Subsystem: `catalog`

The catalog is everything Agenticforge can install: Doctrina's rules and skills, copied from one
recorded Doctrina commit, and Agenticforge's own agent and MCP server modules. It gives every
entry a number that never changes ([ADR-0005](../adr/0005-stable-entry-numbers.md)) and compiles
the content into the binary, so nothing is read from disk or the network at run time
([ADR-0006](../adr/0006-embedded-doctrina.md)). It lives in `catalog/` and `src/catalog/`, inside
the one published package ([ADR-0009](../adr/0009-one-published-package.md)). Task M2.1 built
the Doctrina copy; tasks M2.2 and M4.3 build the rest.

## Why an embedded catalog with a number register

A user types numbers, so a number must mean the same entry in every release; positions in a
sorted list would shift whenever Doctrina adds a rule. A register file that only `xtask` writes
keeps each number with its entry forever. Embedding the content means one download holds
everything, with no network code and no third-party TLS. The cost is that a Doctrina change
reaches users only with a release.

## The Doctrina copy

Built in M2.1, in `xtask/src/sync_doctrina/`. `cargo xtask sync-doctrina --from <checkout>`
copies the commit at a local Doctrina checkout's `HEAD`:

```text
catalog/doctrina/
  SOURCE              # one line: the repository URL and the full commit hash
  LICENSE             # Doctrina's license file, as is (ADR-0003)
  README.md           # Doctrina's README, read only for the summaries of rules
  rules/<name>.md
  skills/<name>/SKILL.md, and any other files in the skill's folder
```

- **It reads Git's objects, not the working tree.** It takes the commit with
  `git rev-parse --verify HEAD^{commit}`, lists its files with `git ls-tree`, and reads each one
  with `git cat-file blob`. So the copy is the commit byte for byte, whatever line endings the
  working tree has, and a symbolic link is seen as the link Git records, never followed.
- **It refuses a checkout with uncommitted changes** in `LICENSE`, `README.md`, `rules/`, or
  `skills/`, untracked files included, because the copy wouldn't match what the working tree
  shows. Changes elsewhere in the checkout don't matter.
- **It refuses anything the catalog can't hold**, before it writes:
  - a symbolic link or a submodule;
  - more than 256 files, or a file over 1 MiB (the constants `MAX_FILES` and `MAX_FILE_BYTES`);
  - text that isn't UTF-8;
  - a name outside `[a-z0-9-]`: `rules/<name>.md`, and in a skill's folder `SKILL.md`, folders
    named `<name>`, and files named `<name>` with an optional extension of `[a-z0-9]`;
  - a commit without `LICENSE`, `README.md`, or a `SKILL.md` in each skill's folder;
  - front matter in a rule or a `SKILL.md` that the reader in `xtask/src/front_matter.rs`
    refuses ([`formats.md`](formats.md), "YAML front matter");
  - a skill whose `name` isn't its folder's name, or that has no `description`, which Agent
    Skills requires (SKILLS in [`docs/specs.md`](../specs.md)).
- **It points the README's links that leave the copy at GitHub.** Doctrina's README links to its
  website's banner and to two workflows, which the copy leaves out, so those links would break
  and fail `cargo xtask links`. Each relative link whose target isn't in the copy becomes
  `https://github.com/jabbott-iii/Doctrina/blob/<commit>/<path>`, or `raw/` for an image in an
  HTML `src` attribute, so GitHub still shows it (the maintainer's choice on 2026-12-06). Every
  other byte stays as Doctrina wrote it. A link that leads above Doctrina's root, or that isn't
  written once on its line exactly as the link reads, fails the sync instead. Because these links
  name the commit, every sync to a new commit changes `README.md`.
- **It reports each difference** as a rule, a skill, or another file added, removed, or changed,
  and each removal that looks like a rename: more than half of the removed entry's lines that
  aren't blank appear in an added entry of the same kind.
- **It writes only when something differs.** It removes the old `catalog/doctrina/` without
  following any link inside it, then writes the new copy. It refuses to write when `catalog/` or
  `catalog/doctrina/` is a symbolic link or a file.
- `--check` compares `catalog/doctrina/` with the copy that a sync of the checkout would write,
  writes nothing, and fails on any difference. The checkout must be at the commit in `SOURCE`;
  a missing or unreadable `SOURCE` counts as a difference. The "Doctrina copy" job in `ci.yml`
  reads the commit from `SOURCE`, checks out Doctrina at it, and runs `--check`.
- Exit codes: 0 when the copy was written or matches, 1 when it differs or the run failed, and 2
  for a command line it can't use.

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
4. `catalog/doctrina/` matches Doctrina at the commit in `SOURCE`, byte for byte, except the
   links in `README.md` that leave the copy, which lead to GitHub at that commit.
5. Every embedded file is UTF-8, at most 1 MiB, and has a name in `[a-z0-9-]` plus its
   extension; `catalog/doctrina/` holds at most 256 files besides `SOURCE`.
6. `catalog/doctrina/` holds no symbolic link.

## Tests

| Invariant | Test |
| --- | --- |
| 1, 3 | `cargo xtask catalog --check` in CI (M2.2) |
| 2 | a unit test that compares `numbers.txt` with its version on `origin/main` and fails on a changed or reused number (M2.2) |
| 4 | `cargo xtask sync-doctrina --check` in the "Doctrina copy" job of CI; in `xtask/src/sync_doctrina/`, `copies_the_commit_and_rewrites_the_readme_links_that_leave_the_copy`, `check_reports_each_difference_and_writes_nothing`, and the `readme.rs` tests |
| 5, 6 | tests in `xtask/src/sync_doctrina/` on fixture checkouts: `refuses_a_symbolic_link_in_the_commit`, `refuses_a_submodule_in_the_commit`, `takes_a_file_at_the_size_limit_and_refuses_one_byte_more`, `refuses_text_that_is_not_utf8`, and `refuses_a_bad_name`; and in `checkout.rs`, `refuses_one_file_past_the_limit_on_the_count` and `refuses_a_path_the_catalog_cannot_hold` |
| the copy's writes | `replaces_a_symbolic_link_inside_the_copy_without_following_it`, `refuses_a_catalog_folder_that_is_a_symbolic_link`, `refuses_a_copy_that_is_a_file`, and `refuses_a_checkout_with_uncommitted_changes_in_what_it_copies` |
| summaries | unit tests on fixture READMEs, rules, and skills (M2.2) |
