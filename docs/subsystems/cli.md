# Subsystem: `cli`

The `agenticforge` command: its arguments, its prompt, its commands, its output, and its exit
codes. It is the public face of everything else, and the only part that prints to the terminal.
It has no full-screen interface and no colors ([ADR-0013](../adr/0013-no-unsafe-code.md)), and its
argument parser is written here ([ADR-0002](../adr/0002-no-third-party-code.md)). Nothing here is
built yet: tasks M2.3, M2.4, M2.7, M3.2, M3.3, and M4.2 build it, and `docs/cli.md` (task M2.3)
will be the user reference.

## Why line prompts and a small parser

A full-screen interface needs raw terminal mode, which needs `unsafe` code or a third-party crate;
printing a numbered list and reading one line works in every terminal, over SSH, and in scripts.
A general argument-parsing library is third party, and Agenticforge has seven commands with few
flags, so a parser written for exactly them is small and fully testable. The cost is no arrow-key
navigation, no search as you type, and help text written by hand.

## Commands

Planned. `docs/cli.md` will be the reference once task M2.3 creates it.

| Command | What it does | Task |
| --- | --- | --- |
| `agenticforge` | Prints the numbered list and, on a terminal, asks for numbers to add | M2.7 |
| `agenticforge list [--kind rule\|skill\|agent\|mcp-server]` | Prints every entry, grouped by kind: number, name, summary | M2.4 |
| `agenticforge show <number>` | Prints an entry: a rule's or skill's text, or a module's `README.md` | M2.4 |
| `agenticforge add <numbers> [--client <name>]… [--yes] [--force]` | Plans, confirms, and copies entries into the current folder | M2.7 |
| `agenticforge update [<numbers>] [--yes] [--force]` | Brings installed entries to the binary's version, keeping **Project details** | M3.2 |
| `agenticforge remove <numbers> [--yes] [--force]` | Removes installed entries and their configuration entries | M3.3 |
| `agenticforge mcp <name> [--root <dir>]` | Runs an MCP server module over stdio | M4.2 |
| `agenticforge --help`, `--version` | Prints help or the version, and with `--version` the Doctrina commit | M2.3 |

`--client` takes `claude-code`, `codex`, `cursor`, `gemini-cli`, or `copilot`, and adds that
client's bridges even when its folder doesn't exist yet ([`clients.md`](clients.md)). `--yes`
applies the plan without asking. `--force` also replaces or removes the files the plan lists as
conflicts, which are otherwise changed only if the user agrees at the prompt
([`install.md`](install.md), "Checks before writing").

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

## Exit codes

Planned; task M2.3 fixes them and `docs/cli.md` lists them.

| Code | Meaning |
| --- | --- |
| 0 | Success, including a prompt the user left empty |
| 1 | The operation failed while running, for example a file couldn't be written |
| 2 | The command line or the typed numbers were invalid |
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
| 1 | a test that compares the command tree and the exit codes with `docs/cli.md` (M2.3) |
| 2 to 4 | end-to-end tests in `tests/cli.rs` with the built binary, standard input from a pipe (M2.7) |
| number parsing | unit tests for every form, every error, and the 1,000-number limit (M2.7) |
| 5 | the MCP conversation tests in `tests/mcp.rs` (M4.2) |
