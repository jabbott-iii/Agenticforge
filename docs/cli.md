# The `agenticforge` command

This is the user reference for `agenticforge`: each command, its flags, its output, and its exit
codes. The tests in `tests/cli_doc.rs` fail when this file and the code disagree on the commands,
their flags, or the exit codes, so a change to any of them updates this file in the same change.
The design is in [`subsystems/cli.md`](subsystems/cli.md), and the [roadmap](roadmap.md) lists
the commands still to come, each with the task that adds it.

## Usage

```text
agenticforge [--help | --version]
agenticforge list [--kind rule|skill|agent|mcp-server]
agenticforge show <number>
agenticforge add <numbers> [--client <name>]... [--yes] [--force]
agenticforge update [<numbers>] [--yes] [--force]
agenticforge remove <numbers> [--yes] [--force]
agenticforge mcp <name> [--root <dir>]
```

Every flag starts with `--`; there are no short forms such as `-h`. Agenticforge reads no
configuration file and no environment variable. Besides the command line, it reads standard
input, for what you type at the prompt and `agenticforge mcp`'s messages. `add`, `update`, and
`remove` read the project in the current folder, the only place Agenticforge writes, and the
`roadmap` MCP server reads that project, or the one in the folder that `--root` names. Every entry
is compiled into the binary, so no command uses the network, and `list` and `show` read no files.

## `agenticforge`

With no arguments, `agenticforge` prints the list, as `agenticforge list` does. When standard
input and standard output are both terminals, it then asks for the numbers of the entries to add:

```text
Numbers to add (for example 1 4 7-9), or press Enter to quit:
```

It reads one line. An empty line, a line of only spaces and commas, and the end of input exit
with code 0 and write nothing. Other numbers go to `add`, as `agenticforge add` with those numbers
and no flags: it prints the plan and asks before it writes. A line longer than 4,096 bytes exits
with code 2. When standard input or standard output isn't a terminal, as in a script or a pipe,
`agenticforge` prints the list and exits with code 0 without asking.

Each flag must be the only argument.

| Flag | What it does |
| --- | --- |
| `--help` | Prints the usage, each command and flag with what it does, and a link to this reference to standard output |
| `--version` | Prints two lines to standard output: `agenticforge` and its version, for example `agenticforge 0.1.0`, then the Doctrina commit that its rules and skills come from, for example `Doctrina commit 1f21b083548f1e26b11ade42908654e72549abd6` |

## `agenticforge list`

`agenticforge list` prints every entry in the catalog to standard output: Doctrina's rules, then
its skills, then the agents and the MCP servers that Agenticforge carries as modules, each with its
number. This version carries three modules: the MCP servers `doctrina`, number 39, and `roadmap`,
number 40, and the agent `security-reviewer`, number 41. A number never changes and is never given
to another entry, so a number means the same entry in every release
([ADR-0005](adr/0005-stable-entry-numbers.md)).

- Each kind starts with a heading, `Rules:`, `Skills:`, `Agents:`, or `MCP servers:`, and a blank
  line separates the kinds. A kind with no entries is left out.
- Each entry takes one line: its number, right-aligned; its name; and its summary, one sentence on
  what it is for. The columns line up across the kinds.
- Within a kind, the entries are in the order of their numbers. A rule that Doctrina adds later
  gets a number after the numbers already given, and is still listed with the rules.
- A line has at most 100 characters. A summary that doesn't fit ends after the last whole word
  that does, with `…` after it. `agenticforge show` prints the whole entry. The limit counts
  characters, not terminal columns: every summary is ASCII today, but a Chinese character, for
  example, would take two columns.

| Flag | What it does |
| --- | --- |
| `--kind` | Lists only the entries of the kind named after it: `--kind rule`, `--kind skill`, `--kind agent`, or `--kind mcp-server` |

`--kind` without a kind, a kind other than these four, and any other argument exit with code 2.
A kind with no entries prints nothing.

The list begins like this:

```text
Rules:
   1  android                 how to build Android apps with Jetpack Compose as a senior mobile…
   2  c                       how to write C as a senior engineer, covering what each standard from…
```

## `agenticforge show`

