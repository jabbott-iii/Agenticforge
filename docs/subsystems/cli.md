# Subsystem: `cli`

The `agenticforge` command: its arguments, its prompt, its commands, its output, and its exit
codes. It is the public face of everything else, and the only part that prints to the terminal.
It has no full-screen interface and no colors ([ADR-0013](../adr/0013-no-unsafe-code.md)), and its
argument parser is written here ([ADR-0002](../adr/0002-no-third-party-code.md)). Task M2.3 built
the parser, the output, `--help`, `--version`, and the first exit codes in `src/cli/`; task M4.2
added `mcp`, task M2.4 `list` and `show`, task M2.7 `add`, the number syntax, and the prompt, task
M3.2 `update`, task M3.3 `remove`, and tasks M4.6 and M4.7 the installing of MCP servers and agents.
[`docs/cli.md`](../cli.md) is the user reference.

## Why line prompts and a small parser

A full-screen interface needs raw terminal mode, which needs `unsafe` code or a third-party crate;
printing a numbered list and reading one line works in every terminal, over SSH, and in scripts.
A general argument-parsing library is third party, and Agenticforge has seven commands with few
flags, so a parser written for exactly them is small and fully testable. The cost is no arrow-key
navigation, no search as you type, and help text written by hand.

## Commands

This table is the whole design, with the task that builds each row. [`docs/cli.md`](../cli.md)
lists only what is built.

| Command | What it does | Task |
| --- | --- | --- |
| `agenticforge` | Prints the numbered list and, on a terminal, asks for numbers to add | M2.7 |
| `agenticforge list [--kind rule\|skill\|agent\|mcp-server]` | Prints every entry, grouped by kind: number, name, summary | M2.4; `agent` and `mcp-server`, M4.3 |
| `agenticforge show <number>` | Prints an entry: a rule's or skill's text, or a module's `README.md` | M2.4; modules, M4.3 |
| `agenticforge add <numbers> [--client <name>]… [--yes] [--force]` | Plans, confirms, and copies entries into the current folder | M2.7 |
| `agenticforge update [<numbers>] [--yes] [--force]` | Brings installed entries to the binary's version, keeping **Project details** | M3.2 |
| `agenticforge remove <numbers> [--yes] [--force]` | Removes installed entries and their configuration entries | M3.3; configuration entries, M4.6 |
| `agenticforge mcp <name> [--root <dir>]` | Runs an MCP server module over stdio | M4.2; `--root`, M4.5 |
| `agenticforge --help`, `--version` | Prints help or the version, and with `--version` the Doctrina commit | M2.3; the Doctrina commit, M2.4 |

`--client` takes `claude-code`, `codex`, `cursor`, `antigravity`, or `copilot`, and adds that
client's bridges even when the project has none of its markers yet ([`clients.md`](clients.md)). `--yes`
applies the plan without asking. `--force` also replaces or removes the files the plan lists as
conflicts, which are otherwise changed only if the user agrees at the prompt
([`install.md`](install.md), "Checks before writing").

## Arguments and the command tree

Built in M2.3 as described here. `COMMANDS` in `src/cli/args.rs` is the one list of the commands
and their flags. The parser accepts only what it lists, `--help` prints it, and the test in
`tests/cli_doc.rs` compares it with `docs/cli.md`, so the three can't disagree.

```rust
pub struct Command {
    pub name: &'static str,        // "agenticforge", "agenticforge mcp"
    pub usage: &'static str,       // the usage line `--help` prints
    pub summary: &'static str,     // what `--help` says it does, under "Commands:"
    pub flags: &'static [Flag],
}

pub struct Flag {
    pub name: &'static str,        // "--help"
    pub summary: &'static str,     // what `--help` says it does
    pub(crate) request: Request,   // what the parser returns for it
}

pub const COMMANDS: &[Command];    // `agenticforge` itself first
```

M2.3 settled what the design left open:

- An argument that starts with `-` is a flag, and every flag has the long form only, so `-h`, a
  lone `-`, and `--help=all` are unknown flags. An argument that isn't a flag names a command.
- `--help` and `--version` must each be the only argument; anything after one is an error.
- With no arguments, `agenticforge` printed the help until M2.7 gave it the list and the prompt.
- The parser reports the first problem it finds and stops.
- An error shows the argument it is about the way Rust's `{:?}` shows a string: in double quotes,
  with control and invisible characters escaped, so a hostile argument can't move the cursor,
  recolor the terminal, or reverse the text. Bytes that aren't valid UTF-8, or UTF-16 on Windows,
  show as U+FFFD, the replacement character.

