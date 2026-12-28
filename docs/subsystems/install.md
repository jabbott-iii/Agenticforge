# Subsystem: `install`

Everything Agenticforge does to a user's project: checking that each path stays inside the
project root, planning each change, writing files safely, managing its blocks in shared files,
recording what it installed, and merging updated rules with the values a user filled in. A
project is hostile input ([ADR-0010](../adr/0010-writes-confined-to-the-project-root.md)), and
this module is the only one that touches it. Task M2.5 built its paths, plans, checks, and
writer in `src/install/`, task M2.6 the managed block and the look for a client's markers, task
M2.7 the record of installed entries, task M3.1 the merge of a rule's **Project details**, task
M3.2 the hash of a rule's general text, which `update` uses, task M3.3 the removal of files,
task M4.5 the listing of a folder, for the `roadmap` MCP server, task M4.6 the edits to entries in
clients' configuration files, and task M4.8 the look at every file, for the `security-reviewer`
agent's `secret-scan` tool.

## Why plans, checks before writing, and no `openat`

A plan that lists every change before any is made lets the user, and the tests, see exactly what
will happen. Checking every part of every path for symbolic links right before writing stops a
cloned project from redirecting a write outside itself. The safe way to do that without a race
opens each part relative to its folder (`openat`), which Rust's standard library doesn't offer
safely, and which `unsafe` code or a third-party crate would provide; both are ruled out
([ADR-0013](../adr/0013-no-unsafe-code.md), [ADR-0002](../adr/0002-no-third-party-code.md)). The
trade-off is a documented race, described under "The remaining race".

## Paths

Every path is relative to the project root, which is the current folder when the command starts.
A path is accepted only when:

- it is built from fixed parts, such as `.claude/rules`, and catalog names in `[a-z0-9-]`;
- it has no empty part, no `.` or `..` part, and no root or drive prefix;
- no part, compared without regard to case, matches an existing entry of a different case, since
  macOS and Windows file systems usually ignore case.

Built in M2.5 as `RelPath` in `src/install/path.rs`, which settled these details:

- `RelPath::fixed` and `RelPath::join` take fixed text as `&'static str`, so only text written in
  the program can reach them. `RelPath::join_name` takes a catalog name, checked against
  `[a-z0-9-]`, followed by a fixed suffix such as `.md` or `.agent.md`.
