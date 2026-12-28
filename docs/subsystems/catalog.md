# Subsystem: `catalog`

The catalog is everything Agenticforge can install: Doctrina's rules and skills, copied from one
recorded Doctrina commit, and Agenticforge's own agent and MCP server modules. It gives every
entry a number that never changes ([ADR-0005](../adr/0005-stable-entry-numbers.md)) and compiles
the content into the binary, so nothing is read from disk or the network at run time
([ADR-0006](../adr/0006-embedded-doctrina.md)). It lives in `catalog/` and `src/catalog/`, inside
the one published package ([ADR-0009](../adr/0009-one-published-package.md)). Task M2.1 built
the Doctrina copy, and task M2.2 the numbers, the summaries, and the index of its rules and
skills; task M4.3 added the modules, whose format is in [`modules.md`](modules.md), and task M4.7
the agents' descriptions and the `Catalog` type.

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
  - more than 256 files to copy, or a file over 1 MiB (the constants `MAX_FILES` and
    `MAX_FILE_BYTES`);
  - text that isn't UTF-8;
  - a name outside `[a-z0-9-]`: `rules/<name>.md` and `rules/<name>.mdc`, and in a skill's
    folder `SKILL.md`, folders named `<name>`, and files named `<name>` with an optional
    extension of `[a-z0-9]`;
  - a commit without `LICENSE`, `README.md`, or a `SKILL.md` in each skill's folder;
  - a `rules/<name>.mdc` with no `rules/<name>.md` beside it;
  - front matter in a rule or a `SKILL.md` that the reader in `xtask/src/front_matter.rs`
    refuses ([`formats.md`](formats.md), "YAML front matter");
  - a skill whose `name` isn't its folder's name, or that has no `description`, which Agent
    Skills requires (SKILLS in [`docs/specs.md`](../specs.md)).
- **It leaves out each rule's copy in Cursor's format**, `rules/<name>.mdc`, which Doctrina's
  `plugin/mdc.py` writes from the rule and its entry in the README (the maintainer's choice on
  2026-12-09, task M3.4). Agenticforge installs rules in a layout of its own
  ([`clients.md`](clients.md)), so the copy has no use for them. Such a file is never read, but
  it is listed and checked like the others: a symbolic link, a submodule, or a file over 1 MiB
  still fails the sync, and so does one with no `rules/<name>.md` beside it. It doesn't count
  toward the 256 files.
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
- **It keeps the generated index in step with the copy it writes**, with the register as it is,
  so the library still compiles after a sync that removes a file. It numbers nothing: that is
  `cargo xtask catalog`'s job. "The generated index" below says how.
- `--check` compares `catalog/doctrina/` with the copy that a sync of the checkout would write,
  writes nothing, and fails on any difference. The checkout must be at the commit in `SOURCE`;
  a missing or unreadable `SOURCE` counts as a difference. The "Doctrina copy" job in `ci.yml`
  reads the commit from `SOURCE`, checks out Doctrina at it, and runs `--check`.
- Exit codes: 0 when the copy was written or matches, 1 when it differs or the run failed, and 2
  for a command line it can't use.

## Entries and numbers

Built in M2.2 for rules and skills: the types in `src/catalog/mod.rs`, and the register in
`xtask/src/catalog/register.rs`. M4.3 added the kinds of agents and MCP servers. Each entry has a
kind, a name, a number, a one-line summary, and its files:

```rust
pub enum Kind { Rule, Skill, Agent, McpServer }

impl Kind {
    pub const ALL: [Kind; 4];           // in the order `list` groups them (M2.4)
    // "rule", "skill", "agent", or "mcp-server", as `--kind` and the register write it (M2.4)
    pub const fn name(self) -> &'static str;
    pub const fn is_module(self) -> bool; // an agent or an MCP server (M4.3)
}

pub struct Entry {
    pub number: u32,
    pub kind: Kind,
    pub name: &'static str,     // file or folder name: [a-z0-9-]
    pub summary: &'static str,  // one line, for `list`
    pub files: &'static [File], // each file's path in the entry and its text
}

pub struct File { pub path: &'static str, pub text: &'static str }

impl Entry {
    // The file `show` prints: a rule's `<name>.md`, a skill's `SKILL.md` (M2.4), or a
    // module's `README.md` (M4.3).
    pub fn main_file(&self) -> Option<&'static File>;
}

// A number whose entry left the catalog, with the entry it belonged to.
pub struct Retired { pub number: u32, pub kind: Kind, pub name: &'static str }

// The entry with a number, or Error::Retired or Error::Unknown.
pub fn find(number: u32) -> Result<&'static Entry, Error>;

// An agent's `description`, from the front matter of its `agent.md` (M4.7).
pub struct Description { pub number: u32, pub text: &'static str }

// A whole catalog (M4.7).
pub struct Catalog {
    pub entries: &'static [Entry],
    pub retired: &'static [Retired],
    pub modules: &'static [Module],           // each agent's and MCP server's (modules.md)
    pub descriptions: &'static [Description],
}

// The one compiled into the binary, which `find` and `servers` use.
pub static CATALOG: Catalog;

impl Catalog {
    pub fn find(&self, number: u32) -> Result<&'static Entry, Error>;
    pub fn module(&self, entry: &Entry) -> Option<&'static Module>;
    // What an agent's files are written from: its name, description, instructions, abilities,
    // clients, and tools (clients.md, "Rendering an agent").
    pub fn profile(&self, entry: &Entry) -> Option<Profile>;
    pub fn servers(&self) -> impl Iterator<Item = Server>;
}
```

**The catalog is passed as a value** (M4.7). `cli` and `clients` take the `Catalog` to list and
install from, and the binary passes `CATALOG`. Its one agent, `security-reviewer`, has no abilities
(M4.8), and code that behaves differently under test isn't allowed, so the tests of agents pass a
catalog of their own, with an agent that has none and one that has all.

`catalog/numbers.txt` is the register. It has one line per number, in order, and only
`cargo xtask catalog` writes it. The first run gave Doctrina's 25 rules the numbers 1 to 25 and
its 13 skills 26 to 38:

```text
# Written by `cargo xtask catalog`. Never edit by hand.
1 rule android
2 rule c
…
25 rule writing
26 skill add-roadmap-tasks
…
38 skill sweep-code
```

- **The line format:** `<number> [retired] <kind> <name> [was <old name>]`, with a kind of `rule`,
  `skill`, `agent`, or `mcp-server`, and names of lowercase ASCII letters, digits, and `-`. Numbers start at 1 and go up
  by one, line by line, and each kind and name appears on one line only. A line that starts with
  `#` is a comment. A register that breaks any of these fails the command, with the line number.
- **New entries:** `cargo xtask catalog` gives each one the next number after the highest ever
  used, in the order rules, then skills, then agents, then MCP servers, each in alphabetical
  order. It never renumbers.