M4.2 added the first command after the root, `agenticforge mcp <name>`:

- `--help` lists each command after the root under "Commands:", with its usage line and summary
  aligned after the longest usage line, between the usage and the flags.
- `mcp` must be the first argument, spelled in lowercase. It takes one more argument, the
  server's name, which the parser keeps as it was typed for the command to look up in
  `catalog::servers()`, the servers of the modules compiled in (M4.3; until then
  `mcp::SERVERS`; from M4.7, the servers of `Context::catalog`), and, from M4.5, the flag `--root`.
  A missing name, a name that starts with
  `-`, and a second name are usage errors, and so is a name that isn't a server, reported before
  standard input is read.
- `run` takes standard input as well as the output, and only `mcp` reads it: it hands standard
  input and standard output to `mcp::serve` ([`mcp.md`](mcp.md)).

M4.5 added `--root <dir>` to `mcp`, for the `roadmap` server, which reads the project it serves:

- The name and `--root` come in either order. The argument after `--root` is the folder, even one
  that starts with `-`, so a folder named `--help` can be served. `--root` without a folder, with
  an empty one, or given twice is a usage error.
- `mcp` gives `mcp::serve` an `mcp::Context` with that folder, or, without `--root`, with the root
  of `Context::project`, the current folder. The folder isn't checked here: a server that reads
  the project reads it through `install::Project`, and `roadmap` reports a missing roadmap with
  the root it looked in.

M2.4 added `agenticforge list` and `agenticforge show <number>`, which read the catalog compiled
into the binary ([`catalog.md`](catalog.md)):

- **Flags of a command.** A `Flag` of the root stands alone and asks for something of its own, its
  `request`; a flag of another command changes what that command does, so its `request` is
  `None`, and the command's own parser reads it. `--help` lists only the root's flags, and each
  other command's flags appear in its usage line, such as
  `agenticforge list [--kind rule|skill|agent|mcp-server]`.
- **`--kind`** takes the next argument, a kind's name in lowercase: `rule`, `skill`, `agent`, or
  `mcp-server`, from `Kind::ALL` and `Kind::name`; M4.3 added the last two. A missing kind, an
  unknown one, an argument other than `--kind`, and anything after the kind are usage errors. A
  kind with no entries prints nothing and exits with code 0.
- **The layout of `list`.** Each kind with entries gets a heading, `Rules:`, `Skills:`, `Agents:`,
  or `MCP servers:`, in the order of `Kind::ALL`, and a blank line separates the kinds. Within a kind, the entries are in
  the order of their numbers, so a rule numbered after the skills still sits with the rules. A
  line holds two spaces, the number right-aligned, two spaces, the name padded to the longest
  name, two spaces, and the summary; the widths come from the entries printed.
- **Long summaries.** A line has at most 100 characters, `LIST_WIDTH` in `src/cli/mod.rs`. A
  longer summary ends after the last whole word that fits, followed by `…`, and a comma,
  semicolon, or colon before the `…` is dropped. When even the first word doesn't fit, the cut
  falls inside that word, and when the number and the name leave no room, the summary is left
  out. The limit counts characters, not terminal columns: measuring the columns of every Unicode
  character needs a table that this repository would have to write
  ([ADR-0002](../adr/0002-no-third-party-code.md)), and every summary is ASCII today.
- **The number of `show`** is one or more of the digits 0 to 9, up to `u32::MAX`, with leading
  zeros allowed. An argument that starts with `-`, such as `-5`, is an unknown flag, and anything
  else that isn't a number, such as `+5`, `1.5`, or a digit of another script, is an invalid
  entry number. Both are usage errors, found before the catalog is read.
- **What `show` prints.** A number that no entry has, and a retired one, exit with code 2, with
  the error from `catalog::find` and the advice to run `agenticforge list`. Otherwise `show`
  prints the entry's main file, `Entry::main_file`, byte for byte: a rule's `<name>.md`, a
  skill's `SKILL.md`, front matter included, or an agent's or MCP server's `README.md` (M4.3). An
  entry's other files aren't printed. An entry
  without its main file means the generated index is wrong: it exits with code 1 and asks for a
  bug report, as a wrong MCP server definition does.