- A fixed part holds only the ASCII letters, digits, `.`, `_`, and `-`. With no `/`, `\`, or `:`,
  no part can start at a root or name a drive.
- No part ends with `.`. That rules out `.` and `..`, and also a name such as `rust.`, which
  Windows would silently shorten to `rust`.
- The last rule, about case, depends on what exists, so the checks before writing apply it.

M3.3 added a third source of paths for `remove`: `RelPath::recorded` takes a path that the record
of installed entries lists, and checks each of its parts as it checks a fixed part. The record
comes from the project, so this is the one `RelPath` made from text the program didn't write; its
parts still can't be empty, end with `.`, or hold a character other than the ASCII letters,
digits, `.`, `_`, and `-`.

## Plans

Built in M2.5 in `src/install/plan.rs`, with the first two kinds of change, `UpdateBlock` in
M2.6, `RemoveFile` in M3.3, and `EditConfig` in M4.6:

```rust
#[non_exhaustive]
pub enum Change {
    CreateFile { path: RelPath, content: String },
    ReplaceFile { path: RelPath, content: String, expected: Expected },
    UpdateBlock { path: RelPath, block: String }, // the managed block in AGENTS.md (M2.6)
    RemoveFile { path: RelPath, expected: Expected }, // (M3.3)
    EditConfig { path: RelPath, edits: Vec<ConfigEdit> }, // entries in a configuration file (M4.6)
}
pub enum Expected {
    Hash(u64), // the FNV-1a hash of what Agenticforge wrote
    Anything,  // the user agreed to replace the file, at the prompt or with `--force`
}
pub struct Plan { pub changes: Vec<Change> }
```

`RelPath` is the only path type that can be written; it can only be made by the checks above.
`Project::check(&plan)` runs the checks below, and `Project::apply(&plan)` runs them again and
then writes. The design's `expected: Option<u64>` became `Expected`, because `None` hid what it
meant: replace whatever the file holds. The design's `RemoveFile { expected: u64 }` took
`Expected` too, so that a file the user agreed to remove is removed whatever it holds. The
design's `EditConfig { edit: ConfigEdit }` became a list of edits, made in order, because a plan
writes each path once (`Overlap`) and one file can need several edits, such as one for each of two
servers in `.mcp.json`.

## Checks before writing

Right before applying a plan, for every change, from the root down:

1. Each existing part of the path is read with `std::fs::symlink_metadata`. A symbolic link, or a
   file where a folder should be, refuses the whole plan before anything is written (exit code 3).
2. A file that exists but isn't in the record of installed entries is a conflict. The plan lists
   it, and it is replaced only if the user agrees at the prompt or passes `--force`.
3. A file in the record whose content no longer matches the recorded hash was edited by the user.
   For a rule, the update merge keeps the edit's **Project details**; for anything else, it is a
   conflict.

Built in M2.5 in `src/install/check.rs`, for step 1. M2.7 built step 2 in `add`, which plans a
`CreateFile` for each file the record doesn't list and a `ReplaceFile` with `Expected::Anything`
for a conflict only once the user agreed; the checks refuse a `CreateFile` whose file exists.
M3.1 built the merge that step 3 uses, and M3.2 built step 3 in `update`, which plans
`ReplaceFile` with `Expected::Hash` for a file the record lists; `add` plans none, since it never
changes such a file. A rule counts as edited only when its general text changed, as "Updating a
rule" describes, and an edited rule is a conflict too, the maintainer's choice on 2026-12-07: the
merge keeps its **Project details** values, but the new text replaces the rest of the user's
edit. The checks, each of which
refuses the whole plan with its own `Error` variant:

1. No two changes write the same path, or a file where another needs a folder, compared without
   regard to case (`Overlap`).
2. For each part of each path, from the root down, no other entry in its folder has the same name
   in another case (`CaseClash`). The comparison uses Rust's Unicode lowercase and uppercase, so
   the Kelvin sign, U+212A, clashes with `k`, and the long s, U+017F, with `s`.
3. The part, read with `std::fs::symlink_metadata`, isn't a symbolic link (`SymbolicLink`); on
   Windows that includes a junction. Every part but the last is a folder (`NotAFolder`), and the
   last a regular file (`NotAFile`). A part that is missing ends the walk.
4. `CreateFile` finds nothing at its path (`Exists`). `ReplaceFile` and `RemoveFile` find a file
   (`Missing`), and for `Expected::Hash`, one whose bytes still have that hash (`Changed`). The
   file is hashed as it is read, so a large one isn't held in memory.
5. `UpdateBlock` finds nothing at its path, or a file that is at most 1 MiB (`TooLarge`), is UTF-8
   text (`NotUtf8`), and has its markers in place (`Markers`), as "Managed blocks" describes.
6. `EditConfig` (M4.6) finds nothing at its path, or a file that is at most 1 MiB and UTF-8 text,
   as for a block, that reads as its format (`Config`); and each edit, made in order on what the
   file holds, finds what it expects at its key (`Entry`), as "Configuration files" describes.

The root itself and the folders above it aren't checked: the user chose to run there, and on
macOS the system's temporary folder is itself reached through a symbolic link. A folder or file
that can't be read stops the checks with `Error::Io`, before anything is written.

## Writing

Each file is written to a new temporary file in the same folder (created with `create_new`, so
it can't already exist), flushed, and renamed over the target. A reader sees the old file or the
new one, never half of one. Folders are created part by part, each checked as above. Files are
written with `\n` line endings, as the catalog holds them.

Built in M2.5 in `src/install/write.rs`, which settled these details:

- The temporary file is `.<name>.agenticforge-<n>.tmp` beside the target, with `<n>` from 0 to 15
  (`TEMPORARY_NAMES`). `create_new` fails when anything has the name, a symbolic link included, so
  the writer tries the next number and never opens something planted there. When all 16 names are
  taken, it stops with `Error::TemporaryNamesTaken`.
- The temporary file is synced with `File::sync_all` and closed before the rename, so after a
  crash the target holds the old bytes or the new ones, not an empty file.
- If writing or renaming fails, the temporary file is removed and the target is left as it was.
- Each folder that exists is looked at again before the next is created with `std::fs::create_dir`,
  which narrows the race below.
- The writer writes the bytes it is given and doesn't convert line endings.
- A replaced file gets the permissions of a new file, not the old file's.
- If a write fails partway through a plan, the files already written stay, each whole, and the
  error names the file that failed.

M3.3 added the removal of a file, in `remove` in `src/install/write.rs`. It creates no folder: it
looks at each folder on the way again, and refuses a symbolic link (`SymbolicLink`), a file where a
folder should be (`NotAFolder`), and a folder that is gone (`Missing`); then it looks at the file
again, refuses a symbolic link, a folder, or anything else that isn't a regular file, and a file
that is gone, and removes it with `std::fs::remove_file`. A removal that fails is
`Error::Io` with `Action::Remove`. The folders the file was in stay, even when it leaves them
empty, the maintainer's choice on 2026-12-08: the record names files, not folders, and Git
doesn't track an empty folder.

## Managed blocks

Agenticforge owns one block in `AGENTS.md`, between two lines it writes:

```markdown
<!-- agenticforge:begin -->
…
<!-- agenticforge:end -->
```

Text outside the markers is never changed. If `AGENTS.md` doesn't exist, it is created with the
block alone. If the markers are unbalanced or appear twice, the plan is refused. The block's
contents are in [`clients.md`](clients.md).

Built in M2.6 as `Change::UpdateBlock` and `splice` in `src/install/block.rs`, which settled these
details:

- A marker is a whole line that holds only the marker, followed by `\n`, `\r\n`, or the end of
  the file. So a project checked out with Windows line endings keeps its block, and a marker
  quoted inside other text on its line isn't one. A marker line inside a fenced code block still
  counts, so a file that shows the markers in an example is refused.
- The plan is refused with `Error::Markers` when the end marker comes first, only one of the two
  is there, or either is there twice.
- The block replaces everything from the start of the begin line to the end of the end line,
  line break included. The new block is the begin line, the block's text, and the end line, each
  ending with `\n`.
- A file without markers gets the block at its end, after a blank line: nothing is added before it
  when the file is empty or already ends with a blank line, `\n` when it ends with a line break,
  and `\n\n` when it doesn't. The file's own bytes stay as they are, ahead of the block.
- The file is read whole, so one over 1 MiB, `MAX_SHARED_FILE` in `src/install/check.rs`, is
  refused with `Error::TooLarge` after reading at most one byte more than that; at 1 MiB it is
  edited. A file that isn't UTF-8
  is refused with `Error::NotUtf8`.
- The checks read the file to find its markers, and the writer reads it again and puts the block
  into the text it holds then. A symbolic link or a folder that appears at the path after the
  checks is refused, as for any other write.

## Configuration files

Agenticforge owns entries, not files, in a client's configuration file, such as the server
`doctrina` under `mcpServers` in `.mcp.json`: the user's own servers and settings sit in the same
file. Built in M4.6 as `Config` and `ConfigEdit` in `src/install/config.rs`, with the
maintainer's choices on 2026-12-10, and used through `Change::EditConfig`:

- **The format** comes from the file's extension, `.json` or `.toml`, in any case
  (`ConfigFormat`). Any other extension is refused with `ConfigError::UnknownFormat`.
- **A key** (`ConfigKey`) names the tables or objects from the top of the file down to the entry,
  such as `mcpServers.doctrina`: at least two names, each of the ASCII letters, the digits, `_`,
  and `-`, written with `.` between them.
- **An edit** is `Set`, which puts the entry's fields at its key and makes each object or table
  above it that is missing, or `Remove`. A `Set` puts a JSON entry where the old one was, or last
  among its siblings. A `Remove` leaves the JSON objects above the entry, even when they are left
  empty; in TOML, it takes out the entry's table, header and all.
- **What the entry must hold** (`Holds`): nothing, for an entry Agenticforge adds; the hash of
  what Agenticforge wrote, for one it replaces or removes; or anything, once the user agreed at
  the prompt or with `--force`. Otherwise the edit is refused with `EntryProblem::Exists`,
  `Missing`, or `Changed`, and the file is unchanged.
- **An entry's hash** is the 64-bit FNV-1a of its value written as compact JSON, with members in
  their order. A TOML table is converted first: a date or time becomes the string TOML writes for
  it, and a float that JSON can't hold, such as `nan`, the string Rust writes for it. So an entry
  hashes the same in either format, and the record keeps one hash for it.
- **JSON is written again** from what it holds, with two spaces of indentation and a line break
  at the end, so the rest of the file keeps every member and value but not its spacing, and a
  number may be written another way. The plan says so for each JSON file it edits that exists. A
  JSON file with comments is refused (`ConfigError::Json`), because writing it again would lose
  them; no client documents comments in these files (`docs/specs.md`). A file whose top level
  isn't an object is refused with `NotAnObject`.
- **TOML is edited in place** with `formats::toml`, so only the bytes of the edited table change,
  and comments and the other tables stay as they are. An edit the TOML writer refuses, such as a
  table under an inline table, is `EntryProblem::Toml`.
- **Reading.** `Project::read_config(path)` reads a configuration file, after checking each part
  of its path as `Project::read` does, and reads a missing file as an empty one; the commands use
  it to plan. The checks read the file again and make every edit, and the writer reads it once
  more and makes them on what it holds then, so a change between the plan and the write is
  caught.

## Looking for a client's markers

`Project::contains(path)` tells `clients` whether a project has a client's marker, without writing
anything (M2.6). It lists each folder on the way and compares names exactly, in the same case, so
the answer is the same on every operating system. It counts a file, a folder, or a symbolic link
at the path, and never looks through a link: a marker inside a folder that is a symbolic link or a
file doesn't count. A folder that can't be listed stops it with `Error::Io`.

`Project::read(path)` reads a text file Agenticforge needs, such as the record, without writing
anything (M2.7). It checks each part of the path as `Project::check` does, so a symbolic link, a
case clash, or a file where a folder should be is refused with the same error, and reads at most
1 MiB of UTF-8 text, as for `AGENTS.md`. It returns nothing when the file isn't there.

`Project::list(folder, keep)` lists the files and folders in a folder whose names `keep`
accepts, as paths in the project, sorted, without writing anything (M4.5). The `roadmap` MCP
server uses it to find a decision record in `docs/adr/`, and modules use `install` only to read
([`01-architecture.md`](../01-architecture.md), "Layers"). It checks each part of the folder's
path as `Project::read` does, so a symbolic link, a case clash, or a file where a folder should
be is refused. It returns nothing when the folder isn't there. It lists a symbolic link in the
folder by its name, without following it, so a later `read` of that path refuses it. It leaves
out, without offering it to `keep`, a name that isn't UTF-8 or that a fixed path part can't
hold, such as one with a space, so every path it gives is one `RelPath` accepts.

## Looking at every file

`Project::folder` gives the project root as a `Folder`, for a tool that has to look at every file
whatever its name, as `secret-scan` does ([`mcp.md`](mcp.md), "The `security-reviewer` server").
Built in M4.8, in `src/install/tree.rs`. A `RelPath` can't do that, because it holds only the
characters that Agenticforge writes in a path.

```rust
impl Project {
    pub(crate) fn folder(&self) -> Folder;
}

