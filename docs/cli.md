# The `agenticforge` command

This is the user reference for `agenticforge`: each command, its flags, its output, and its exit
codes. The tests in `tests/cli_doc.rs` fail when this file and the code disagree on the commands,
their flags, or the exit codes, so a change to any of them updates this file in the same change.
The design is in [`subsystems/cli.md`](subsystems/cli.md), and the [roadmap](roadmap.md) lists
the commands still to come, each with the task that adds it.

## Usage

```text
agenticforge [--help | --version]
agenticforge mcp <name>
```

Every flag starts with `--`; there are no short forms such as `-h`. Agenticforge reads no
configuration file and no environment variable. The command line is its only input, except for
`agenticforge mcp`, which also reads standard input.

## `agenticforge`

With no arguments, `agenticforge` prints the help and exits with code 0. Each flag must be the
only argument.

| Flag | What it does |
| --- | --- |
| `--help` | Prints the usage, each command and flag with what it does, and a link to this reference to standard output |
| `--version` | Prints `agenticforge` and its version, for example `agenticforge 0.1.0`, to standard output |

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
| 2 | The command line was invalid: an unknown command or flag, another argument after `--help` or `--version`, `mcp` without a server name or with more than one argument, or an unknown MCP server |