- **`--version`** prints a second line, `Doctrina commit <hash>`, with the full hash of
  `catalog::DOCTRINA_COMMIT`. The first line stays `agenticforge <version>`, so a script that
  reads only that line still works.

M2.7 added `agenticforge add` and the prompt, the first commands that read or write a project:

- **The context.** `run` takes a `Context` with three parts: standard input; the `Interaction`,
  `Terminal` when standard input and standard output are both terminals
  (`std::io::IsTerminal`), and `Script` otherwise; and the `Project`, which `main` makes from the
  current folder, `Project::new(".")`. Only `add`, the prompt, and `mcp` use it, so the tests run
  every other command with `Script` and a folder that doesn't exist. M4.7 added a fourth part, the
  `Catalog` that every command reads. `main` passes `catalog::CATALOG`, and a test can pass one with
  entries that the binary doesn't have ([`catalog.md`](catalog.md)).
- **The arguments of `add`.** Its flags may come anywhere after `add`, and `--client` may come
  more than once; every other argument is read as numbers ("Numbers" below). `--client` takes the
  next argument, one of the names of `Client::name`. `add` without numbers, `--client` without a
  client, an unknown client, and an argument that starts with `-` but isn't one of the three flags
  are usage errors.
- **What `add` does,** in `add` in `src/cli/add.rs`, in this order: it looks up every number in
  the catalog, so an unknown or retired one exits with code 2 before the project is read; plans,
  as "The record of installed entries" in [`install.md`](install.md) describes; prints the plan;
  checks the plan, with consent to replace the conflicts, so a plan that can't be applied is
  refused before anyone is asked; asks, or takes `--yes`; checks the plan it will apply again;
  applies it; and prints `Done.`. Without consent, a conflict is still a `CreateFile`, which the
  second check refuses with exit code 3.
- **MCP servers** (M4.6). `Planned::settings` plans each entry that `clients::server_entries`
  gives an MCP server and the record doesn't list, as an edit of its file: `Holds::Nothing`, or,
  when the file already has an entry at that key, a conflict, `Conflict::NotWritten`, kept for
  each entry in `entry_conflicts`, which consent turns into `Holds::Anything`. `Edits` gathers the
  edits of each file into one `Change::EditConfig`, reading each file once through
  `Project::read_config`. The record keeps each entry's hash and the module's version.
- **Agents** (M4.7). An agent's files are planned like a skill's: `clients::files` gives the text of
  each one, and `add` creates those that the record doesn't list. An agent with tools of its own
  also gets its server's entries, like an MCP server's. The record keeps the module's version, each
  file's hash, and each entry's. When the catalog lacks an agent's module, description, or
  instructions, the catalog is wrong: `add` and `update` write nothing, and exit with code 1 and the
  advice to report a bug. Until M4.7, `add` refused an agent's number with exit code 2 (the
  maintainer's choice on 2026-12-09, in task M4.3).
- **The question.** `Apply this plan? [y/N] `, or, when the plan has conflicts and `--force` wasn't
  given, `Apply this plan, replacing the files Agenticforge didn't write? [y/N] `. The answer is
  `y` or `yes` in any case, with spaces around it or not; anything else, and the end of input,
  declines with exit code 4. Agreeing replaces the conflicts, since the question named them.
- **Nothing to add.** When no file is missing and the record wouldn't change, `add` prints
  `Nothing to add: every entry named is already installed.` and exits with code 0 without asking.

M3.2 added `agenticforge update`, and moved what `add` and `update` share into
`src/cli/planned.rs`: `Recorded`, which reads the record, its entries, and its clients, and plans
the closing changes, the block and the record; `written`, a file's line in the record; and
`Planned`, a plan with what needs the user's consent, which prints it, asks, and applies it.

- **The arguments of `update`.** Its flags, `--yes` and `--force`, may come anywhere after
  `update`, and every other argument is read as numbers. Without numbers, it updates every
  installed entry. An argument with only separators in it, such as `""`, is a usage error, so a
  script that builds an empty list doesn't update everything by mistake.
- **What `update` does,** in `update` in `src/cli/update.rs`: it looks up every number, so an
  unknown or retired one exits with code 2 before the project is read; reads the record; and plans
  each installed entry named, or each one, as "Updating a rule" in [`install.md`](install.md)
  describes. An entry named that isn't installed is listed in a note, `Not installed, left out:`,
  and skipped. An entry at this binary's commit gets only the files its layout lists and the
  record lacks, as with `add`. When the plan has no changes, `update` prints the note, if any, and
  `Nothing to update: the installed entries are up to date.`, and exits with code 0. Otherwise
  `Planned::apply` goes on as for `add`.