`agenticforge show <number>` prints the text of the entry with that number to standard output: a
rule's Markdown file, or a skill's `SKILL.md`, front matter included, as Doctrina wrote it at the
commit that `--version` names, or an agent's or MCP server's `README.md`. An entry's other files,
when it has any, aren't printed. It takes
exactly one argument, the number, and no flags.

- The number is written in the digits 0 to 9, such as `19` or `019`. A sign, a space, or anything
  else exits with code 2.
- A number that no entry has exits with code 2, and so does a retired number, one whose entry left
  the catalog; the error names the entry it belonged to.

For example, `agenticforge show 9999` prints this to standard error and exits with code 2:

```text
error: no entry has the number 9999
Run `agenticforge list` to see the number of each entry.
```

## `agenticforge add`

`agenticforge add <numbers>` copies the entries with those numbers into the project in the
current folder, for every agent and for the clients the project uses. It prints its plan before
it writes, asks unless `--yes` is given, and writes only inside the current folder
([ADR-0010](adr/0010-writes-confined-to-the-project-root.md), writes confined to the project
root).

| Flag | What it does |
| --- | --- |
| `--client` | Also installs for the client named after it, even when the project has none of its markers yet: `claude-code`, `codex`, `cursor`, `antigravity`, or `copilot`. Give it once for each client |
| `--yes` | Applies the plan without asking. Without it, `add` writes nothing unless standard input and standard output are both terminals and you answer `y` |
| `--force` | Also replaces the files and the configuration entries the plan lists that Agenticforge didn't write. Without it, `--yes` refuses such a plan, and the question asks about them |

Flags can come before, between, or after the numbers.

### Numbers

`<numbers>` is one or more numbers or ranges, separated by spaces or commas, in one argument or
several: `19 33`, `19,33`, and `"19, 33"` name the same two entries. A range `a-b` names every
number from `a` to `b`, and needs `a <= b`, so `12-14` is `12 13 14`. One command names at most
1,000 numbers, counting each number in each range, and a number given twice twice. A number is
written in the digits 0 to 9, as for `show`.

An item that is neither a number nor a range, a range that ends before it starts, more than 1,000
numbers, and a number that no entry has or that is retired exit with code 2 before the project is
read. The numbers typed at the prompt follow the same rules.

`add` installs every kind of entry: rules, skills, agents, and MCP servers.

### The plan

`add` installs each entry in the standard layout, which every agent can use, and adds bridges for
the clients whose own locations differ. A rule goes to `.claude/rules/<name>.md`, and a skill to
`.agents/skills/<name>/`, with a copy in `.claude/skills/<name>/` for Claude Code. A client counts
as used when the project has one of its markers, such as `CLAUDE.md` for Claude Code, when
`--client` names it, or when an earlier `add` recorded it.
[`subsystems/clients.md`](subsystems/clients.md) lists every location and marker.

An MCP server gets an entry, under its name, in `.mcp.json`, which Claude Code and GitHub Copilot
read, and in the configuration file of each other client the project uses: `.codex/config.toml`
for Codex, `.cursor/mcp.json` for Cursor, and `.agents/mcp_config.json` for Google's Antigravity.
Each entry runs `agenticforge mcp <name>`, so the client must find `agenticforge` on its `PATH`.
Cursor's entry adds `--root ${workspaceFolder}`, which Cursor replaces with the project's folder;
the other entries pass no folder, so the server serves the folder the client starts it in, which
for Claude Code, Codex, and Antigravity CLI is the folder you start the client in. Start them in
the project's root, because `roadmap` doesn't work from a subfolder. Your clients may ask you to
trust the project, or approve its servers, before they start them.

An agent here is a set of instructions that a client runs as a separate assistant, often with
fewer tools than the main one. Every project gets it as `.claude/agents/<name>.md`, which Claude
Code, Cursor, and VS Code read, and each other client the project uses gets a file of its own:
`.codex/agents/<name>.toml` for Codex, `.agents/agents/<name>.md` for Antigravity, and
`.github/agents/<name>.agent.md` for Copilot.

- **Its tools.** Each file gives the agent only the tools it needs, under the client's own names for
  them. An agent with tools of its own also gets an MCP server's entries, as above, for the clients
  it is installed for.
- **Its clients.** An agent is installed only for clients that can keep it from editing files and
  running commands when it shouldn't. Codex, for example, always lets an agent edit files, so an
  agent that only reads gets no file there, and the plan has no line for it. The agent's
  `README.md`, which `agenticforge show` prints, names the clients it is for.
