# ADR-0016 — `cargobay-codec` reads and writes JSON and TOML

- **Status:** Accepted (the user's choice on 2026-12-04, in task M1.9)
- **Date:** 2026-12-04

## Context

[ADR-0002](0002-no-third-party-code.md) (no third-party code) has Agenticforge evaluate the
maintainer's own packages before it writes code here, in the order `dependencies.md` sets: a
package from the Allowed publishers whose whole tree is first party comes before code written in
this repository. Agenticforge needs JSON for client configuration files and MCP messages, TOML for
`.codex/config.toml` (`docs/subsystems/formats.md`), and `.tar.gz` and `.zip` archives in `xtask`
(task M5.2). Task M1.9 checked three candidates on 2026-12-04, reading crates.io's API, the
published source on docs.rs, and the repositories on GitHub:

- `lunaferra-json` and `lunaferra-toml` 0.1.0 (MIT, MSRV 1.100) hold no code. Each `src/lib.rs`
  has only crate docs, which say the version reserves the name. Lunaferra's roadmap tasks M6.9
  and M14.9 build them, and neither was ticked.
- `cargobay-codec` 0.1.0 (Apache-2.0) has JSON and JSONC, TOML 1.1 with a document model for
  editing, and QOI images. DEFLATE, ZIP, XML, plist, the YAML subset, CSV, and INI, which its
  crates.io description lists, are later tasks of Cargobay: M10.7, M10.2, M11.3, and its backlog.

What M1.9 found for `cargobay-codec`:

- **Owners:** crates.io lists one user, `jabbott-iii`, and no team.
- **Source:** its `.cargo_vcs_info.json` names commit `08e0d8fd66583b2229f32eeb42b075d1da0aa261`
  of `github.com/jabbott-iii/Cargobay`, the commit its tag `v0.1.0` points to, at `crates/codec`.
  Five source files that docs.rs serves from the published crate (`src/lib.rs`, `src/json.rs`,
  `src/json/number.rs`, `src/limits.rs`, and `src/toml/document.rs`) match that commit byte for
  byte.
- **Tree:** no normal or build dependencies, and no build script. Its one dev dependency,
  `cargobay-core`, serves only its own tests, and Cargo doesn't resolve the dev dependencies of a
  dependency, so depending on it adds one package.
- **License:** Apache-2.0, as Agenticforge is ([ADR-0003](0003-apache-2-license.md)), with a
  `NOTICE` file that reads "Cargobay" and "Copyright 2026 Joseph Anthony Abbott III".
- **MSRV:** none declared. Cargobay pins Rust 1.100.0, the same release as Agenticforge's pinned
  toolchain, and Agenticforge's MSRV is 1.100.
- **`unsafe`:** none. Cargobay's workspace denies `unsafe_code`.
- **Release plans:** a release tag of Cargobay publishes it, and all of Cargobay's crates share one
  version. Its README says that at version 0.1 "the API changes as the roadmap needs".
- **JSON, against `formats.md`:** RFC 8259 by default and JSONC as an option, with a `Limits`
  value for input size, nesting depth, string length, number length, and entries per container.
  Its docs say it never panics on any input and keeps its own stack on the heap, so deep nesting
  can't overflow the thread's stack. It differs from `formats.md` in three
  ways. It keeps a repeated key, where `formats.md` refuses one. It stores a number as a `u64`, an
  `i64`, or an `f64`, so writing back keeps a float's value but may change its spelling (`1e3`
  becomes `1000.0`), and an integer outside both 64-bit ranges becomes the nearest `f64` and
  loses digits, where `formats.md` kept each number's text. And it skips a leading byte order
  mark, which `xtask`'s reader rejects.
- **TOML, against `formats.md`:** it parses TOML 1.1, checked against toml-test's TOML 1.1 cases,
  into a tree whose keys and values carry the byte span of their text; a table defined by a header
  spans the header. Its `Document` replaces or adds one value, creating any missing table,
  changes only the bytes of what it adds or replaces, writes that text as TOML 1.0, and parses
  the result to check each edit. It can't remove a key or a table, or replace a header's table as
  a whole.

