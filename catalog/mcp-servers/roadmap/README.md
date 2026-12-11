# `roadmap`

The `roadmap` MCP server lets an AI coding agent read the roadmap and the decision records of the
project it works in, kept as Doctrina's `roadmap-and-docs.md` rule describes. An agent can ask
which task is next, read one task or a list of them, and read a decision record, without loading
the whole roadmap into its context. Agenticforge carries the server as a module, and
`agenticforge mcp roadmap` runs it on the project in the current folder, or
`agenticforge mcp roadmap --root <dir>` on the project in `<dir>`. `agenticforge add 40` adds it
to the MCP configuration of each client the project uses; Cursor's entry passes
`--root ${workspaceFolder}`, and the other clients' entries pass no folder.

## Tools

| Tool | Arguments | Result |
| --- | --- | --- |
| `next_task` | none | the first task that isn't ticked and whose `Depends` tasks are all ticked: its ID, its line number, and its whole text. When no task is unblocked, the first unticked task and the tasks it waits on |
| `get_task` | `id`: a task's ID, such as `"M1.2"` | the task's state, its line number, and its whole text |
| `list_tasks` | optional `milestone`, such as `"M2"`; optional `state`: `"ticked"`, `"unblocked"`, or `"blocked"` | each task, or each one of that milestone or in that state, on a line of its own: its heading, ` — `, and its state |
| `get_decision` | `id`: a record's ID, such as `"ADR-0008"` | the record's whole text, after a line that says which file it is, or on which line of `docs/decisions.md` it starts |

A task's state is `ticked`, `unblocked`, or `blocked by` the tasks it waits on, such as
`blocked by M1.2, M9.9 (no such task)`. A task's text is its line and every indented or blank
line after it, as the roadmap has them.

The server reads two layouts and no other:

- **The roadmap** is `docs/roadmap.md`. A task is a line that starts with `- [ ] **` or
  `- [x] **`, then its ID, ` — `, its title, and `**`, such as `- [ ] **M1.2 — cli: the prompt**`.
  Its `Depends` line, `- Depends: M1.1, M1.3` or `- Depends: none`, is indented below it. Its
  milestone is the ID at the start of the `##` heading above it, such as `M1` for
  `## M1 — A clean workspace`. Nothing inside a code fence counts.
- **The decision records** are the files of `docs/adr/`, one record each, named by the record's
  number, `-`, a title, and `.md`, such as `docs/adr/0008-mcp-over-stdio.md`. When that folder is
  missing, they are the sections of `docs/decisions.md` whose heading starts with the record's
  ID, such as `## ADR-0008 — MCP over stdio`.

Each tool refuses an argument it doesn't know, and a value of the wrong type, with an error that
says what it needs. A tool also answers with an error when a file it needs is missing, isn't
UTF-8, or is larger than 1 MiB; when the roadmap has no tasks, two tasks with one ID, or a code
fence that never closes; and when no task or record has the ID it was given.

## What it may touch

Each tool only reads, as every tool of an Agenticforge MCP server does: none writes a file or
opens a network connection. They read `docs/roadmap.md`, the names of the files in `docs/adr/`
and the one file there that a record asks for, and `docs/decisions.md`, under the project root,
and nothing else. They read through the same checks as `agenticforge add`: each refuses a
symbolic link, which it never follows, and a path whose case differs from the name on disk. Each
tool reads the files again when it is called, so an agent sees the roadmap as it is, even after
it ticks a task.
