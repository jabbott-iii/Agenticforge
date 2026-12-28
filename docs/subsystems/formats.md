# Subsystem: `formats`

The file formats Agenticforge reads and writes: JSON for client configuration and MCP messages,
TOML for Codex's configuration, the YAML front matter at the top of Doctrina's files, and the
sections of a Markdown rule. JSON and TOML come from `cargobay-codec`, a crate from the
maintainer's account that this module wraps
([ADR-0016](../adr/0016-cargobay-codec-for-json-and-toml.md), `cargobay-codec` reads and writes
JSON and TOML); the front matter and the Markdown sections are written here
([ADR-0002](../adr/0002-no-third-party-code.md), no third-party code). Task M4.1 built the JSON
and TOML parts, in `src/formats/`, task M2.1 built the front matter reader, in
`xtask/src/front_matter.rs`, and task M3.1 built the Markdown sections, in
`src/formats/markdown.rs`.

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

Built in M4.1 as described here, in `src/formats/json.rs`, as a wrapper around `cargobay-codec`'s
`json` module. `parse` reads a file's bytes into a `Value`, and `to_string_pretty` writes one.
M4.2 added `to_string_compact`, for MCP messages.
`xtask` reads the output of `cargo metadata` with the same `parse`.

- **Reading:** the whole of RFC 8259 JSON, the codec's `Dialect::Json`. Object keys keep their
  order. The codec keeps a repeated key, and the wrapper refuses the file, naming the first
  repeated key in the order of the text. The codec stores each number as a 64-bit integer, or as
  the nearest `f64` when it has a fraction or an exponent or doesn't fit 64 bits; a number whose
  `f64` would be infinite, such as `1e400`, is malformed. The wrapper refuses a leading byte order
  mark, which the codec would skip: RFC 8259 says not to add one, and rewriting the file would
  drop it.
- **Writing:** the codec's pretty writer, with two-space indentation and `\n` line endings. It
  ends without a line break, so the wrapper adds one. Editing a client's file rewrites it from the
  parsed tree, which normalizes its whitespace and may change how a number is spelled: a float
  keeps its value (`1e3` is written `1000.0`, and `-0` is written `-0.0`), but an integer outside
  both 64-bit ranges becomes the nearest `f64` and loses digits. The plan says so. M4.2 added
  the codec's compact writer, for MCP messages: no whitespace between tokens, and no line
  break, so a line break inside a string is written as `\n` and the message stays on one line.
- **Comments:** a file with comments, such as JSONC, is refused, with the position of the first
  comment, because rewriting it would drop them. No client documents comments in the JSON files
  Agenticforge edits, `.mcp.json`, `.cursor/mcp.json`, and `.agents/mcp_config.json`, checked on
  2026-12-10 and, for the last, on 2026-12-27 ([`docs/specs.md`](../specs.md)), so a user who adds
  one gets that refusal, with exit code 3.
- **Limits:** files up to 1 MiB, nesting up to 64 levels, and strings up to 1 MiB, the constants
  `MAX_INPUT_BYTES`, `MAX_DEPTH`, and `MAX_STRING_BYTES` in `src/formats/mod.rs`, passed to the
  codec in its `Limits`, never `Limits::DEFAULT`. The text of one number is limited to 1,024
  bytes, the codec's default. Over a limit is an error, not a crash. The codec keeps its parse
  stack on the heap, so 1 MiB of `[` is refused without overflowing the thread's stack.
- **Errors:** `json::Error` has one variant for each outcome: `ByteOrderMark`, `TooLarge`,
  `NotUtf8`, `Comment`, `TooDeep`, `Malformed`, and `RepeatedKey`. Positions are a line and a
  column, both from 1, with the column counted in characters, not bytes.

## TOML

Built in M4.1 as described here, in `src/formats/toml.rs`, as a wrapper around `cargobay-codec`'s
`toml` module. Agenticforge edits only `.codex/config.toml`, through `toml::Document`: `parse`,
`get`, `add_table`, `remove_table`, and `replace_table`.