- **What differs by client.** Cursor and Codex can't keep an agent from the web or from the
  project's other MCP servers. Cursor reads `.claude/agents/` even when an agent isn't for Cursor.
  Copilot CLI can add its default tools to an agent that you select for the main session. In
  Antigravity, an agent that can't run commands can't search or list files, so give it the paths
  to read.

The plan names the clients, the entries named that are already installed, and each file with what
will happen to it. For example, `agenticforge add 19 33` in a project with a `CLAUDE.md` prints:

```text
Clients: claude-code
Plan:
  create        .claude/rules/rust.md
  create        .agents/skills/next-task/SKILL.md
  create        .claude/skills/next-task/SKILL.md
  update block  AGENTS.md
  create        .agenticforge/installed
```

- `create` writes a new file.
- `replace` writes over a file. On a file the record doesn't list, the line ends with
  `(Agenticforge didn't write it)`.
- `update block` writes the list of every installed entry between two marker lines in
  `AGENTS.md`, for agents to read, and leaves the rest of the file as it is. Without `AGENTS.md`,
  `add` creates it.
- The last line writes `.agenticforge/installed`, the record of installed entries.

For an MCP server, `agenticforge add 39` in a project with a `CLAUDE.md`, and with a `.mcp.json`
and a `.codex/config.toml` that hold servers of its own, prints:

```text
Clients: claude-code, codex
Plan:
  edit          .codex/config.toml
                  add mcp_servers.doctrina, which runs agenticforge mcp doctrina
  edit          .mcp.json
                  add mcpServers.doctrina, which runs agenticforge mcp doctrina
  update block  AGENTS.md
  create        .agenticforge/installed
Written again from what they hold, with two-space indentation, which may change how a number is spelled: .mcp.json
```

- `edit` changes entries in a client's configuration file and leaves its other servers and
  settings in it; `create` makes the file. Each line under it names one entry and what happens
  to it: `add`, `replace`, or `remove`, with the command it runs, or the item added to a list.
- A TOML file, such as `.codex/config.toml`, is edited in place: the lines of other tables and
  their comments stay as they are.
- A JSON file that exists is written again from what it holds, which the last line of the plan
  names: every member and value stays, but the spacing becomes two-space indentation, and a
  number may be written another way. A JSON file with comments is refused, since writing it again
  would lose them.

For an agent with a tool of its own, `agenticforge add 41` in a project with a `CLAUDE.md` prints:

```text
Clients: claude-code
Plan:
  create        .claude/agents/security-reviewer.md
  create        .mcp.json
                  add mcpServers.security-reviewer, which runs agenticforge mcp security-reviewer
  update block  AGENTS.md
  create        .agenticforge/installed
```

Without `--yes`, at a terminal, `add` then asks `Apply this plan? [y/N]`, or, when the plan
replaces files Agenticforge didn't write and `--force` wasn't given,
`Apply this plan, replacing the files Agenticforge didn't write? [y/N]`. When the plan replaces
configuration entries too, the question names them: `replacing the entries Agenticforge didn't
write`, or `replacing the files and entries Agenticforge didn't write`. `y` or `yes`, in upper or
lower case, applies the plan and prints `Done.`; anything else, an empty line included, writes nothing
and exits with code 4.

### What `add` leaves alone

- **Installed files.** `add` never changes a file that the record lists, so a rule whose
  **Project details** you filled in stays as it is. Naming an installed entry again adds only the
  files it lacks, such as the copy for a client found since. The same goes for the configuration
  entries of an MCP server, or of an agent with tools of its own: `add` adds only those the record
  lacks, such as Cursor's after you start using Cursor. When there is nothing to add, `add`
  prints `Nothing to add: every entry named is already installed.` and exits with code 0.
- **Entries from another Doctrina commit.** An entry installed by an `agenticforge` built from
  another commit is left as it is, without a copy for a client found since; `agenticforge update`
  brings installed entries to this binary's commit. An agent or an MCP server installed from
  another version of its module is left as it is too.
- **Files and entries you wrote.** A file the plan would write that already exists, but that the
  record doesn't list, is yours, and so is a server of the same name in a configuration file. `add`
  replaces it only with `--force` or your `y` to the question that names it.

### The record