- **MCP servers in `update`** (M4.6). An MCP server whose recorded version isn't this binary's
  module's gets each entry planned again, with `Holds::Hash` of the recorded entry, so an entry
  the user changed is a conflict, `Conflict::Changed`; an entry that already holds what the new
  version writes is left out of the plan, and one that is missing is added.
- **What needs consent.** Three things: a file Agenticforge didn't write where the plan creates
  one, as for `add`; a file the user changed since Agenticforge wrote it; and a value the new rule
  has no name for, which the merge would drop. `--force`, or `y` to the question, agrees to all
  three. With `--yes` alone, a file the user changed refuses the plan with
  `install::Error::Changed`, the first in the order of the plan, and a dropped value with
  `Error::Drops`, both with exit code 3.
- **The questions.** `Apply this plan, replacing the files marked? [y/N] ` when a file the user
  changed is marked, `Apply this plan, dropping the values listed? [y/N] ` when values are dropped,
  and `Apply this plan, replacing the files marked and dropping the values listed? [y/N] ` for
  both. With only files Agenticforge didn't write, it is the question `add` asks, and with
  `--force` it is `Apply this plan? [y/N] `.
- **A rule that can't be merged.** When an installed rule's **Project details** can't be read,
  `update` refuses the whole plan with `Error::Merge` and exit code 3, and asks the user to fix the
  section or leave the entry's number out. When the new text can't be read, the catalog is wrong:
  exit code 1, with the advice to report a bug. A rule's file that is too large to read or isn't
  UTF-8 refuses the plan with exit code 3 too, since it can't be merged; a skill's file like that
  is a file the user changed.

M3.3 added `agenticforge remove`, in `src/cli/remove.rs`, which shares `Recorded` and `Planned` with
`add` and `update`:

- **The arguments of `remove`.** Its flags, `--yes` and `--force`, may come anywhere after
  `remove`, and every other argument is read as numbers, which it needs: `remove` without numbers,
  or with only separators, is a usage error. `update` and `remove` read their arguments with one
  function, `numbers_and_flags` in `src/cli/args.rs`.
- **What `remove` does.** It reads the record with `Recorded::read_any`, which keeps an entry this
  binary's catalog doesn't have, such as one whose number was retired since, instead of refusing
  the record, as `add` and `update` do: `remove` knows an entry's files from the record alone. A
  number the record lists is removed, whatever the catalog holds; a number it doesn't list is
  looked up in the catalog, so one that no entry has exits with code 2, and one that names an
  entry goes into the note `Not installed, left out:`. For each file the record lists for an
  entry removed, it plans a `RemoveFile`, and leaves out a file that is already missing; and for
  each configuration entry it lists, a `ConfigEdit::Remove` with `Holds::Hash` of the record's
  hash, leaving out an entry that is missing (M4.6). The block
  then lists the entries left, each of which must be one the catalog has, or the plan is refused
  with `Error::RecordedEntry` and exit code 3, and the record drops the entries removed. When no
  entry named is installed, `remove` prints the note, if any, and
  `Nothing to remove: no entry named is installed.`, and exits with code 0.
- **What needs consent.** A file the user changed since Agenticforge wrote it, judged as `update`
  judges a skill: its hash, as it is or with each `\r\n` read as `\n`, must be the record's. For a
  rule, the values filled in under **Project details** count as a change, since removing the file
  deletes them; this is the maintainer's choice on 2026-12-08. A file too large to read or that
  isn't UTF-8 counts as changed. `--force`, or `y` to the question, agrees; with `--yes` alone,
  the first changed file in the plan refuses it with `Error::Removes` and exit code 3.
- **The question.** `Apply this plan, removing the files marked? [y/N] ` when a file is marked,
  and `Apply this plan? [y/N] ` otherwise. `Planned::question` builds each question from what the
  plan needs consent for, in the order replacing, removing, and dropping, so a plan that needs
  more than one names each; no command makes such a plan with a removal today. Since M4.6 it names
  what is marked: `the files`, `the entries`, or `the files and entries`, as in
  `Apply this plan, removing the entries marked? [y/N] `. A changed configuration entry, with
  `--yes` alone, refuses the plan with `Error::RemovesEntry`, and one in the way of `add` with
  `install::Error::Entry`, both with exit code 3.
