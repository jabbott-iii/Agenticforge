# Subsystem: `formats`

The file formats Agenticforge reads and writes: JSON for client configuration and MCP messages,
TOML for Codex's configuration, the YAML front matter at the top of Doctrina's files, and the
sections of a Markdown rule. Each is written here, or comes from a package from the maintainer's
accounts if task M1.9 finds one that fits ([ADR-0002](../adr/0002-no-third-party-code.md)).
Nothing here is built yet: tasks M1.9, M2.1, M3.1, and M4.1 build it.

## Why subsets written for this tool

General parsers for these formats are third party, and Agenticforge needs little from each: read
a configuration file, change one entry, and write it back without disturbing the rest. A reader
that handles the whole format and a writer that changes only what it must are small enough to
test completely, including against hostile input. What this gives up is support for rare syntax
in files Agenticforge edits; a file it can't edit safely is refused, never rewritten.

## JSON

Planned in M4.1, unless M1.9 adopts a crate.

- **Reading:** the whole of RFC 8259 JSON. Object keys keep their order and their duplicates are
  refused; numbers keep their original text, so writing a file back never changes a number.
- **Writing:** two-space indentation and `\n` line endings. Editing a client's file rewrites it
  from the parsed tree, which normalizes its whitespace; the plan says so.
- **Comments:** a file with comments, such as JSONC, is refused for editing, because rewriting it
  would drop them. Which client files allow comments is to check in M4.6.
- **Limits:** files up to 1 MiB, nesting up to 64 levels, and strings up to 1 MiB, each a named
  constant; over a limit is an error, not a crash.

## TOML

Planned in M4.1, unless M1.9 adopts a crate. Agenticforge edits only `.codex/config.toml`:

- **Reading:** enough of TOML to find every table header and its span, to know whether
  `[mcp_servers.<name>]` exists, and to read back the tables Agenticforge wrote. The TOML version
  to read against is to check in M4.1.
- **Writing:** a new table is appended at the end of the file, and a table Agenticforge wrote is
  replaced by its span. The rest of the file is never touched, comments included.
- **Limits:** files up to 1 MiB.

## YAML front matter

Planned in M2.1, in `xtask` only: the binary never parses YAML. Doctrina's rules and skills start
with front matter between `---` lines. The reader accepts the subset they use: `key: value`
scalars, quoted or plain, and lists of strings, either as `- item` lines or `[a, b]`. Anything
else is an error that names the file and line, so a new Doctrina construct is noticed at sync
time.

## Markdown sections

Planned in M3.1. A rule's `## Project details` section runs from that heading to the next `## `
heading, ignoring headings inside fenced code blocks. Its values are bullets of the form
`- **Name:** value`, each running to the next bullet at the same indentation or the end of the
section ([`install.md`](install.md), "Updating a rule").

## Invariants

1. Writing a parsed JSON value and reading it back gives the same value.
2. Editing one entry in a JSON or TOML file leaves every other entry unchanged, and leaves a TOML
   file's other bytes unchanged.
3. Input over a limit, or malformed, gives an error and never a panic.
4. The front matter reader accepts every front matter in Doctrina at the recorded commit.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | a property test with seeded generated values (M4.1) |
| 2 | unit tests on real configuration files in `tests/fixtures/`, with other servers, settings, and comments (M4.1, M4.6) |
| 3 | hostile-input tests: truncated, deeply nested, oversized, invalid UTF-8, and duplicate keys (M4.1) |
| 4 | `cargo xtask sync-doctrina --check`, which parses every file (M2.1) |
