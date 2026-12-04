# Subsystem: `install`

Everything Agenticforge does to a user's project: checking that each path stays inside the
project root, planning each change, writing files safely, managing its blocks in shared files,
recording what it installed, and merging updated rules with the values a user filled in. A
project is hostile input ([ADR-0010](../adr/0010-writes-confined-to-the-project-root.md)), and
this module is the only one that touches it. Nothing here is built yet: tasks M2.5, M2.7, M3.1,
and M3.3 build it.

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

## Plans

Planned in M2.5:

```rust
pub enum Change {
    CreateFile { path: RelPath, content: String },
    ReplaceFile { path: RelPath, content: String, expected: Option<u64> }, // FNV-1a of the old file
    UpdateBlock { path: RelPath, block: String },   // the managed block in AGENTS.md
    EditConfig { path: RelPath, edit: ConfigEdit }, // an MCP server entry, through formats
    RemoveFile { path: RelPath, expected: u64 },
}
pub struct Plan { pub changes: Vec<Change> }
```

`RelPath` is the only path type that can be written; it can only be made by the checks above.

## Checks before writing

Right before applying a plan, for every change, from the root down:

1. Each existing part of the path is read with `std::fs::symlink_metadata`. A symbolic link, or a
   file where a folder should be, refuses the whole plan before anything is written (exit code 3).
2. A file that exists but isn't in the record of installed entries is a conflict. The plan lists
   it, and it is replaced only if the user agrees at the prompt or passes `--force`.
3. A file in the record whose content no longer matches the recorded hash was edited by the user.
   For a rule, the update merge keeps the edit's **Project details**; for anything else, it is a
   conflict.

## Writing

Each file is written to a new temporary file in the same folder (created with `create_new`, so
it can't already exist), flushed, and renamed over the target. A reader sees the old file or the
new one, never half of one. Folders are created part by part, each checked as above. Files are
written with `\n` line endings, as the catalog holds them.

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

## The record of installed entries

`.agenticforge/installed`, a text file in the project, committed with it so teammates can run
`update`. Planned in M2.7; the format is settled there and recorded here. A sketch:

```text
# Written by agenticforge. Edit with `agenticforge add`, `update`, or `remove`.
doctrina d115223…
19 rule rust
  .claude/rules/rust.md 9f3c…
31 skill next-task
  .agents/skills/next-task/SKILL.md 41b0…
  .claude/skills/next-task/SKILL.md 41b0…
```

Each file's hash is a 64-bit FNV-1a of its bytes, used only to tell whether the user changed the
file; it is not a security check ([`docs/02-dependency-policy.md`](../02-dependency-policy.md)).

## Updating a rule

Planned in M3.1. A Doctrina rule has a `## Project details` section, which runs to the next `## `
heading outside a fenced code block, and whose values are bullets of the form
`- **Name:** value`, each value running to the next bullet or the end of the section.

1. Split the installed rule and the new rule into the text before the section, the section, and
   the text after it.
2. Take the new rule's text before and after the section.
3. For each value in the new section, keep the installed value of the same name, unless the
   installed value still starts with `[FILL IN`. A value the new rule adds keeps its placeholder.
4. List each installed value whose name the new rule no longer has; the plan shows it, and it is
   dropped only when the user agrees.
5. If either file has no section, or has it twice, the rule isn't changed and the plan says why.

A skill is replaced whole when its recorded hashes match; otherwise it is a conflict.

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
3. A file Agenticforge didn't write is never replaced without the user's consent.
4. Text outside the managed block in `AGENTS.md` is unchanged, byte for byte.
5. Updating a rule keeps every filled-in **Project details** value whose name the new rule still
   has.
6. A write leaves either the old file or the new one, never a partial file.
7. The record lists exactly the files that were written, with their hashes.

## Tests

| Invariant | Test |
| --- | --- |
| 1, 2 | hostile fixture projects: a symbolic link at each part of each path, a file where a folder should be, a case-only clash, `..` in a name (M2.5); on Linux, macOS, and Windows |
| 3 | end-to-end tests with an existing user file, with and without `--force` (M2.7) |
| 4 | unit tests of the block edit on files with text before, after, and between, and with unbalanced markers (M2.6) |
| 5 | unit tests of the merge on every Doctrina rule at the current commit and an older one, and on fixtures for an added, removed, and renamed value (M3.1) |
| 6 | a unit test in which the write fails, because the folder was made read-only after the checks ran, and the target keeps its old content with no temporary file left behind; Unix only, since Windows has no read-only folders (M2.5) |
| 7 | end-to-end tests that read the record after `add`, `update`, and `remove` (M2.7, M3.2, M3.3) |