- **Reading:** the codec parses all of TOML 1.1 into a tree whose keys and values carry the byte
  span of their text, and a table defined by a header spans its header. The tree says whether
  `[mcp_servers.<name>]` exists and reads back the tables Agenticforge wrote. Codex reads TOML 1.1
  too, as far as the crates it uses show ([`specs.md`](../specs.md#codex-config-configtoml-and-mcp),
  CODEX-CONFIG). A leading byte order mark is skipped and kept: TOML 1.1 doesn't mention one, and
  nothing is ever written before it.
- **Adding:** a new table goes through the codec's `Document`, which changes only the bytes it
  adds, writes them as TOML 1.0, and parses the result to check the edit. It places the header
  after the last table under the same parent, or at the end of the file, with a blank line
  before it, and writes a table value among the entries inline. The wrapper refuses a table that
  exists, an empty list of entries, an entry given twice, and a table that would get no header of
  its own because a table above it is inline or made by dotted keys.
- **Removing and replacing:** the codec can't remove a table, so the wrapper replaces the text of
  the table's region, which it finds from the spans:
  - The region starts at the line of the table's header, after any byte order mark.
  - It ends at the next header outside the table, in the order of the text, less the comment
    lines directly above that header, which belong to the next table. Only lines after the table's last key
    or value count as those comment lines, so a line inside a multi-line string never does.
  - With no header after it, the region runs to the end of the file, and a removal also takes the
    blank lines directly above the header.
  - A replacement keeps the blank lines at the end of the region, and writes the new table as
    `add_table` would, with the file's line break: CR LF when its first line break is one.
  - A table with a header outside its region, such as `[a.b]` written after `[c]` for the table
    `a`, is refused, and so are a table without a header and a missing table.

  After the splice, the wrapper parses the new text and compares it with the old: everything
  outside the table must hold the same data, and the table must hold exactly the new entries, or
  nothing. A table above it that existed only to hold it may come or go with it. The rest of the
  file is never touched, comments included.
- **Limits:** the same constants as JSON, for every read and every edit: 1 MiB of text, 64 levels
  of nesting, and 1 MiB strings. The codec's docs say a TOML tree takes at most about 49 bytes of
  memory for each byte of text, so a hostile file stays under about 50 MiB.
- **Errors:** `toml::Error` has one variant for each outcome: `TooLarge`, `NotUtf8`, `TooDeep`,
  and `Malformed` when reading; `Exists`, `Missing`, `NoHeader`, `NoEntries`, `Scattered`, and
  `Refused` when editing; and `Tangled` when an edit's check fails, which no known input causes.
  The document is unchanged after an error.

## YAML front matter

Built in M2.1 as described here, in `xtask/src/front_matter.rs`, in `xtask` only: the binary
never parses YAML. It writes front matter in an agent's files (M4.7), as "Rendering an agent" in
[`clients.md`](clients.md) describes. Doctrina's rules and skills start with front matter between a
first line of `---` and the next line of `---`; a file whose first line isn't `---` has none.
`parse` returns each key with its value, in the order of the text. The reader accepts the subset
Doctrina uses:

- `key: value` scalars on the key's line: plain, double-quoted (with the escapes `\\`, `\"`,
  `\/`, `\n`, and `\t`), or single-quoted (with `''` for a quote);
- lists of strings, either as indented `- item` lines under `key:` or as `[a, "b"]` on the key's
  line;
- a map of strings one level deep, as indented `name: value` lines under `key:`, which the
  `metadata` field of Agent Skills uses (SKILLS in [`docs/specs.md`](../specs.md)).

Every value is read as text, so `true` and `1.0` stay strings, and the caller decides what they
mean. Line endings may be `\n` or `\r\n`. Anything else is an error that names the line, and
`sync-doctrina` adds the file: a missing closing `---`, a tab in the indentation, a key given
twice, a key with no value, a comment, a block scalar (`|` or `>`), an anchor, alias, or tag, a
flow map, a nested block, or an empty value. So a new Doctrina construct is noticed at sync time
instead of being read wrong.

## Markdown sections

A rule's `## Project details` section runs from that heading to the next `## ` heading, ignoring
headings inside fenced code blocks. Its values are bullets of the form `- **Name:** value`, each
running to the next bullet at the same indentation or the end of the section
([`install.md`](install.md), "Updating a rule").

Built in M3.1 as `project_details` in `src/formats/markdown.rs`, which splits a rule into pieces:
for each value, the text before it and the value itself, then the rest of the rule. Joined in that
order, the pieces give back the rule byte for byte, so the merge rebuilds a rule without slicing
it by offsets. The code settled these details:

- **Lines** end with `\n` or `\r\n`. The heading is the line `## Project details`, which may end
  with spaces or tabs, and the section ends at the next heading of level 1 or 2: a line that is
  `#` or `##`, or starts with `# ` or `## `. A heading of level 3 or more stays in the section.