impl Folder {
    // Every entry, sorted by name, or nothing when there are more than `most`.
    pub(crate) fn items(&self, most: usize) -> io::Result<Option<Vec<Listed>>>;
    // The entry with exactly this name, in the same case.
    pub(crate) fn child(&self, name: &OsStr) -> io::Result<Option<Item>>;
}

pub(crate) struct Listed { pub(crate) name: OsString, pub(crate) item: io::Result<Item> }

pub(crate) enum Item { Folder(Folder), File(RegularFile), SymbolicLink, Other }

impl RegularFile {
    pub(crate) fn open(&self) -> io::Result<File>; // to read it only
}
```

A `Folder` still can't lead out of the project. It is the root, or a folder that another `Folder`
found in its own listing, and nothing makes one from text. So each name in its path was found on
the way down, and none of them is `..` or a symbolic link. `child` looks a name up in the listing
too, so a name such as `..` is never found. A symbolic link, or on Windows any link that redirects a
path, such as a junction, is listed as one, and nothing opens it. `Other` is what is neither a file
nor a folder, such as a named pipe, where a read could wait forever.

An entry that can't be looked at has its error in the listing and doesn't stop the others, so the
caller can say what it left out. There is no limit on a file's size here, because the caller sets
its own. "The remaining race" below holds for these reads as well: a process that replaces a folder
or a file with a link after the listing can send the next read through that link.

## The record of installed entries

`.agenticforge/installed`, a text file in the project, committed with it so teammates can run
`update`. Built in M2.7 as `Record` in `src/install/record.rs`, which `add` reads first and writes
last, after the files it lists, so the record never lists a file that wasn't written:

```text
# The entries Agenticforge installed in this project. Agenticforge writes this file; don't edit it.
clients claude-code codex
19 rule rust 1f21b083548f1e26b11ade42908654e72549abd6
  .claude/rules/rust.md 040715ddfd0ab622 4b2c96bf75d9b248