`.agenticforge/installed` lists the clients and each installed entry: its number, kind, name,
the Doctrina commit or the module version it came from, each of its files with a hash of its
content, and each of its entries in a configuration file, with the file, the key, and a hash of
the entry. A rule's file has a second hash, of the rule without its **Project details** values, so
`update` can tell your values from other changes. `add` reads the record first and writes it last, after the files it
lists. Commit it with the project, so the next `add` and `update` know what is installed, and
don't edit it.

### When `add` refuses

`add` checks the whole plan against the project before it writes anything, and before it asks. It
writes nothing and exits with code 3 when a path runs through a symbolic link, a folder stands
where a file goes, two names differ only in case, a file or a configuration entry it didn't write
is in the way with `--yes` but without `--force`, `AGENTS.md`, a configuration file, or the record
is over 1 MiB or isn't UTF-8 text, `AGENTS.md` has its markers out of place, a configuration file
isn't JSON or TOML it can read, such as JSON with comments, or the record isn't in the format
Agenticforge writes or names an entry or a client this `agenticforge` doesn't have. For
example, with your own `.claude/rules/rust.md`, `agenticforge add 19 --yes` prints the plan to
standard output and this to standard error:

```text
error: ".claude/rules/rust.md" already exists
Agenticforge didn't write that file. Pass `--force` to replace it, or move it away, then run the command again.
```

With your own server named `doctrina` in `.mcp.json`, `agenticforge add 39 --yes` marks its line
in the plan `(Agenticforge didn't write it)` and prints:

```text
error: the entry mcpServers.doctrina in ".mcp.json" is there already, and Agenticforge didn't write it
Agenticforge didn't write that entry. Pass `--force` to replace it, or rename or remove it, then run the command again.
```

If a write fails, `add` exits with code 1. The files before that one in the plan may be written,
each whole, and the record isn't, because it comes last.

## `agenticforge update`

`agenticforge update` brings the entries installed in the project in the current folder to the
Doctrina commit that `--version` names, and each agent and MCP server to the version of its module
in this binary, and keeps the values you filled in under each rule's
**Project details**. `agenticforge update <numbers>` updates only the installed entries with those
numbers, written as for `add`. Like `add`, it prints its plan before it writes, asks unless
`--yes` is given, and writes only inside the current folder.

| Flag | What it does |
| --- | --- |
| `--yes` | Applies the plan without asking. Without it, `update` writes nothing unless standard input and standard output are both terminals and you answer `y` |
| `--force` | Also replaces the files and configuration entries you changed and those Agenticforge didn't write, and drops the values the plan lists. Without it, `--yes` refuses such a plan, and the question asks about them |

Flags can come before, between, or after the numbers. Numbers that aren't valid, a number that no
entry has or that is retired, and an argument with no numbers in it, such as `""`, exit with code
2 before the project is read.

### The plan

For each entry from another Doctrina commit:

- **A rule** gets its new text, with each value you filled in under **Project details** in place of
  the new text's placeholder of the same name. A value the new rule adds keeps its placeholder.
- **A skill** gets its new files.
- **A file the layout lists that is missing,** such as the copy for a client found since, is
  created.

For each agent or MCP server from another version of its module, each of its files and its
configuration entries is replaced with the one this version writes, and one that is missing is
added.

An entry already at this commit or version gets only what it lacks, as `add` gives it. Entries named
that aren't installed are listed as `Not installed, left out:` and left out. When nothing would
change, `update` prints `Nothing to update: the installed entries are up to date.` and exits with
code 0.

For example, in a project with a `CLAUDE.md`, whose `rust` rule and `next-task` skill an older
`agenticforge` added before the project had one, `agenticforge update` prints:

```text
Clients: claude-code
Plan:
  merge         .claude/rules/rust.md
  replace       .agents/skills/next-task/SKILL.md
  create        .claude/skills/next-task/SKILL.md
  update block  AGENTS.md
  replace       .agenticforge/installed
```

`merge` writes a rule's new text with your values in it. The other actions are those of `add`.

### What needs your agreement

- **A file you changed.** A file that no longer holds what Agenticforge wrote is marked
  `(changed since Agenticforge wrote it)`. For a rule, only a change outside its values counts, so
  filling in **Project details** doesn't make it one. A file that differs only in its line
  endings, `\r\n` where Agenticforge wrote `\n`, counts as unchanged, and the update writes it
  with `\n`.
