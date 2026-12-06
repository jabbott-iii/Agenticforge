# Subsystem: `cli`

The `agenticforge` command: its arguments, its prompt, its commands, its output, and its exit
codes. It is the public face of everything else, and the only part that prints to the terminal.
It has no full-screen interface and no colors ([ADR-0013](../adr/0013-no-unsafe-code.md)), and its
argument parser is written here ([ADR-0002](../adr/0002-no-third-party-code.md)). Task M2.3 built
the parser, the output, `--help`, `--version`, and the first exit codes in `src/cli/`; task M4.2
added `mcp`, and task M2.4 `list` and `show`; tasks M2.7, M3.2, and M3.3 add the other commands.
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
| `agenticforge remove <numbers> [--yes] [--force]` | Removes installed entries and their configuration entries | M3.3 |
| `agenticforge mcp <name> [--root <dir>]` | Runs an MCP server module over stdio | M4.2; `--root`, M4.5 |
| `agenticforge --help`, `--version` | Prints help or the version, and with `--version` the Doctrina commit | M2.3; the Doctrina commit, M2.4 |

`--client` takes `claude-code`, `codex`, `cursor`, `gemini-cli`, or `copilot`, and adds that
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
- With no arguments, `agenticforge` prints the help until M2.7 gives it the list and the prompt.
- The parser reports the first problem it finds and stops.
- An error shows the argument it is about the way Rust's `{:?}` shows a string: in double quotes,
  with control and invisible characters escaped, so a hostile argument can't move the cursor,
  recolor the terminal, or reverse the text. Bytes that aren't valid UTF-8, or UTF-16 on Windows,
  show as U+FFFD, the replacement character.

M4.2 added the first command after the root, `agenticforge mcp <name>`:

- `--help` lists each command after the root under "Commands:", with its usage line and summary
  aligned after the longest usage line, between the usage and the flags.
- `mcp` must be the first argument, spelled in lowercase. It takes exactly one more argument, the
  server's name, which the parser keeps as it was typed for the command to look up in
  `mcp::SERVERS`. A missing name, a name that starts with `-`, and a third argument are usage
  errors, and so is a name that isn't a server, reported before standard input is read.
- `run` takes standard input as well as the output, and only `mcp` reads it: it hands standard
  input and standard output to `mcp::serve` ([`mcp.md`](mcp.md)). `--root` comes with the
  `roadmap` server in M4.5.

M2.4 added `agenticforge list` and `agenticforge show <number>`, which read the catalog compiled
into the binary ([`catalog.md`](catalog.md)):

- **Flags of a command.** A `Flag` of the root stands alone and asks for something of its own, its
  `request`; a flag of another command changes what that command does, so its `request` is
  `None`, and the command's own parser reads it. `--help` lists only the root's flags, and each
  other command's flags appear in its usage line, such as `agenticforge list [--kind rule|skill]`.
- **`--kind`** takes the next argument, a kind's name in lowercase: `rule` or `skill`, from
  `Kind::ALL` and `Kind::name`. `agent` and `mcp-server` join with their kinds in M4.3. A missing
  kind, an unknown one, an argument other than `--kind`, and anything after the kind are usage
  errors.
- **The layout of `list`.** Each kind with entries gets a heading, `Rules:` or `Skills:`, in the
  order of `Kind::ALL`, and a blank line separates the kinds. Within a kind, the entries are in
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
  prints the entry's main file, `Entry::main_file`, byte for byte: a rule's `<name>.md`, or a
  skill's `SKILL.md`, front matter included. A skill's other files aren't printed. An entry
  without its main file means the generated index is wrong: it exits with code 1 and asks for a
  bug report, as a wrong MCP server definition does.
- **`--version`** prints a second line, `Doctrina commit <hash>`, with the full hash of
  `catalog::DOCTRINA_COMMIT`. The first line stays `agenticforge <version>`, so a script that
  reads only that line still works.

## Numbers

`<numbers>` is one or more numbers or ranges, separated by spaces or commas: `3 7 12-14` or
`3,7,12-14`. A range `a-b` needs `a <= b`. At most 1,000 numbers are expanded from one input, so a
typo such as `1-100000` is refused instead of planned. A number that was never used, or that is
retired, is an error that names it, and nothing is installed.

## The prompt

With no arguments, when standard input and standard output are both terminals
(`std::io::IsTerminal`), `agenticforge` prints the list and then:

```text
Numbers to add (for example 1 4 7-9), or press Enter to quit:
```

It reads one line, plans, prints the plan, and asks `Apply this plan? [y/N]`. When standard input
isn't a terminal, it prints the list and exits, and `add`, `update`, and `remove` refuse to write
without `--yes`.

## Output

- Results go to standard output, as plain text. Errors go to standard error, starting with
  `error: ` and ending with what the user can do.
- The plan lists each path with what will happen to it: `create`, `replace`, `update block`, or
  `add entry`, and for each MCP server the exact command a client will run, as MCP's security
  guidance asks of installers.
- Library code never prints; the CLI writes through one output type, so tests can capture it.
  Built in M2.3: `Output` in `src/cli/output.rs` holds the writers for standard output and
  standard error, which `main` takes from the process and tests replace with byte vectors. It
  flushes each result, so a write that fails is reported with exit code 1 instead of being lost
  when the process exits. An error is two lines: `error: ` with the error and each of its sources,
  joined with `: `, then the advice. `agenticforge mcp` writes its messages to `Output`'s
  standard output directly, and its errors as any other command's.

## Exit codes

Task M2.3 fixed these numbers, in the `Exit` enum in `src/cli/exit.rs`. `docs/cli.md` lists the
ones the binary returns so far: 0, 1, and 2. Codes 3 and 4 join the enum and the reference with
the plans in M2.7.

| Code | Meaning |
| --- | --- |
| 0 | Success, including a prompt the user left empty |
| 1 | The operation failed while running, for example a file couldn't be written, or `agenticforge mcp` couldn't read standard input |
| 2 | The command line or the typed numbers were invalid, including an unknown kind, a number that no entry has or that is retired, and an unknown MCP server |
| 3 | The plan was refused before anything was written: a symbolic link, a path outside the root, or a file Agenticforge didn't write |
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
| 2 to 4 | end-to-end tests in `tests/cli.rs` with the built binary, standard input from a pipe (M2.7) |
| 4, for the command line | unit tests in `src/cli/args.rs` for each form of argument and each error, including an empty argument, one that isn't UTF-8, and one with control characters; end-to-end tests in `tests/cli.rs` of `--help`, `--version`, an unknown flag, and a standard output that fails (M2.3) |
| `list` and `show` | unit tests in `src/cli/args.rs` for `--kind` and the number of `show`, each with every error, and in `src/cli/mod.rs` for the layout of `list` with fixture entries, the shortening of a summary, every entry of the catalog within 100 characters, the text `show` prints for a rule and a skill, and each error with its exit code; end-to-end tests in `tests/cli.rs` of `list`, `list --kind`, `show`, and their errors (M2.4) |
| number parsing | unit tests for every form, every error, and the 1,000-number limit (M2.7) |
| 4, for `mcp` | unit tests in `src/cli/args.rs` and `src/cli/mod.rs` for a missing name, a flag, an extra argument, and an unknown server; end-to-end tests in `tests/cli.rs` (M4.2) |
| 5 | the MCP conversation tests in `tests/mcp.rs`, through the library, and `every_built_in_server_answers_on_standard_output_and_exits_when_input_closes` in `tests/cli.rs`, through the built binary (M4.2) |