## Decision

**Decision** (the user chose `cargobay-codec` for JSON and for TOML on 2026-12-04; the rest follows
from the findings):

1. `src/formats/` (task M4.1) wraps `cargobay-codec` 0.1 for JSON and TOML instead of writing
   parsers. Only `src/formats/` names the crate; the rest of the package uses the wrapper.
2. The wrapper closes the gaps against `formats.md`. It always passes Agenticforge's own limits,
   never the codec's `Limits::DEFAULT`, which accepts 64 MiB of input. It refuses a JSON object
   with a repeated key. It removes or replaces a TOML table that Agenticforge wrote by replacing
   the text from the table's header to the next header outside it, using the parser's spans,
   because `Document` can't.
3. A JSON file that Agenticforge rewrites keeps the value of each number but not always its
   spelling, and `formats.md` says so.
4. `cargobay-codec` joins `FIRST_PARTY_CRATES` in `xtask/src/deps/packages.rs`, so
   `cargo xtask deps` accepts it from crates.io. M4.1 adds it to `Cargo.toml` with the code that
   uses it, because the workspace denies the `unused_dependencies` lint.
5. `lunaferra-json` and `lunaferra-toml` aren't adopted, because they hold no code. Nothing comes
   from `cargobay-codec` for archives, because it has no DEFLATE or ZIP: the build-or-buy
   register's fallback holds, the runners' `tar` and a stored, uncompressed ZIP written here
   (M5.2).

## Consequences

- Good: M4.1 writes a wrapper and its tests instead of two parsers. The codec's JSON and TOML
  parsers already have fuzz targets, and its TOML parser passes toml-test's conformance cases.
- Good: an edit to a user's `.codex/config.toml` keeps every other byte of the file, comments
  included, as `formats.md` requires, and the codec checks each edit by parsing the result.
- Bad: Agenticforge follows Cargobay's releases. A fix or a feature it needs, such as removing a
  TOML table, arrives only when Cargobay releases, and version 0.2 may break 0.1's API, which
  Cargo treats as a breaking update.
- Bad: the crate declares no `rust-version`, so Cargo's resolver can't hold Agenticforge on a
  release that builds with its MSRV. The MSRV job in CI, `cargo +1.100 check`, is what notices.
- Bad: more code is compiled than Agenticforge uses: all of TOML 1.1, with date-times and the
  document model, and the QOI image codec. M1.9 didn't measure what it adds to the binary; the
  size report of the release dry run (M5.3; [ADR-0014](0014-binary-size-tracked.md), binary size
  is tracked, not limited) shows it.
- Bad: the codec's `NOTICE` file has to travel with the binary. Section 4(d) of the Apache
  License 2.0 asks that a Derivative Work someone distributes include a readable copy of the
  attribution notices in the Work's `NOTICE` file.
- Follow-up: M4.1 builds the wrapper, adds the dependency, and switches `xtask` from
  `xtask/src/json.rs` to it; M5.2 puts the `NOTICE` text in the release archives.

## Alternatives considered

- **Write JSON and TOML here, as `formats.md` planned.** Not chosen by the user. It would keep
  each number's spelling and compile less code, but it is most of the formats work that
  `docs/00-overview.md` sizes at one to three weeks, and a correct TOML table scanner needs most
  of a TOML lexer, since a string written over several lines can hold a line that starts with
  `[`.
- **`lunaferra-json` and `lunaferra-toml`.** They hold no code yet.

## Revisit when

- `cargobay-codec` publishes a release whose API breaks the wrapper, or Cargobay stops publishing
  it.
- crates.io lists an owner of `cargobay-codec` other than `jabbott-iii`, which makes it third
  party.
- A user reports that a client rejects a file Agenticforge rewrote, because a number's spelling
  changed.