- **What stays.** The folders the files were in, even when empty, the maintainer's choice on
  2026-12-08, and the clients the record lists, with those the project's markers show, as for
  `update`.

## Numbers

`<numbers>` is one or more numbers or ranges, separated by spaces or commas: `3 7 12-14` or
`3,7,12-14`. A range `a-b` needs `a <= b`. At most 1,000 numbers are expanded from one input, so a
typo such as `1-100000` is refused instead of planned. A number that was never used, or that is
retired, is an error that names it, and nothing is installed.

Built in M2.7 as `parse` and `Numbers` in `src/cli/numbers.rs`, which settled these details:

- A tab separates items too, and a run of separators counts as one, so `,3,,7 ,` is `3 7`. Text
  with no items gives no numbers: at the prompt that quits, and `add` with only separators is a
  usage error, as `add` without numbers is.
- A number is what `show` takes: the digits 0 to 9, up to `u32::MAX`. A range is two numbers and
  one `-`, so `3-`, `-3`, and `1-2-3` are invalid items, each named in the error.
- The 1,000 counts each number in each range, and a number given twice twice, across every
  argument of one `add` or one typed line. A range is measured before it is expanded, so
  `0-4294967295` is refused without building a set of four billion numbers. `MAX_NUMBERS` holds
  the limit.
- Each number is planned once, in order, however many times it was given.

## The prompt

With no arguments, when standard input and standard output are both terminals
(`std::io::IsTerminal`), `agenticforge` prints the list and then:

```text
Numbers to add (for example 1 4 7-9), or press Enter to quit:
```

It reads one line, plans, prints the plan, and asks `Apply this plan? [y/N]`. When standard input
isn't a terminal, it prints the list and exits, and `add`, `update`, and `remove` refuse to write
without `--yes`.

Built in M2.7 as `prompt` in `src/cli/mod.rs`, which settled these details:

- The prompt is `Terminal` only when standard output is a terminal too, so `agenticforge | less`
  prints the list without asking a question no one would see.
- The line is read through `Read::take`, so at most 4,098 bytes are held; a line longer than
  4,096 bytes without its line break, `MAX_LINE`, exits with code 2. A `\r` before the `\n` is
  dropped, and bytes that aren't UTF-8 become U+FFFD, which no number contains.
- The end of input, an empty line, and a line with no numbers exit with code 0. Other numbers run
  `add` with no flags, which prints the plan and asks the question above; the answer is the next
  line.

## Output

- Results go to standard output, as plain text. Errors go to standard error, starting with
  `error: ` and ending with what the user can do.
- The plan lists each path with what will happen to it: `create`, `replace`, `merge`,
  `update block`, `remove`, or `edit`, and for each MCP server the exact command a client will
  run, as MCP's security guidance asks of installers. Built in M2.7 for `create`, `replace`, and
  `update block`: the plan opens with `Clients: ` and the clients' names, or `none`; then, when
  any entry named is installed, `Already installed, left as they are: ` and their names; then
  `Plan:`, and one line for each change, in the order it is applied: two spaces, the action padded
  to 12 characters, two spaces, and the path, with `  (Agenticforge didn't write it)` after a
  conflict. M3.2 added `merge`, a rule's new text with the project's values in it; the mark
  `  (changed since Agenticforge wrote it)`; the note `Not installed, left out: ` in place of
  `add`'s; and, after the changes, for each rule that drops values,
  `Values dropped from <path>, which the new rule has no name for:` and each value as its bullet,
  `- **Name:**` and the text, with each line indented by two spaces. A value comes from the
  project, so each character that Rust's `{:?}` escapes, other than a line break, a tab, a quote,
  or a backslash, is escaped as `{:?}` escapes it, and a value can't move the cursor or recolor
  the terminal. M3.3 added `remove`, which deletes a file, with the same mark for a file the user
  changed. M4.6 added `edit`, a change to entries in a configuration file that exists, or
  `create` when it doesn't, followed by a line for each entry, indented by 18 spaces: `add`,
  `replace`, or `remove`, the key, and for an entry set, `, which runs ` and the command with its
  arguments. Each line takes the marks a file takes.
  After the changes, a note names each JSON file that exists and that the plan writes again:
  `Written again from what they hold, with two-space indentation, which may change how a number
  is spelled: ` and the paths, separated by `, `.
