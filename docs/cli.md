# The `agenticforge` command

This is the user reference for `agenticforge`: each command, its flags, its output, and its exit
codes. The tests in `tests/cli_doc.rs` fail when this file and the code disagree on the commands,
their flags, or the exit codes, so a change to any of them updates this file in the same change.
The design is in [`subsystems/cli.md`](subsystems/cli.md), and the [roadmap](roadmap.md) lists
the commands still to come, each with the task that adds it.

## Usage

```text
agenticforge [--help | --version]
agenticforge list [--kind rule|skill]
agenticforge show <number>
agenticforge mcp <name>
```

Every flag starts with `--`; there are no short forms such as `-h`. Agenticforge reads no
configuration file and no environment variable. The command line is its only input, except for
`agenticforge mcp`, which also reads standard input. Every rule and skill is compiled into the
binary, so `list` and `show` read no files and use no network.

## `agenticforge`

With no arguments, `agenticforge` prints the help and exits with code 0. Each flag must be the
only argument.

| Flag | What it does |
| --- | --- |
| `--help` | Prints the usage, each command and flag with what it does, and a link to this reference to standard output |
| `--version` | Prints two lines to standard output: `agenticforge` and its version, for example `agenticforge 0.1.0`, then the Doctrina commit that its rules and skills come from, for example `Doctrina commit 1f21b083548f1e26b11ade42908654e72549abd6` |

## `agenticforge list`

`agenticforge list` prints every entry in the catalog to standard output: Doctrina's rules, then
its skills, each with its number. A number never changes and is never given to another entry, so
a number means the same entry in every release
([ADR-0005](adr/0005-stable-entry-numbers.md)).

- Each kind starts with a heading, `Rules:` or `Skills:`, and a blank line separates the kinds. A
  kind with no entries is left out.
- Each entry takes one line: its number, right-aligned; its name; and its summary, one sentence on
  what it is for. The columns line up across the kinds.
- Within a kind, the entries are in the order of their numbers. A rule that Doctrina adds later
  gets a number after the skills' numbers, and is still listed with the rules.
- A line has at most 100 characters. A summary that doesn't fit ends after the last whole word
  that does, with `…` after it. `agenticforge show` prints the whole entry. The limit counts
  characters, not terminal columns: every summary is ASCII today, but a Chinese character, for
  example, would take two columns.

| Flag | What it does |
| --- | --- |
| `--kind` | Lists only the entries of the kind named after it: `--kind rule` or `--kind skill` |

`--kind` without a kind, a kind other than `rule` or `skill`, and any other argument exit with
code 2. Agents and MCP servers join the list and `--kind` with task M4.3.

The list begins like this:

```text
Rules:
   1  android                 how to build Android apps with Jetpack Compose as a senior mobile…
   2  c                       how to write C as a senior engineer, covering what each standard from…
```

## `agenticforge show`

`agenticforge show <number>` prints the text of the entry with that number to standard output: a
rule's Markdown file, or a skill's `SKILL.md`, front matter included, as Doctrina wrote it at the
commit that `--version` names. A skill's other files, when it has any, aren't printed. It takes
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

## `agenticforge mcp`

`agenticforge mcp <name>` runs the Model Context Protocol (MCP) server `<name>` on standard input
and output. MCP is the protocol that AI coding agents use to call tools that another program
provides. You don't run this command yourself: an agent's client, such as Claude Code or Codex,
starts it as a child process from its MCP configuration. It takes exactly one argument, the
server's name, and no flags.

- It reads one message per line from standard input, in JSON-RPC 2.0, the request-and-response
  format of JSON objects that MCP uses, and writes each response as one line of JSON on standard
  output. Standard output carries nothing else.
- It speaks two versions of MCP on the same connection: 2025-11-25, which starts with
  `initialize`, and 2026-07-28, in which every request names its version in `_meta`.
- It answers a message it can't read, such as text that isn't JSON or a line longer than 1 MiB
  (1,048,576 bytes), with a JSON-RPC error, and goes on reading.
- It exits with code 0 when standard input closes.

No server is built in yet, so every name is unknown and the command exits with code 2. Task M4.4
adds the first, `doctrina`, and this section will list each server with its tools.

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
| 0 | Success |
| 1 | The command failed while running: for example, its output couldn't be written because a pipe closed or a disk was full, or `agenticforge mcp` couldn't read standard input |
| 2 | The command line was invalid: an unknown command or flag, another argument after `--help` or `--version` or after a command's last argument, `--kind` without a kind or with an unknown one, `show` without a number or with one that isn't a number, is retired, or no entry has, `mcp` without a server name, or an unknown MCP server |