- **Code fences** are runs of three or more backticks or tildes that open and close at any
  indentation, as in `cargo xtask links`, so a fence inside a list item counts. A closing fence is
  a run of the same character, at least as long, with only spaces and tabs after it. A run of
  backticks with a backtick after it on the line is inline code, not a fence. Nothing inside a
  fence is a heading or a bullet.
- **A value** starts at a line of the section that starts with `- `, or is `-`, and ends at the
  next such line or the end of the section. Its blank lines at the end belong to the text after
  it, so a merge keeps the new rule's layout between values. Its line starts with `- **`, the
  name, and `:**`; the name has no `*` and no whitespace at either end, which would keep Markdown
  from showing it in bold. A value's text starts right after `:**` and keeps its line endings.
- **Refused:** a rule without the heading (`NoSection`), with it twice (`SecondSection`), with a
  bullet in the section that isn't a value, before the first value included (`NotAValue`), with a
  name given twice (`SecondValue`), or with a fence that never closes, wherever it opens
  (`UnclosedFence`). Each but `NoSection` names its lines. The error is for the first line with a
  problem; an unclosed fence hides every line after it.
- **Limits:** none of its own. It looks at each line once and never recurses, and it keeps the
  names in a `BTreeMap` to find a repeated one, so its time grows with the text, which the caller
  limits: `Project::read` reads at most 1 MiB.

## Invariants

1. Writing a parsed JSON value and reading it back gives the same value.
2. Editing one entry in a JSON or TOML file leaves every other entry unchanged, and leaves a TOML
   file's other bytes unchanged.
3. Input over a limit, or malformed, gives an error and never a panic.
4. The front matter reader accepts every front matter in Doctrina at the recorded commit.
5. Splitting a rule at the values of its **Project details** and joining the pieces gives back
   the rule, byte for byte, and every rule in Doctrina at the recorded commit splits.

## Tests

The tests are unit tests beside the code, in `src/formats/json.rs`, `src/formats/toml.rs`,
`src/formats/markdown.rs`, and `xtask/src/front_matter.rs`.
The property tests draw values from `TestRng` in `src/test_rng.rs`, a seeded generator, and name
the seed when they fail.

| Invariant | Test |
| --- | --- |
| 1 | `reading_what_was_written_gives_the_same_value` and `writing_what_was_read_gives_the_same_text`, over 512 seeds each (M4.1); for the compact writer, `reading_what_was_written_on_one_line_gives_the_same_value`, over 512 seeds, and `writes_line_breaks_in_strings_as_escapes_on_one_line` (M4.2) |
| 2 | JSON: `adding_a_server_to_a_real_file_leaves_the_others_as_they_were`, on `tests/fixtures/formats/mcp.json`. TOML: a test for each case of adding, removing, and replacing, most on `tests/fixtures/formats/codex-config.toml`, with other servers, settings, comments, and a multi-line string that looks like headers and comments; and `adding_removing_and_replacing_change_only_the_table`, over 256 seeds and six base texts (M4.1, M4.6) |
| 3 | hostile-input tests in both files, each with its exact error: truncated, nested one level past the limit, one byte past the size limit, and invalid UTF-8; for JSON also a byte order mark, comments, repeated keys, 1 MiB of `[`, and numbers and escapes outside the grammar; for TOML also a key or a table defined twice, a lone carriage return, and an integer outside 64 bits (M4.1) |
| 3 | for front matter: a test for each refused construct and each problem, with its exact error and line (M2.1) |
| 3 | for the Markdown sections: a test for each refusal, with its exact error and lines, including bullets that look like values but aren't, and the first of two problems (M3.1) |
| 4 | `cargo xtask sync-doctrina --check`, which parses the front matter of every rule and skill, in the "Doctrina copy" job of CI; and `reads_a_rule_with_a_list_of_paths` and `reads_a_skill_with_scalars_and_a_map`, on the forms Doctrina uses (M2.1) |
| 5 | every test in `src/formats/markdown.rs` joins the pieces and compares them with the rule, among them `ignores_headings_and_bullets_inside_code_fences` and `reads_windows_line_endings_and_keeps_them_inside_a_value`; `merge_reads_every_rule_in_the_catalog_into_pieces_that_join_back`, in `tests/merge.rs` because `formats` may not use `catalog`, does the same for every rule in the catalog (M3.1) |
