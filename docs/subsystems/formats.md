# Subsystem: `formats`

The file formats Agenticforge reads and writes: JSON for client configuration and MCP messages,
TOML for Codex's configuration, the YAML front matter at the top of Doctrina's files, and the
sections of a Markdown rule. JSON and TOML come from `cargobay-codec`, a crate from the
maintainer's account that this module wraps
([ADR-0016](../adr/0016-cargobay-codec-for-json-and-toml.md), `cargobay-codec` reads and writes
JSON and TOML); the front matter and the Markdown sections are written here
([ADR-0002](../adr/0002-no-third-party-code.md), no third-party code). Nothing here is built yet:
tasks M2.1, M3.1, and M4.1 build it.

## Why a wrapper, and subsets written for this tool

Agenticforge needs little from each format: read a configuration file, change one entry, and
write it back without disturbing the rest. For JSON and TOML, `cargobay-codec` already does this,
with fuzz targets and TOML's conformance cases, and `dependencies.md` puts a first-party crate
before code written here. The wrapper sets Agenticforge's limits and closes the gaps listed below.
It is the only module that names the crate, so replacing the crate changes one place. No crate
offers the front matter subset or the sections of a rule, so they are written here, small enough
to test completely, including against hostile input. What this gives up: a JSON file that
Agenticforge rewrites may spell a number differently, and a file it can't edit safely is refused,
never rewritten.

## JSON

Planned in M4.1, as a wrapper around `cargobay-codec`'s `json` module.

- **Reading:** the whole of RFC 8259 JSON, the codec's `Dialect::Json`. Object keys keep their
  order. The codec keeps a repeated key, and the wrapper refuses the file. The codec stores each
  number as a 64-bit integer, or as the nearest `f64` when it has a fraction or an exponent or
  doesn't fit 64 bits. The codec skips a leading byte order mark; M4.1 settles whether the
  wrapper refuses one, as `xtask`'s reader does.
- **Writing:** the codec's pretty writer, with two-space indentation and `\n` line endings. It
  ends without a line break, so the wrapper adds one. Editing a client's file rewrites it from the
  parsed tree, which normalizes its whitespace and may change how a number is spelled: a float
  keeps its value (`1e3` is written `1000.0`), but an integer outside both 64-bit ranges becomes
  the nearest `f64` and loses digits. The plan says so.
- **Comments:** a file with comments, such as JSONC, is refused for editing, because rewriting it
  would drop them. Which client files allow comments is to check in M4.6.
- **Limits:** files up to 1 MiB, nesting up to 64 levels, and strings up to 1 MiB, each a named
  constant passed to the codec in its `Limits`; over a limit is an error, not a crash.

## TOML

Planned in M4.1, as a wrapper around `cargobay-codec`'s `toml` module. Agenticforge edits only
`.codex/config.toml`:

- **Reading:** the codec parses all of TOML 1.1 into a tree whose keys and values carry the byte
  span of their text, and a table defined by a header spans its header. The tree says whether
  `[mcp_servers.<name>]` exists and reads back the tables Agenticforge wrote. Which TOML version
  Codex reads is to check in M4.1.
- **Writing:** a new table is added through the codec's `Document`, which changes only the bytes
  it adds, writes them as TOML 1.0, and parses the result to check the edit. The codec can't
  remove a table, so the wrapper removes or replaces a table Agenticforge wrote by replacing the
  text from its header to the next header outside it, or to the end of the file. The rest of the
  file is never touched, comments included.
- **Limits:** files up to 1 MiB, passed to the codec as `max_input_bytes`. The codec's docs say a
  TOML tree takes at most about 49 bytes of memory for each byte of text.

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