33 skill next-task 1f21b083548f1e26b11ade42908654e72549abd6
  .agents/skills/next-task/SKILL.md 86dbedb5bd66f3ee
  .claude/skills/next-task/SKILL.md 86dbedb5bd66f3ee
39 mcp-server doctrina 0.1.1
  .codex/config.toml mcp_servers.doctrina 1fd0b1859a0b888b
  .mcp.json mcpServers.doctrina 1fd0b1859a0b888b
```

- **The lines.** A comment; `clients` and the names of the clients the project uses, from
  `Client::name`; then each entry, in the order of the numbers, as its number, kind, name, and
  source, followed by its files, each indented by two spaces, in the order of their paths, with
  the hash of the bytes Agenticforge wrote as 16 lowercase hexadecimal digits. Words are
  separated by one space, and lines end with `\n`.
- **The source** is the Doctrina commit a rule or a skill came from, or the version of the module
  an agent or an MCP server came from, such as `0.1.1` (M4.6, the maintainer's choice on
  2026-12-10). `add` and `update` compare it with this binary's to tell an entry that is behind.
- **Configuration entries** (M4.6, the maintainer's choice on 2026-12-10). After its files, an
  entry lists each entry it has in a client's configuration file, indented by two spaces, in the
  order of the file's path and the key: the path, the key, and the entry's hash ("Configuration
  files"). An MCP server has no files, only these lines.
- **A rule's second hash.** Since M3.2, a rule's file has a second hash, `general_hash` of what
  Agenticforge wrote: the hash of the rule without its **Project details** values, which
  `update` compares to tell a rule whose values the user filled in from one the user edited
  elsewhere. A file's line holds a path and one or two hashes, `Written` in
  `src/install/record.rs`, whose `general` is `None` for a skill's or an agent's file and for a rule
  recorded before M3.2. No release had the old format, so a record without the second hash still
  reads, and `update` counts such a rule as edited unless its whole hash matches.
- **Each entry keeps its own commit,** the user's choice on 2026-12-06, so a record can hold
  entries from two Doctrina commits after an `add` from a newer binary, and `update` (M3.2) knows
  which entries are behind. Each module's entry keeps its own version the same way.
- **Adding an installed entry again leaves it alone,** the user's choice on 2026-12-06: `add`
  never changes a file the record lists, so filled-in **Project details** stay as they are, and
  bringing entries to a newer commit is `update`'s job. `add` still creates the files an installed
  entry lacks, such as the bridges of a client found since, but only for an entry from this
  binary's commit; an entry from another commit is left as it is, bridges included, so its files
  stay alike until `update` brings them all to one commit. The same holds for an MCP server's
  configuration entries and its module's version (M4.6): `add` adds the entries the record
  doesn't list, such as Cursor's after Cursor is found, and `update` replaces an older version's
  entries, with the user's consent for one the user changed.
- **Clients are added, never removed.** The clients line keeps every client recorded before, with
  those found by their markers and those named with `--client`. An `add` that adds only a client
  rewrites the record even when it writes no other file.
- **Reading it.** The record comes from a project, so `Record::parse` reads it as hostile input:
  through `Project::read`, at most 1 MiB, UTF-8 only. It skips blank lines and lines that start
  with `#`, drops a `\r` before each `\n`, so a checkout with Windows line endings still reads,
  and accepts only the lines above: a number in the digits 0 to 9 up to `u32::MAX`, a kind, a
  name, and each client of `a`–`z`, `0`–`9`, and `-`, a source that is a commit of 40 lowercase
  hexadecimal digits or a version of three numbers with no leading zeros, a path whose parts pass
  the checks for fixed paths in "Paths", and a configuration entry's path that ends with `.json`
  or `.toml`, in any case, with a key as "Configuration files" defines it. Anything else, a
  second `clients` line, a file before the first entry, an entry, a path, or a configuration
  entry listed twice, and an entry with no files and no configuration entries is a `RecordError`
  with the number of its line, and the command exits with code 3 before writing.