- **Entries that leave:** an entry that left the catalog keeps its line, marked `retired`, and its
  number is never given to another entry. An entry that comes back under the kind and name of a
  retired line gets its old number back (the maintainer's choice on 2026-12-06).
- **Renames:** `--rename <old> <new>` keeps the number of an entry that Doctrina renamed. The
  maintainer passes it after reviewing the sync's report, which flags each removal that looks
  like a rename. The line takes the new name and records the old one, as in
  `5 rule prose was writing`, so the history check below can tell a rename from a number given to
  another entry (the maintainer's choice on 2026-12-06). Each `--rename` must name one entry
  that left the catalog, under `old`, and an entry of the same kind with no number yet, under
  `new`. The flag can be given more than once.
- **The modules it reads:** each folder in `catalog/agents/` and `catalog/mcp-servers/`, as
  "The folder" in [`modules.md`](modules.md) describes. It refuses a module folder it can't hold,
  a symbolic link, and an agent and an MCP server with one name, before it writes anything.
- **The copy it reads:** it refuses a Doctrina copy with anything besides `SOURCE`, `LICENSE`,
  `README.md`, `rules/<name>.md`, and `skills/<name>/`; a symbolic link, which it never follows;
  text that isn't UTF-8; a missing `SOURCE`, `LICENSE`, or `README.md`; a `SOURCE` that isn't
  Doctrina's URL and a commit hash on one line; and an entry with no summary.
- **`--check`** writes nothing. It fails when the register, the index, or `src/modules.rs`
  differs from what the command would write; when a number in the register on `origin/main` is
  gone from the register or belongs to another entry; and when a module changed since
  `origin/main` without a higher version ("Versions" in [`modules.md`](modules.md), M4.3). A number keeps its entry when it keeps its kind and its
  name, or when its line names the old name with `was`; retiring the entry, or bringing it back,
  keeps it too. A `main` with no register yet has nothing to compare. The check runs here, not in
  a unit test, so that only CI's `catalog` job needs `main`: it fetches every branch, and the
  test jobs don't (the maintainer's choice on 2026-12-06). Without `origin/main`, the check fails
  and says to run `git fetch origin main`, and so does the version check.
- **Its output:** each change, as `new rule go: number 39` or
  `rule writing left the catalog: number 25 retired`, then a line with the counts. `--check`
  prints each change it would make, each file that differs, each number that moved, and each
  module that changed without a new version, on standard error, then the number of problems.
- **Exit codes:** 0 when the files were written or match, 1 when they differ or the run failed,
  and 2 for a command line it can't use.

## Summaries

Built in M2.2 for rules and skills, in `xtask/src/catalog/summary.rs`. A summary is one sentence
on one line: the text is joined into one line, with each run of spaces and line breaks made one
space, and cut before its first period that ends a sentence, a `.` followed by a space or by the
end of the text. A period inside a word, as in `Node.js` or `.ts`, doesn't end it.

- **A rule:** the first sentence of the text after the colon in the rule's bullet in the "Rules"
  list of Doctrina's `README.md`, the section under `## Rules`. A bullet can wrap onto lines
  indented under it, and when two bullets link to one rule, the first wins. Doctrina's own
  `AGENTS.md` keeps that bullet's shape, because its website reads it. When a rule has no
  bullet, the first sentence of the rule's first paragraph, after any front matter and headings.
- **A skill:** the first sentence of its `description` front matter.
- **A module:** the `summary` in its `mod.rs` ([`modules.md`](modules.md)), from M4.3. The index
  refers to it, as `crate::modules::m<number>::MODULE.summary`, instead of copying it.

`list` shortens a summary so that its line fits in 100 characters; `show` prints the whole entry
(tasks M2.4 and M3.2, as [`cli.md`](cli.md) describes).

## The generated index

Built in M2.2 for rules and skills, in `xtask/src/catalog/index.rs`. `cargo xtask catalog`
writes `src/catalog/index.rs` from the register, the copy, and the modules, and, from M4.3,
`src/modules.rs` ("`src/modules.rs`" in [`modules.md`](modules.md)). Both are checked in and
never edited by hand. `--check` fails when they differ
from what the command would write. The index holds:

- `DOCTRINA_COMMIT`, the commit that `catalog/doctrina/SOURCE` records;
- `DOCTRINA_LICENSE`, Doctrina's `LICENSE`, which covers every rule and skill;
- `ENTRIES`, every entry in the order of their numbers, with its files in the order of their
  paths, and for a rule the glob patterns of its `paths` front matter, in the rule's order, as
  `Entry::paths` (task M2.6). A module's files are its Markdown files: `README.md`,
  `CHANGELOG.md`, and an agent's `agent.md`; its Rust files are compiled in through
  `src/modules.rs` instead (M4.3);
- `RETIRED`, every retired number, with the kind and name of the entry it belonged to;
- and `DESCRIPTIONS`, each agent's number and its description (M4.7). The command reads it from the
  front matter of the agent's `agent.md`, so nothing reads YAML at run time.

**A rule's `paths` are read when the index is written** (the maintainer's choice on 2026-12-06,
in task M2.6), so the `AGENTS.md` block can name the files each rule applies to without reading
front matter at run time ([`clients.md`](clients.md), "The `AGENTS.md` block"). `cargo xtask
catalog` reads each rule's front matter with `xtask/src/front_matter.rs`. A rule without `paths`
gets none, and applies to every file. The command refuses, with `Error::Paths`, a `paths` that
isn't a list, and a pattern that the block's table can't show as it is: one that is empty, starts
or ends with a space, or holds a character other than printable ASCII, or a backtick or `|`.
Claude Code also takes `paths` as one string of patterns separated by commas (CC-MEM in
[`docs/specs.md`](../specs.md)), which Doctrina doesn't use. At `1f21b08`, 20 of the 25 rules
have `paths`.