- **A file Agenticforge didn't write,** where the plan creates one, is marked
  `(Agenticforge didn't write it)`, as for `add`.
- **A configuration entry** that you changed, or that Agenticforge didn't write where the plan
  adds one, is marked the same way on its line in the plan.
- **A value the new rule has no name for.** When Doctrina removes or renames a value, the plan
  lists what you filled in for it, under
  `Values dropped from <file>, which the new rule has no name for:`.

`--force`, or your `y` to the question, replaces the marked files and entries, a rule you changed
with its new text and your values, and drops the values listed. The question names entries as it
names files: `replacing the entries marked`, or `replacing the files and entries marked`. Without `--yes`, at a terminal, the
question names what the plan needs: `Apply this plan, replacing the files marked? [y/N]`,
`Apply this plan, dropping the values listed? [y/N]`, or
`Apply this plan, replacing the files marked and dropping the values listed? [y/N]`, or, when the
only marks are on files Agenticforge didn't write, the question `add` asks.

### When `update` refuses

`update` checks the whole plan against the project before it writes anything, and before it
asks. It writes nothing and exits with code 3 for every reason `add` does; when `--yes` is given
without `--force` and the plan has a file or an entry you changed or a value it drops; and when a rule's
**Project details** can't be read: the section is missing or there twice, a bullet in it isn't
`- **Name:** value`, a name is given twice, or a code block in the rule never closes. For example,
with `next-task` changed since an older `agenticforge` added it, `agenticforge update --yes`
prints the plan to standard output and this to standard error:

```text
error: ".agents/skills/next-task/SKILL.md" changed since Agenticforge wrote it
Nothing was written. Pass `--force` to replace your changes with the new version, or leave its entry's number out, then run the command again.
```

If a write fails, `update` exits with code 1, as `add` does.

## `agenticforge remove`

`agenticforge remove <numbers>` removes the installed entries with those numbers from the project
in the current folder: the files and the configuration entries the record lists for them, their
rows in the `AGENTS.md` block, and their lines in the record. The numbers are written as for `add`. Like `add`, it prints its plan
before it writes, asks unless `--yes` is given, and writes only inside the current folder.

| Flag | What it does |
| --- | --- |
| `--yes` | Applies the plan without asking. Without it, `remove` writes nothing unless standard input and standard output are both terminals and you answer `y` |
| `--force` | Also removes the files and configuration entries you changed since Agenticforge wrote them. Without it, `--yes` refuses such a plan, and the question asks about them |

Flags can come before, between, or after the numbers. `remove` without numbers, and with numbers
that aren't valid, exits with code 2 before the project is read.

### The plan

`remove` takes each entry's files from the record, so it also removes an entry that this
`agenticforge` doesn't have, such as one a newer `agenticforge` added; `add` and `update` refuse a
record that lists one. A number that the record doesn't list is listed as
`Not installed, left out:` and left out, and a number that no entry has, or that is retired, exits
with code 2. When no entry named is installed, `remove` prints
`Nothing to remove: no entry named is installed.` and exits with code 0.

For example, in a project with a `CLAUDE.md`, after `agenticforge add 19 33`,
`agenticforge remove 33` prints:

```text
Clients: claude-code
Plan:
  remove        .agents/skills/next-task/SKILL.md
  remove        .claude/skills/next-task/SKILL.md
  update block  AGENTS.md
  replace       .agenticforge/installed
```

- `remove` deletes a file the record lists. A recorded file that is already gone is left out of
  the plan.
- `edit` takes the entries that the record lists for an MCP server, or for an agent with tools of
  its own, out of a configuration file, each on a line `remove <key>`, and leaves the file's other
  servers and settings in it. An entry that is already gone is left out of the plan.
- `update block` writes the list of the entries left between the markers in `AGENTS.md`, or
  "Nothing is installed." when none is left.
- The last line writes the record without the entries removed. It keeps the clients.

The folders the files were in stay, even when the removal leaves them empty, such as
`.agents/skills/next-task/`. Git doesn't track an empty folder, so a commit doesn't include them.

### What needs your agreement