- **What a path in it may do.** `add` and `update` only compare the record's paths with the
  paths of the layout, to tell which files are their own; they never read, write, or remove a file
  because the record names it. A file that the layout no longer lists stays in the record and on
  disk until the entry is removed. No entry has one yet: every skill has one file, and an agent has
  one only after a new version of its module drops a client that the project uses (M4.7). A
  number, kind, name, or client that this binary's catalog doesn't have is refused, because the
  record is from a newer `agenticforge` or was edited.
- **What `remove` does with a path in it** (M3.3). `remove` reads and removes the files the record
  lists for the entries it removes, through `RelPath::recorded`, so it also removes an entry that
  this binary's catalog doesn't have. A path in a record can name any file in the project, so the
  plan prints each one, a file whose hash isn't the record's needs the user's consent, and the
  checks refuse a path that runs through a symbolic link, as for every change. A record that
  lists `AGENTS.md` or the record itself as an entry's file is refused, since the plan also
  writes that file (`Overlap`). What a hostile record can do is limited to the project root, whose
  files the record's author could change anyway. Since M4.6, `remove` also removes the entries
  the record lists in configuration files, each with `Holds::Hash` of what the record keeps: one
  that is missing is left out of the plan, and one the user changed needs consent. A record can
  name any entry in any JSON or TOML file in the project this way, and the plan shows each one.

