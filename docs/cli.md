# The `agenticforge` command

This is the user reference for `agenticforge`: each command, its flags, its output, and its exit
codes. The tests in `tests/cli_doc.rs` fail when this file and the code disagree on the commands,
their flags, or the exit codes, so a change to any of them updates this file in the same change.
The design is in [`subsystems/cli.md`](subsystems/cli.md), and the [roadmap](roadmap.md) lists
the commands still to come, each with the task that adds it.

## Usage

```text
agenticforge [--help | --version]
```

Every flag starts with `--`; there are no short forms such as `-h`. Agenticforge reads no
configuration file and no environment variable, so the command line is its only input.

## `agenticforge`

With no arguments, `agenticforge` prints the help and exits with code 0. Each flag must be the
only argument.

| Flag | What it does |
| --- | --- |
| `--help` | Prints the usage, each flag, and a link to this reference to standard output |
| `--version` | Prints `agenticforge` and its version, for example `agenticforge 0.1.0`, to standard output |

## Output

- Results go to standard output, as plain text with no colors.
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
| 1 | The command failed while running: for example, its output couldn't be written because a pipe closed or a disk was full |
| 2 | The command line was invalid: an unknown command or flag, or another argument after `--help` or `--version` |