A file that no longer holds what Agenticforge wrote is marked
`(changed since Agenticforge wrote it)`, and removing it deletes your changes. For a rule, that
includes the values you filled in under **Project details**, unlike for `update`, which keeps
them. A file that differs only in its line endings, `\r\n` where Agenticforge wrote `\n`, counts
as unchanged. A configuration entry you changed is marked the same way. `--force`, or your `y` to
the question, removes the marked files and entries. Without `--yes`, at a terminal, the question
is `Apply this plan, removing the files marked? [y/N]` when a file is marked, with
`the entries marked` or `the files and entries marked` when entries are, and
`Apply this plan? [y/N]` when nothing is.

### When `remove` refuses

`remove` checks the whole plan against the project before it writes anything, and before it asks.
It writes nothing and exits with code 3 when a path runs through a symbolic link, a folder stands
where a file goes, or two names differ only in case; when `--yes` is given without `--force` and
the plan has a file or an entry you changed; when `AGENTS.md`, a configuration file, or the record
is over 1 MiB or isn't UTF-8 text, `AGENTS.md` has its markers out of place, or a configuration
file isn't JSON or TOML it can read; when the record isn't in the format Agenticforge writes, or names a
client this `agenticforge` doesn't know; and when an entry the plan leaves installed is one this
`agenticforge` doesn't have, since the block must list it. For example, with the values of `rust`
filled in, `agenticforge remove 19 --yes` prints the plan to standard output and this to standard
error:

```text
error: ".claude/rules/rust.md" changed since Agenticforge wrote it
Nothing was written. Copy what you need from the file, then pass `--force` to remove it, or leave its entry's number out, then run the command again.
```

If a removal fails, `remove` exits with code 1. The files before that one in the plan may be
removed already, and the record isn't written, because it comes last.

## `agenticforge mcp`

`agenticforge mcp <name>` runs the Model Context Protocol (MCP) server `<name>` on standard input
and output. MCP is the protocol that AI coding agents use to call tools that another program
provides. You don't run this command yourself: an agent's client, such as Claude Code or Codex,
starts it as a child process from its MCP configuration, where `agenticforge add` puts it. It takes one argument, the server's
name, and one flag:

| Flag | What it does |
| --- | --- |
| `--root` | Serves the project in the folder named after it, instead of the one in the current folder. A relative folder is read from the current folder. The flag can come before or after the name |

- It reads one message per line from standard input, in JSON-RPC 2.0, the request-and-response
  format of JSON objects that MCP uses, and writes each response as one line of JSON on standard
  output. Standard output carries nothing else.
- It speaks two versions of MCP on the same connection: 2025-11-25, which starts with
  `initialize`, and 2026-07-28, in which every request names its version in `_meta`.
- It answers a message it can't read, such as text that isn't JSON or a line longer than 1 MiB
  (1,048,576 bytes), with a JSON-RPC error, and goes on reading.
- It exits with code 0 when standard input closes.

This version has three servers built in: `doctrina`, `roadmap`, and `security-reviewer`, which
serves the tool of the agent of that name. The tools of `doctrina` read only the copy of Doctrina
in the binary, at the commit that `--version` names, so an agent can look up a rule or a skill that
the project hasn't installed:

| Tool | Arguments | What it gives |
| --- | --- | --- |
| `list_entries` | optional `kind`, `"rule"` or `"skill"` | each rule and skill on a line of its own, as `<number> <kind> <name>: <summary>` |
| `get_entry` | `number` or `name`, not both | the rule's or skill's text, as `show` prints it, followed by each other file of a skill that has more than one |
| `search` | `query`, 1 to 1,000 characters | each rule and skill whose name or text contains the query within one line, ignoring case, then up to 5 of its matching lines, each with its file and line number |

The tools of `roadmap` read the roadmap and the decision records of the project, kept as
Doctrina's `roadmap-and-docs.md` rule describes, so an agent can find the next task without
reading the whole roadmap. They read `docs/roadmap.md`, and the decision records in `docs/adr/`,
one file each, or, when that folder is missing, the sections of `docs/decisions.md`. They read
the files again at each call, never follow a symbolic link, read at most 1 MiB (1,048,576 bytes)
of a file, and write nothing:

| Tool | Arguments | What it gives |
| --- | --- | --- |
| `next_task` | none | the first task that isn't ticked and whose `Depends` tasks are all ticked, with its line number and its whole text, or, when there is none, the tasks that the first unticked one waits on |
| `get_task` | `id`, such as `"M1.2"` | the task's state, which is ticked, unblocked, or blocked and by which tasks, its line number, and its whole text |
| `list_tasks` | optional `milestone`, such as `"M2"`, and optional `state`: `"ticked"`, `"unblocked"`, or `"blocked"` | each task, or each one of that milestone or in that state, on a line of its own, as `<ID> — <title> — <state>` |
| `get_decision` | `id`, such as `"ADR-0008"` | the record's whole text: the file in `docs/adr/` whose name starts with its number, or its section of `docs/decisions.md` |

The tool of `security-reviewer` finds credentials in the project's files: private keys, and the keys
and tokens of Anthropic, AWS, crates.io, GitHub, GitLab, npm, OpenAI, PyPI, Slack, and Stripe. It
knows each one by the form that its owner documents, so it can't find a password, or any other
secret without such a form. It never shows a secret, only the prefix that all credentials of its
kind share, and it writes nothing:

| Tool | Arguments | What it gives |
| --- | --- | --- |
| `secret-scan` | optional `path`, a file or a folder in the project, such as `"src"`; without it, the whole project | how many files it searched; each credential on a line of its own, as `<path>:<line>: <kind>, <prefix>[REDACTED]`; and what it didn't search, with the reason |

It searches files whether Git tracks them or not. It leaves out symbolic links, binary files, files
of more than 16 MiB (16,777,216 bytes), folders with more than 100,000 entries, and the folders
named `.git`, `.venv`, `node_modules`, and `target`, unless `path` leads into one. It stops once it
has looked at 100,000 files and folders or searched 512 MiB, and names the folders that are left.

A tool that can't do what it was asked, for example because `get_entry` got a number that no rule
or skill has, or the project has no `docs/roadmap.md`, answers with an error result that says
what went wrong, and the server goes on. Any other name is unknown, and the command exits with
code 2.

For example, `agenticforge mcp no-such-server` prints this to standard error and exits with code
2, without reading standard input:

```text
error: unknown MCP server "no-such-server"
Run `agenticforge --help` to see how to use it.
```

## Output

- Results go to standard output, as plain text with no colors. `agenticforge mcp` is the
  exception: its standard output carries only MCP messages.
- Errors go to standard error, as two lines. The first starts with `error: ` and says what went
  wrong; the second says what you can do about it.
- An error shows the argument it is about in double quotes, escaped the way Rust escapes a
  string: a line break shows as `\n`, an invisible or combining character as `\u{…}`, and bytes
  that aren't valid text as `�`, the replacement character. An argument can't change your
  terminal's colors or add lines of its own to the message.

For example, `agenticforge --no-such-flag` prints this to standard error and exits with code 2:

```text
error: unknown flag "--no-such-flag"
Run `agenticforge --help` to see how to use it.
```

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success, including a prompt left empty, an `add` with nothing to add, an `update` with nothing to update, and a `remove` with nothing to remove |
| 1 | The command failed while running: for example, its output couldn't be written because a pipe closed or a disk was full, `agenticforge mcp` couldn't read standard input, or `add`, `update`, or `remove` couldn't read the project or write or remove a file |
| 2 | The command line or the typed numbers were invalid: an unknown command or flag, another argument after `--help` or `--version` or after a command's last argument, `--kind` without a kind or with an unknown one, `show` without a number or with one that isn't a number, is retired, or no entry has, `add` or `remove` without numbers, `update` with an argument that holds no numbers, `add`, `update`, or `remove` with numbers that aren't valid, `--client` without a client or with an unknown one, a line typed at the prompt longer than 4,096 bytes, `mcp` without a server name, `--root` without a folder, or an unknown MCP server |
| 3 | `add`, `update`, or `remove` refused the plan before writing anything: a symbolic link, a file or a configuration entry in the way that Agenticforge didn't write, a file or an entry you changed, a value the update would drop, an `AGENTS.md` or a configuration file it can't edit, a rule whose **Project details** it can't read, or a record it can't read or that names an entry or a client this `agenticforge` doesn't have |
| 4 | `add`, `update`, or `remove` wrote nothing because the plan wasn't agreed to: you answered something other than `y`, or standard input or standard output isn't a terminal and `--yes` was missing |