Each file's hash is a 64-bit FNV-1a of its bytes, used only to tell whether the user changed the
file; it is not a security check ([`docs/02-dependency-policy.md`](../02-dependency-policy.md)).
`fnv1a` in `src/install/hash.rs` computes it, as RFC 9923 defines it (FNV in
[`docs/specs.md`](../specs.md)), built in M2.5.

## Updating a rule

A Doctrina rule has a `## Project details` section, which runs to the next `## ` heading outside a
fenced code block, and whose values are bullets of the form `- **Name:** value`, each value
running to the next bullet or the end of the section.

1. Split the installed rule and the new rule into the text before the section, the section, and
   the text after it.
2. Take the new rule's text before and after the section.
3. For each value in the new section, keep the installed value of the same name, unless the
   installed value still starts with `[FILL IN`. A value the new rule adds keeps its placeholder.
4. List each installed value whose name the new rule no longer has; the plan shows it, and it is
   dropped only when the user agrees.
5. If either file has no section, or has it twice, the rule isn't changed and the plan says why.

A skill, and from M4.7 an agent, is replaced whole when its recorded hashes match; otherwise it is a
conflict.

Built in M3.2 in `update` in `src/cli/update.rs`, with the maintainer's choices on 2026-12-07:

- **Unchanged** means the file's hash, as it is or with each `\r\n` read as `\n`, is the one the
  record keeps, so a checkout with Windows line endings doesn't make every file a conflict. A
  rule is unchanged also when `general_hash` of what it holds is the record's second hash: only
  its values changed.
- **A file the user changed** is a conflict, replaced only with the user's consent; for a rule,
  that is an edit outside its values, and the merge still keeps its values.
- **An installed rule whose section can't be read** refuses the whole update, with exit code 3,
  and a new text that can't be read is a bug in the catalog, with exit code 1. A rule's file that
  is too large to read or isn't UTF-8 refuses it too; a skill's or an agent's file like that is a
  conflict.
- **A missing file** is created, and a file that already holds what the update would write is
  left as it is. Either way the record gets its hashes and the entry the new commit.

`general_hash(rule)` in `src/install/merge.rs` hashes a rule with each **Project details**
value's text left out, and the text before, after, and between them kept, the names included,
with each `\r\n` read as `\n`. A merge's result has the general hash of the new text, which a
property test checks over 512 seeds, so a rule that only gained its values hashes as the catalog
text does.

Built in M3.1 as `merge_rule(installed, new)` in `src/install/merge.rs`, which reads both texts
with `formats::markdown` ("Markdown sections" in [`formats.md`](formats.md)) and returns a
`Merged`: the new text, with the project's values in it, and the values it dropped. It plans and
writes nothing; `update` (M3.2) shows the dropped values and asks before it writes them. The code
settled these details:

- **The text between values is the new rule's,** blank lines and order included, so the values
  follow the new rule's order and layout.
- **A placeholder is a value whose text starts with `[FILL IN`,** after any whitespace. A value
  that mentions one later, or is empty, counts as filled in, and is kept.
- **`dropped` lists only filled-in values,** in the installed rule's order, each with its name and
  text. A placeholder whose name the new rule doesn't have is left out without a word, since it
  holds nothing the user wrote. A renamed value is a removal and an addition: its new name gets
  its placeholder, and its old value is in `dropped`.