- Library code never prints; the CLI writes through one output type, so tests can capture it.
  Built in M2.3: `Output` in `src/cli/output.rs` holds the writers for standard output and
  standard error, which `main` takes from the process and tests replace with byte vectors. It
  flushes each result, so a write that fails is reported with exit code 1 instead of being lost
  when the process exits. An error is two lines: `error: ` with the error and each of its sources,
  joined with `: `, then the advice. `agenticforge mcp` writes its messages to `Output`'s
  standard output directly, and its errors as any other command's.

## Exit codes

Task M2.3 fixed these numbers, in the `Exit` enum in `src/cli/exit.rs`, with 0, 1, and 2. Task
M2.7 added 3, `Refused`, and 4, `Declined`, with `add`, and `docs/cli.md` lists all five. Task
M3.2 gave `update` the same codes and added reasons to 1 and 3, and task M3.3 gave `remove` the
same codes.

| Code | Meaning |
| --- | --- |
| 0 | Success, including a prompt the user left empty |
| 1 | The operation failed while running, for example a file couldn't be written, `agenticforge mcp` couldn't read standard input, or a rule in the catalog can't be merged, which is a bug |
| 2 | The command line or the typed numbers were invalid, including an unknown kind, a number that no entry has or that is retired, and an unknown MCP server |
| 3 | The plan was refused before anything was written: a symbolic link, a path outside the root, a file or a configuration entry Agenticforge didn't write, a configuration file that can't be read as JSON or TOML, a record that lists an entry or a client the binary doesn't have, except for an entry that `remove` removes, or, for `update` and `remove`, a file or a configuration entry the user changed, and, for `update`, a value the plan drops or a rule whose **Project details** can't be read |
| 4 | The user declined the plan, or input wasn't a terminal and `--yes` was missing |

## Invariants