The index embeds every file with `include_str!`, by its path from `src/catalog/`, such as
`../../catalog/doctrina/rules/rust.md`. So the binary carries the text, and a missing file fails
the build. The command writes the index in the layout that rustfmt gives it, so
`cargo fmt --all --check` passes without `xtask` running rustfmt, which the dated nightly of
`cargo xtask coverage` doesn't install. A rule's `paths` take one of rustfmt 1.11's three layouts
for an array of strings: one line, when the array has one item or its items joined by `, ` fit in
60 columns (`array_width`), and the line fits in 100; otherwise several to a line, when every item
is at most 10 columns with its quotes (`short_array_element_width_threshold`); and otherwise one
to a line. Each layout was checked against rustfmt 1.11.0's own output on 2026-12-06.

**A sync keeps the index in step** (the maintainer's choice on 2026-12-06). The library embeds
each file that the index names, and `xtask` is built on the library, so a sync that removed one
of those files would leave `xtask` unable to compile, and so unable to run the `catalog` command
that fixes the index. So when `cargo xtask sync-doctrina` writes a new copy and the repository
has an index, it also rewrites the index for the new copy, with the register as it is:

- a module the register numbers stays, read from its folder as it is now, so a sync never drops
  one (M4.3);
- an entry the register numbers stays, with its new summary and files;
- an entry the register numbers but whose files the copy no longer has drops out of `ENTRIES`;
- an entry the register doesn't number yet stays out;
- and `RETIRED` keeps the register's retired lines.

It works the index out before it writes the copy, so a register it can't read stops the sync
before it writes anything. It never changes the register. After the sync,
`cargo xtask catalog` numbers each new entry and retires each one that left, and
`cargo xtask catalog --check` fails until it has.

## Invariants

1. Every entry in `catalog/` has exactly one number, and every number belongs to one entry or is
   retired.
2. A number never changes and is never given to another entry, across every commit of
   `numbers.txt`.
3. `src/catalog/index.rs` and `src/modules.rs` match what `cargo xtask catalog` would write.
4. `catalog/doctrina/` matches Doctrina at the commit in `SOURCE`, byte for byte, except the
   links in `README.md` that leave the copy, which lead to GitHub at that commit.
5. Every embedded file is UTF-8 and at most 1 MiB. In `catalog/doctrina/`, each name is in
   `[a-z0-9-]` plus its extension, and the copy holds at most 256 files besides `SOURCE`. A
   module holds only the files "The folder" in [`modules.md`](modules.md) lists.
6. `catalog/doctrina/`, `catalog/agents/`, and `catalog/mcp-servers/` hold no symbolic link.
7. After a sync, `src/catalog/index.rs` names only files that the new copy holds, so the library
   compiles before `cargo xtask catalog` runs.

## Tests

| Invariant | Test |
| --- | --- |
| 1, 3 | `cargo xtask catalog --check` in the `catalog` job of CI, and `this_repository_s_register_and_index_are_current` in `xtask/src/catalog/`, which every test job runs; in `src/catalog/`, `numbers_every_entry_and_retired_number_once_from_one` and `embeds_each_file_of_an_entry_as_the_catalog_holds_it`; in `xtask/src/catalog/`, tests on fixture copies such as `numbers_the_catalog_and_writes_the_register_and_the_index`, `numbers_a_new_entry_after_the_highest_and_retires_one_that_left`, and `check_reports_each_stale_file_and_writes_nothing`, and the tests in `register.rs` and `index.rs` |
| 2 | `cargo xtask catalog --check` in the `catalog` job of CI, against `origin/main`; `check_fails_when_a_number_changes_or_is_reused_since_the_base` on a fixture repository, and `finds_a_changed_or_reused_number_and_a_number_that_is_gone` in `register.rs`; and `keeps_the_numbers_of_the_first_entries` in `src/catalog/` |
| 4 | `cargo xtask sync-doctrina --check` in the "Doctrina copy" job of CI; in `xtask/src/sync_doctrina/`, `copies_the_commit_and_rewrites_the_readme_links_that_leave_the_copy`, `check_reports_each_difference_and_writes_nothing`, and the `readme.rs` tests |
| 5, 6, for modules | in `xtask/src/catalog/`, `refuses_a_module_folder_without_its_files_or_with_others`, `refuses_a_module_s_markdown_that_the_index_cannot_embed`, `takes_a_module_s_markdown_file_at_the_size_limit`, and `refuses_a_symbolic_link_where_a_module_or_its_files_belong` (M4.3) |
| modules | in `xtask/src/catalog/`, `reads_a_module_and_numbers_it_after_the_skills`, `refuses_an_agent_and_an_mcp_server_of_one_name`, `reports_a_module_folder_or_file_it_cannot_read`, `refreshes_the_index_with_the_modules_as_they_are`, `check_needs_a_new_version_for_a_change_to_what_a_module_installs`, and `check_passes_a_module_whose_only_change_is_a_new_version`; and in `index.rs`, `reads_a_module_s_summary_from_its_mod_rs` (M4.3) |
| agents | in `xtask/src/catalog/index.rs`, `writes_the_description_of_each_agent_after_the_retired_numbers`; in `src/catalog/mod.rs`, `finds_the_module_of_an_entry_by_its_kind_and_name`, `gives_an_agent_s_profile_from_its_module_its_description_and_its_agent_md`, `gives_no_profile_for_an_agent_that_the_catalog_lacks_a_part_of`, `gives_no_profile_for_an_entry_that_is_not_an_agent`, and `serves_the_tools_of_an_agent_that_has_some`; and the tests in `src/catalog/agent.rs` (M4.7) |
| 5, 6 | tests in `xtask/src/sync_doctrina/` on fixture checkouts: `refuses_a_symbolic_link_in_the_commit`, `refuses_a_submodule_in_the_commit`, `takes_a_file_at_the_size_limit_and_refuses_one_byte_more`, `refuses_text_that_is_not_utf8`, and `refuses_a_bad_name`; and in `checkout.rs`, `refuses_one_file_past_the_limit_on_the_count` and `refuses_a_path_the_catalog_cannot_hold` |
| Cursor copies | in `xtask/src/sync_doctrina/`, `leaves_out_the_cursor_copy_of_a_rule_without_reading_it` and `refuses_a_cursor_copy_without_its_rule` on fixture checkouts; in `checkout.rs`, `finds_the_rule_that_a_cursor_copy_copies`, `leaves_out_a_cursor_copy_beside_its_rule`, `refuses_a_cursor_copy_without_its_rule`, `checks_a_cursor_copy_like_any_other_file`, and `counts_only_the_files_it_copies_against_the_limit` (M3.4) |
| the copy's writes | `replaces_a_symbolic_link_inside_the_copy_without_following_it`, `refuses_a_catalog_folder_that_is_a_symbolic_link`, `refuses_a_copy_that_is_a_file`, and `refuses_a_checkout_with_uncommitted_changes_in_what_it_copies` |
| 7 | `refreshes_the_index_for_a_new_copy_without_numbering_anything` in `xtask/src/catalog/`; `rewrites_the_index_for_the_new_copy_with_the_register_as_it_is` and `a_register_it_cannot_read_stops_the_sync_before_it_writes` in `xtask/src/sync_doctrina/` |
| summaries | the tests in `summary.rs`, on fixture READMEs, rules, and skills, and `needs_a_summary_for_every_entry` |
| rules' `paths` | in `xtask/src/catalog/`, `reads_a_rule_s_paths_in_their_order_and_none_without_them`, `refuses_paths_that_are_not_a_list`, `refuses_the_first_pattern_the_block_cannot_show`, and `the_catalog_refuses_a_rule_whose_paths_the_block_cannot_show`; in `index.rs`, a test for each layout of an array of strings (M2.6) |