- **Line endings:** a value taken from the installed rule has its `\r\n` written as `\n`, the
  catalog's, so a rule checked out with Windows line endings merges into a text with one kind.
- **Refusals** are a `MergeError`, which names the text, `RuleText::New` or
  `RuleText::Installed`, and keeps the reason from `formats::markdown` as its source: no section,
  the section twice, a bullet in it that isn't a value, a name given twice, or a fence that never
  closes. The new text is read first.

## The remaining race

Between the checks and the write, a process that can change the project could replace a folder
with a symbolic link, and the write would follow it. The window is a few system calls long. Such a
process can already change any file in the project, so it gains little, but the race exists, and
this section is where it is recorded. Closing it needs a safe `openat` in Rust's standard library
([ADR-0010](../adr/0010-writes-confined-to-the-project-root.md), "Revisit when").

## Invariants

1. Nothing is written outside the project root, and nothing is written through a symbolic link
   that existed when the checks ran.
2. A refused plan writes nothing.
3. A file, or an entry in a configuration file, that Agenticforge didn't write, or that the user
   changed, is never replaced or removed without the user's consent.
4. Text outside the managed block in `AGENTS.md` is unchanged, byte for byte.
5. Updating a rule keeps every filled-in **Project details** value whose name the new rule still
   has.
6. A write leaves either the old file or the new one, never a partial file.
7. The record lists exactly the files and configuration entries that were written, with their
   hashes.
8. An edit to a configuration file changes only the entries at its keys: in JSON, every other
   member keeps its place and value; in TOML, every byte outside the edited table stays.

## Tests