1. Every command, flag, and exit code is in `docs/cli.md`, and everything in `docs/cli.md` exists.
2. No command writes before it has printed its whole plan.
3. Without a terminal and without `--yes`, no command writes.
4. Invalid input writes nothing and exits with code 2.
5. Nothing but MCP messages reaches standard output while `agenticforge mcp` runs.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | `tests/cli_doc.rs` compares `COMMANDS` and `Exit::ALL` with `docs/cli.md`, and checks that it catches a renamed, missing, or reordered flag, an extra command, and an extra or missing exit code (M2.3) |
| 2 to 4 | end-to-end tests in `tests/cli.rs` with the built binary, standard input closed, in a temporary copy of the fixture project `tests/fixtures/projects/claude-code/`: `add` with `--yes` writes the files, the block, and the record, compared with the snapshots in `tests/snapshots/`; `add` again changes nothing; `add` one entry at a time leaves the same project as both at once; and without `--yes`, with a file in the way, and with an unknown number, `add` writes nothing (M2.7) |
| 4, for the command line | unit tests in `src/cli/args.rs` for each form of argument and each error, including an empty argument, one that isn't UTF-8, and one with control characters; end-to-end tests in `tests/cli.rs` of `--help`, `--version`, an unknown flag, and a standard output that fails (M2.3) |
| `list` and `show` | unit tests in `src/cli/args.rs` for `--kind` and the number of `show`, each with every error, and in `src/cli/mod.rs` for the layout of `list` with fixture entries, the shortening of a summary, every entry of the catalog within 100 characters, the text `show` prints for a rule and a skill, and each error with its exit code; end-to-end tests in `tests/cli.rs` of `list`, `list --kind`, `show`, and their errors (M2.4); in `src/cli/mod.rs`, `list_shows_agents_then_mcp_servers_after_the_skills`, and in `src/catalog/mod.rs`, `finds_a_module_s_readme_as_its_main_file` (M4.3) |
| number parsing | unit tests in `src/cli/numbers.rs` for every form, every error, and the 1,000-number limit, and in `src/cli/args.rs` for the arguments of `add`, each with every error (M2.7) |
| `add` and the prompt | unit tests in `src/cli/add.rs` on temporary projects: each client's bridges, a client found or named after an entry was installed, a conflict refused, replaced with `--force`, and asked about, every answer to the question, the end of input, an entry from another commit, a malformed record or one that names an unknown entry or client, a record behind a symbolic link, and, on Unix, a project that can't be read and a write that fails; and in `src/cli/mod.rs` for the prompt at a terminal and in a script, numbers typed and agreed to, an empty line, a line with no numbers, the end of input, invalid numbers, a line of 4,096 bytes and one byte more, and input that can't be read (M2.7); in `src/cli/mod.rs`, the error and the exit code of a module the binary lacks (M4.6); for MCP servers (M4.6), in `src/cli/planned.rs`, the `settings_…` tests, the bridge, each edit's line and mark, and each question, and the end-to-end tests in `tests/cli.rs` whose names start with `mcp_entries_`: entries added beside the user's servers and settings in all four files, `add` run again, an entry in the way refused and replaced with `--force`, a JSON file with comments refused, an older module's entries updated, entries removed, a changed one refused and removed with `--force`, and the plan and the error in `docs/cli.md` checked against the binary |
| `update` | unit tests in `src/cli/args.rs` for the arguments of `update`, each with every error; in `src/cli/planned.rs` for the plan's actions, marks, and dropped values, the escaping of a value, the plan applied with and without consent, each question, the hashes the record keeps of a rule and a skill, and a new rule whose **Project details** can't be read, with exit code 1; in `src/cli/update.rs` on temporary projects: an older rule updated with its values kept, a rule edited outside its values, a rule recorded without its general hash, Windows line endings, a dropped value with and without consent, a rule whose **Project details** can't be read and one too large to read, a skill replaced, changed, and not text, a file that already holds the new text, the bridges an older entry lacks, a file Agenticforge didn't write, entries named and not installed, nothing to update, and an unknown number; end-to-end tests in `tests/cli.rs` whose names start with `update_`: the older `rust` rule as Doctrina first added it, with its 14 values filled in, updated with each value kept and the new text around them, a changed skill refused with exit code 3 and replaced with `--force`, exit code 4 without `--yes`, nothing to update after `add`, and the plan and the error in `docs/cli.md` checked against the binary (M3.2) |
| `remove` | unit tests in `src/cli/args.rs` for the arguments of `remove`, each with every error; in `src/cli/planned.rs` for the `remove` action and its mark, a changed file removed with and without consent, and each question, alone and with the others; in `src/cli/remove.rs` on temporary projects: a skill removed, leaving what adding the rest alone writes and the skill's folders, every entry removed, a rule with its values filled in refused, removed with `--force`, and asked about with each answer, one changed copy of a skill, Windows line endings, a file that isn't text, a missing file, an entry the catalog doesn't have removed and one left refused, entries named and not installed, nothing to remove, an unknown number, no one to ask, a recorded file through a symbolic link, and a record that lists `AGENTS.md` as an entry's file; end-to-end tests in `tests/cli.rs` whose names start with `remove_`: a skill removed with the block and the record left as adding the rule alone leaves them, a rule with its values filled in refused with exit code 3 and removed with `--force`, exit code 4 without `--yes`, exit code 2 for an unknown number, and the plan and the error in `docs/cli.md` checked against the binary (M3.3) |
| agents | the end-to-end tests in `tests/cli.rs` whose names start with `agents_`, which pass `cli::run` a catalog with two agents, because the binary's one agent has no abilities: files written only for the clients each module lists, with each client's tool limits, compared with a snapshot; an agent's server registered with those clients and served by the command its entry runs; a project with no client; `add` run again; a file in the way refused; an older module version updated to this one's limits and server; a file the user changed, and one that isn't text, refused and replaced with `--force`; a file added for a client the project came to use; an agent that the catalog lacks a part of refused with exit code 1; and agents removed with their server while the other servers and settings stay; and in `src/cli/mod.rs`, the error, the exit code, and the advice for an entry that no client can get (M4.7); and the `security_reviewer_` tests in `tests/cli.rs`, which install the binary's own agent with the built binary, call its tool by the command in the project's `.mcp.json`, and compare its plan with the one in `docs/cli.md` (M4.8) |
| 4, for `mcp` | unit tests in `src/cli/args.rs` and `src/cli/mod.rs` for a missing name, a flag, an extra argument, and an unknown server; end-to-end tests in `tests/cli.rs` (M4.2); and, for `--root`, unit tests in `src/cli/args.rs` for each order, a folder that looks like a flag, a missing or empty folder, and a second `--root`, and in `src/cli/mod.rs` for the root a server is given with and without it (M4.5) |
| 5 | the MCP conversation tests in `tests/mcp.rs`, through the library, and `every_built_in_server_answers_on_standard_output_and_exits_when_input_closes` in `tests/cli.rs`, through the built binary (M4.2) |