| Invariant | Test |
| --- | --- |
| 1, 2 | hostile fixture projects: a symbolic link at each part of each path, a file where a folder should be, a case-only clash, `..` in a name (M2.5); on Linux, macOS, and Windows. Built as the `install_refuses_…` tests in `src/install/mod.rs`, which build each project in a temporary folder and check that neither it nor a folder outside it changed, and the `rejects_…` tests in `src/install/path.rs`. For listing (M4.5): `install_refuses_to_list_through_a_symbolic_link_a_file_or_a_case_clash` and `install_lists_a_symbolic_link_in_a_folder_without_following_it` in `src/install/mod.rs`. For looking at every file (M4.8): the `tree_…` tests in `src/install/tree.rs`, such as `tree_never_follows_a_symbolic_link` and `tree_finds_only_a_name_the_folder_lists`. For removal (M3.3): `install_refuses_to_remove_through_a_symbolic_link_or_a_folder`, `install_refuses_to_remove_a_file_someone_edited`, and `install_refuses_to_remove_a_file_that_is_gone` in `src/install/mod.rs`; the `refuses_to_remove_…` and `reports_…` tests in `src/install/write.rs` for a link, a file, or a folder that appears after the checks; `rejects_a_recorded_path_that_could_leave_the_root` in `src/install/path.rs`; and, in `src/cli/remove.rs`, a recorded file reached through a symbolic link and a record that lists `AGENTS.md` |
| 3 | for an entry in a configuration file (M4.6): `mcp_entries_exit_with_3_and_write_nothing_when_an_entry_it_did_not_write_is_in_the_way`, `mcp_entries_the_user_changed_exit_with_3_on_remove_and_go_with_force`, and `mcp_entries_of_an_older_module_version_are_brought_to_this_one_by_update` in `tests/cli.rs`, and the `settings_…` and `without_consent_…` tests in `src/cli/planned.rs`; for a file the user changed, which `remove` deletes, `remove_exits_with_3_and_writes_nothing_when_a_file_was_changed` and `remove_with_force_deletes_a_changed_file_and_exits_with_0` in `tests/cli.rs`, and in `src/cli/remove.rs` a rule with its values filled in, a changed copy of a skill, and a file that isn't text (M3.3); end-to-end tests with an existing user file, with and without `--force`: `add_exits_with_3_and_writes_nothing_when_a_file_it_did_not_write_is_in_the_way` and `add_with_force_replaces_a_file_it_did_not_write_and_exits_with_0` in `tests/cli.rs`, and in `src/cli/add.rs` the same with `--yes`, and with the question at a terminal (M2.7); for a file the user changed, `update_exits_with_3_and_writes_nothing_when_a_skill_was_changed` and `update_with_force_replaces_a_changed_skill_and_exits_with_0` in `tests/cli.rs`, and in `src/cli/update.rs` a changed skill, a skill that isn't text, a rule edited outside its values, and a file Agenticforge didn't write where a bridge goes (M3.2) |
| 4 | the tests in `src/install/block.rs`, on text before, after, and around the block, Windows line endings, markers sharing a line, and markers out of order, alone, or repeated; and in `src/install/mod.rs`, `install_replaces_the_block_and_keeps_every_byte_outside_it`, `install_adds_the_block_after_the_user_s_text`, `install_refuses_a_shared_file_with_misplaced_markers`, and the size limit at 1 MiB and one byte over (M2.6) |
| 5 | tests of the merge on every Doctrina rule at the current commit and an older one, and on fixtures for an added, removed, and renamed value (M3.1). Built in `tests/merge.rs`, through the public API, because `install` may not use `catalog` (`docs/01-architecture.md`, "Layers"): `merge_of_each_rule_from_its_first_doctrina_version_keeps_every_filled_in_value` fills in every value of each rule as Doctrina first added it, from `tests/fixtures/rules/`, or of its current text for the 13 rules that haven't changed, merges it into the current text, and compares the result with the current text filled in by name; `merge_of_a_rule_from_its_first_version_adds_each_new_value_as_a_placeholder` checks the five values Doctrina added since; `merge_of_this_repository_s_own_rules_keeps_each_value_it_filled_in` merges the seven rules in `.claude/rules/`. Built in `src/install/merge.rs`, as unit tests: `merge_gives_an_added_value_its_placeholder`, `merge_drops_a_removed_value_only_from_the_text_and_lists_it`, and `merge_gives_a_renamed_value_its_placeholder_and_lists_the_old_one` on small fixtures; and `merge_keeps_every_filled_in_value_of_generated_rules`, over 512 seeds, which also merges each result again and gets it back unchanged. Through the binary (M3.2): `update_keeps_the_values_of_an_older_rule_and_exits_with_0` in `tests/cli.rs` updates `rust` as Doctrina first added it, with its 14 values filled in, and checks the file against the merge and the record's hashes against the file |
| 6 | a unit test in which the write fails, because the folder was made read-only after the checks ran, and the target keeps its old content with no temporary file left behind; Unix only, since Windows has no read-only folders (M2.5). Built as `install_keeps_the_old_file_when_its_folder_is_read_only`, with `removes_the_temporary_file_when_the_rename_fails` in `src/install/write.rs` for every operating system |
| 7 | end-to-end tests that read the record after `add`, `update`, and `remove` (M2.7, M3.2, M3.3). Built for `remove` in M3.3: `remove_deletes_the_files_the_record_lists_and_updates_the_block_and_the_record` checks that the files, the block, and the record left are those that adding the entries left alone writes, and each hash in the record against its file, and `remove_with_force_deletes_a_changed_file_and_exits_with_0` that a record with every entry removed keeps its clients. Built for `update` in M3.2: `update_keeps_the_values_of_an_older_rule_and_exits_with_0` and `update_with_force_replaces_a_changed_skill_and_exits_with_0` check each hash in the record, the second hash of each rule included, against the file. Built for `add` in M2.7: `add_with_yes_writes_the_files_the_block_and_the_record_and_exits_with_0` in `tests/cli.rs` lists every file in the project and checks each hash in the record against the file; the unit tests in `src/install/record.rs` write and read back records, 512 of them generated from seeds, and refuse each malformed line with its number; and `Project::read` is tested in `src/install/mod.rs` at the size limit, on text that isn't UTF-8, and through a symbolic link, a case clash, a folder, and a file where a folder should be |
| 8 | built in M4.6: the tests in `src/install/config.rs`, such as `set_replaces_a_json_entry_in_its_place_and_keeps_the_other_members`, `set_adds_a_toml_table_after_the_others_under_its_parent`, and `each_edit_checks_what_the_entry_holds_and_leaves_the_file_as_it_was_on_a_refusal`; `install_makes_each_edit_in_order_and_keeps_the_rest_of_a_toml_file` and the `install_refuses_…` tests of an edit in `src/install/mod.rs`; and the `mcp_entries_…` tests in `tests/cli.rs`, which compare `.mcp.json` and `.codex/config.toml` with the fixtures they started from |
