// Copyright 2026 Joseph Anthony Abbott III
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! TOML, for Codex's `.codex/config.toml`, edited without disturbing the rest of the file.
//!
//! A [`Document`] reads all of TOML 1.1 through `cargobay-codec`, and keeps the text. Agenticforge
//! edits whole tables only, each under a header of its own, such as `[mcp_servers.docs]`:
//!
//! - [`Document::add_table`] adds one through the codec, which changes only the bytes it adds,
//!   writes them as TOML 1.0, and checks each edit by parsing the result.
//! - [`Document::remove_table`] and [`Document::replace_table`] take out the text from the table's
//!   header to the next header outside it, which the codec can't do. Comment lines directly above
//!   that next header stay, because they describe it.
//!
//! Every other byte of the file stays as it was, comments included. Each edit parses the new text
//! and checks that only the table changed, and refuses the edit otherwise.
//!
//! ```
//! use agenticforge::formats::toml::{Array, Document, Value, ValueKind};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let mut config = Document::parse(b"# Mine\nmodel = \"m\"\n")?;
//! let args = Array::new(vec![
//!     Value::from(ValueKind::String("mcp".to_owned())),
//!     Value::from(ValueKind::String("docs".to_owned())),
//! ]);
//! config.add_table(
//!     &["mcp_servers", "docs"],
//!     &[
//!         ("command", ValueKind::String("agenticforge".to_owned())),
//!         ("args", ValueKind::Array(args)),
//!     ],
//! )?;
//! assert_eq!(
//!     config.as_str(),
//!     "# Mine\nmodel = \"m\"\n\n[mcp_servers.docs]\ncommand = \"agenticforge\"\nargs = [\"mcp\", \"docs\"]\n"
//! );
//! config.remove_table(&["mcp_servers", "docs"])?;
//! assert_eq!(config.as_str(), "# Mine\nmodel = \"m\"\n");
//! # Ok(())
//! # }
//! ```

use std::collections::HashSet;
use std::fmt;

use cargobay_codec::CodecError;
use cargobay_codec::toml::{self as codec, ErrorKind, Step};
pub use cargobay_codec::toml::{Array, Table, TableKind, Value, ValueKind};

use super::{MAX_DEPTH, MAX_INPUT_BYTES, Position};

/// A TOML file's text and its tree, which always agree.
#[derive(Clone, Debug)]
pub struct Document {
    inner: codec::Document,
}

impl Document {
    /// Reads `bytes`, the contents of a TOML file. A leading byte order mark is skipped, and
    /// kept in the text: nothing is ever written before it. An empty file is an empty document.
    ///
    /// # Errors
    ///
    /// - [`Error::TooLarge`] when `bytes` is longer than [`MAX_INPUT_BYTES`], checked before
    ///   anything is parsed.
    /// - [`Error::NotUtf8`] at the first byte that isn't UTF-8.
    /// - [`Error::TooDeep`] where tables and arrays nest deeper than [`MAX_DEPTH`].
    /// - [`Error::Malformed`] for anything else that isn't TOML 1.1, such as a key or a table
    ///   defined twice.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        codec::Document::parse_bytes(bytes, super::limits())
            .map(|inner| Self { inner })
            .map_err(Error::from_codec)
    }

    /// The text: the input until an edit, then the input with only the edited bytes changed.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.inner.as_str()
    }

    /// The text, consuming the document.
    #[must_use]
    pub fn into_string(self) -> String {
        self.inner.into_string()
    }

    /// The root table. Its spans are byte offsets into [`Document::as_str`].
    #[must_use]
    pub fn root(&self) -> &Table {
        self.inner.root()
    }

    /// The value at `path`, a list of keys from the root, or `None` when there is none. An empty
    /// path, or one through an array, gives `None`.
    #[must_use]
    pub fn get(&self, path: &[&str]) -> Option<&Value> {
        lookup(self.inner.root(), path)
    }

    /// Adds the table at `path`, under a header of its own, holding `entries` in their order.
    ///
    /// The codec places the header after the last table under the same parent, or at the end of
    /// the file, with a blank line before it. A table value among `entries` is written inline,
    /// such as `env = { LOG_LEVEL = "warn" }`. The document is unchanged after an error.
    ///
    /// # Errors
    ///
    /// - [`Error::Exists`] when something is at `path` already, or `path` is empty.
    /// - [`Error::NoEntries`] when `entries` is empty.
    /// - [`Error::Refused`] when `entries` names an entry twice, or the codec refuses an edit:
    ///   for example, a key on `path` holds a value that isn't a table, or a value nests deeper
    ///   than [`MAX_DEPTH`].
    /// - [`Error::NoHeader`] when the table would have no header of its own, because a table
    ///   above it is inline or made by dotted keys.
    pub fn add_table(&mut self, path: &[&str], entries: &[(&str, ValueKind)]) -> Result<(), Error> {
        if path.is_empty() || self.get(path).is_some() {
            return Err(Error::Exists(path_text(path)));
        }
        check_entries(path, entries)?;
        let mut edited = self.inner.clone();
        set_entries(&mut edited, path, entries)?;
        if !lookup(edited.root(), path).is_some_and(has_header) {
            return Err(Error::NoHeader(path_text(path)));
        }
        self.inner = edited;
        Ok(())
    }

    /// Removes the table at `path`, with every table under it.
    ///
    /// The text from the start of the table's header line to the next header outside it goes,
    /// except the comment lines directly above that header. At the end of the file, the text to
    /// the end goes, with the blank lines directly above the header. A table above it that only
    /// existed to hold it, such as `mcp_servers` for `[mcp_servers.docs]` alone, goes with it.
    /// The document is unchanged after an error.
    ///
    /// # Errors
    ///
    /// - [`Error::Missing`] when nothing is at `path`, or `path` is empty.
    /// - [`Error::NoHeader`] when the value at `path` isn't a table under a header of its own:
    ///   for example, an inline table, a table made by dotted keys, or an array of tables.
    /// - [`Error::Scattered`] when a table under it has a header outside that text.
    /// - [`Error::Tangled`] when the new text doesn't hold exactly the old data without the
    ///   table, which no known input causes.
    pub fn remove_table(&mut self, path: &[&str]) -> Result<(), Error> {
        let text = self.as_str();
        let region = Region::find(text, self.root(), path)?;
        let start = if region.runs_to_end {
            back_over(text, region.start, bom_len(text), is_blank)
        } else {
            region.start
        };
        let edited = splice(text, start, region.end, "", path)?;
        if !same_except(self.root(), edited.root(), path, None) {
            return Err(Error::Tangled(path_text(path)));
        }
        self.inner = edited;
        Ok(())
    }

    /// Replaces the table at `path`, with every table under it, by one holding `entries`, in the
    /// same place.
    ///
    /// The text from the start of the table's header line to the next header outside it is
    /// replaced, except the comment lines directly above that header and the blank lines before
    /// them. The new text is what [`Document::add_table`] would write, with the file's line
    /// break: CR LF when its first line break is one. The document is unchanged after an error.
    ///
    /// # Errors
    ///
    /// The errors of [`Document::remove_table`], and those of [`Document::add_table`] for
    /// `entries`: [`Error::NoEntries`] and [`Error::Refused`].
    pub fn replace_table(
        &mut self,
        path: &[&str],
        entries: &[(&str, ValueKind)],
    ) -> Result<(), Error> {
        let text = self.as_str();
        let region = Region::find(text, self.root(), path)?;
        check_entries(path, entries)?;
        let mut section = codec::Document::parse("", super::limits()).map_err(Error::from_codec)?;
        set_entries(&mut section, path, entries)?;
        let section = section.into_string();
        // The codec writes every value on one line, escaping any line break in a string, so each
        // `\n` in the section ends a line.
        let section = if uses_crlf(text) {
            section.replace('\n', "\r\n")
        } else {
            section
        };
        let edited = splice(text, region.start, region.trimmed_end, &section, path)?;
        if !same_except(self.root(), edited.root(), path, Some(entries)) {
            return Err(Error::Tangled(path_text(path)));
        }
        self.inner = edited;
        Ok(())
    }
}

/// The value at `path` under `root`, or `None` for an empty path or a missing step.
fn lookup<'a>(root: &'a Table, path: &[&str]) -> Option<&'a Value> {
    let (last, parents) = path.split_last()?;
    let mut table = root;
    for key in parents {
        table = table.get(key)?.as_table()?;
    }
    table.get(last)
}

/// Whether `value` is a table defined by a `[header]` of its own.
fn has_header(value: &Value) -> bool {
    value
        .as_table()
        .is_some_and(|table| table.kind() == TableKind::Header)
}

/// Refuses an empty list of entries, or one that names an entry twice.
fn check_entries(path: &[&str], entries: &[(&str, ValueKind)]) -> Result<(), Error> {
    if entries.is_empty() {
        return Err(Error::NoEntries(path_text(path)));
    }
    let mut names = HashSet::with_capacity(entries.len());
    for (name, _) in entries {
        if !names.insert(*name) {
            return Err(Error::Refused {
                path: path_text(path),
                problem: format!("the entry {name:?} is given twice"),
            });
        }
    }
    Ok(())
}

/// Sets each of `entries` under `path` in `document`, through the codec, in order.
fn set_entries(
    document: &mut codec::Document,
    path: &[&str],
    entries: &[(&str, ValueKind)],
) -> Result<(), Error> {
    for (name, value) in entries {
        let steps: Vec<Step<'_>> = path
            .iter()
            .chain(std::iter::once(name))
            .map(|key| Step::from(*key))
            .collect();
        document
            .set(&steps, value)
            .map_err(|error| Error::Refused {
                path: path_text(path),
                problem: match error {
                    CodecError::TomlEdit { kind, .. } => kind.to_string(),
                    other => other.to_string(),
                },
            })?;
    }
    Ok(())
}

/// The new document: `text` with the bytes from `start` to `end` replaced by `insert`.
fn splice(
    text: &str,
    start: usize,
    end: usize,
    insert: &str,
    path: &[&str],
) -> Result<codec::Document, Error> {
    let (Some(before), Some(after)) = (text.get(..start), text.get(end..)) else {
        return Err(Error::Tangled(path_text(path)));
    };
    let edited = [before, insert, after].concat();
    codec::Document::parse(&edited, super::limits()).map_err(|error| {
        match Error::from_codec(error) {
            too_large @ Error::TooLarge { .. } => too_large,
            _ => Error::Tangled(path_text(path)),
        }
    })
}

/// The text a whole table takes, as byte offsets.
#[derive(Debug, PartialEq, Eq)]
struct Region {
    /// The start of the table's header line, after any byte order mark.
    start: usize,
    /// The start of the next header outside the table, or of the comment lines directly above
    /// it; or the end of the text.
    end: usize,
    /// `end`, less the blank lines directly above it.
    trimmed_end: usize,
    /// Whether no header outside the table follows it.
    runs_to_end: bool,
}

/// A `[header]` or `[[header]]` in a document.
struct Header {
    /// Where its `[` is.
    start: usize,
    /// The keys from the root to the table it defines, without the indexes of arrays of tables.
    keys: Vec<String>,
}

impl Region {
    /// The region of the table at `path` in `text`, whose tree is `root`.
    fn find(text: &str, root: &Table, path: &[&str]) -> Result<Self, Error> {
        let value = lookup(root, path).ok_or_else(|| Error::Missing(path_text(path)))?;
        let Some(table) = value
            .as_table()
            .filter(|table| table.kind() == TableKind::Header)
        else {
            return Err(Error::NoHeader(path_text(path)));
        };
        let own = value.span.start;
        let mut headers = Vec::new();
        collect_headers(root, &mut Vec::new(), &mut headers);
        headers.sort_by_key(|header| header.start);
        let inside = |header: &Header| {
            header.keys.len() >= path.len()
                && header.keys.iter().zip(path).all(|(key, step)| key == step)
        };
        let next = headers
            .iter()
            .find(|header| header.start > own && !inside(header));
        let limit = next.map_or(text.len(), |header| line_start(text, header.start));
        if headers.iter().any(|header| {
            inside(header) && header.start != own && (header.start < own || header.start >= limit)
        }) {
            return Err(Error::Scattered(path_text(path)));
        }
        // Lines after the table's last key or value can only be blank or comments.
        let floor = next_line_start(text, subtree_end(table, value.span.end));
        let end = if next.is_some() {
            back_over(text, limit, floor, is_comment)
        } else {
            limit
        };
        Ok(Self {
            start: line_start(text, own).max(bom_len(text)),
            end,
            trimmed_end: back_over(text, end, floor, is_blank),
            runs_to_end: next.is_none(),
        })
    }
}

/// Adds every header in `table`, whose keys from the root are `keys`, to `headers`.
///
/// It recurses once for each level, which [`MAX_DEPTH`] bounds.
fn collect_headers(table: &Table, keys: &mut Vec<String>, headers: &mut Vec<Header>) {
    for (key, value) in table.entries() {
        keys.push(key.name.clone());
        match &value.kind {
            ValueKind::Table(child) => {
                if child.kind() == TableKind::Header {
                    headers.push(Header {
                        start: value.span.start,
                        keys: keys.clone(),
                    });
                }
                if child.kind() != TableKind::Inline {
                    collect_headers(child, keys, headers);
                }
            }
            ValueKind::Array(array) if array.is_array_of_tables() => {
                for element in array.items() {
                    headers.push(Header {
                        start: element.span.start,
                        keys: keys.clone(),
                    });
                    if let Some(child) = element.as_table() {
                        collect_headers(child, keys, headers);
                    }
                }
            }
            _ => {}
        }
        keys.pop();
    }
}

/// The end of the last key, value, or header in `table` and every table under it, or `end` if
/// that is later.
///
/// It recurses once for each level, which [`MAX_DEPTH`] bounds.
fn subtree_end(table: &Table, mut end: usize) -> usize {
    for (key, value) in table.entries() {
        end = end.max(key.span.end).max(value.span.end);
        match &value.kind {
            ValueKind::Table(child) if child.kind() != TableKind::Inline => {
                end = subtree_end(child, end);
            }
            ValueKind::Array(array) if array.is_array_of_tables() => {
                for element in array.items() {
                    if let Some(child) = element.as_table() {
                        end = subtree_end(child, end.max(element.span.end));
                    }
                }
            }
            _ => {}
        }
    }
    end
}

/// The start of the line that holds the byte at `at`.
fn line_start(text: &str, at: usize) -> usize {
    text.as_bytes()
        .get(..at)
        .and_then(|before| before.iter().rposition(|&byte| byte == b'\n'))
        .map_or(0, |newline| newline.saturating_add(1))
}

/// The start of the line after the one that holds the byte at `at`, or the end of the text.
fn next_line_start(text: &str, at: usize) -> usize {
    text.as_bytes()
        .get(at..)
        .and_then(|after| after.iter().position(|&byte| byte == b'\n'))
        .map_or(text.len(), |newline| {
            at.saturating_add(newline).saturating_add(1)
        })
}

/// Moves `end`, the start of a line or the end of the text, back over the lines before it for
/// which `keep` holds, but not over a line that starts before `floor`.
fn back_over(text: &str, mut end: usize, floor: usize, keep: fn(&str) -> bool) -> usize {
    while end > 0 {
        let start = line_start(text, end - 1);
        if start < floor || !text.get(start..end).is_some_and(keep) {
            break;
        }
        end = start;
    }
    end
}

/// Whether `line` holds only spaces, tabs, and its line break.
fn is_blank(line: &str) -> bool {
    line.bytes()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
}

/// Whether `line` is a comment, after any spaces and tabs.
fn is_comment(line: &str) -> bool {
    line.trim_start_matches([' ', '\t']).starts_with('#')
}

/// The length of the byte order mark that `text` starts with, or 0.
fn bom_len(text: &str) -> usize {
    if text.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    }
}

/// Whether `text`'s first line break is CR LF, the one the codec copies into new lines.
fn uses_crlf(text: &str) -> bool {
    text.find('\n')
        .is_some_and(|newline| newline > 0 && text.as_bytes().get(newline - 1) == Some(&b'\r'))
}

/// Whether `new` holds what `old` holds, except at `path`: there `new` holds a table of exactly
/// `expected`, or nothing when `expected` is `None`.
///
/// When nothing is expected, a table on `path` that only held the removed table, and that no
/// header defined, may go too. Spans, and how each table was written, don't count.
fn same_except(
    old: &Table,
    new: &Table,
    path: &[&str],
    expected: Option<&[(&str, ValueKind)]>,
) -> bool {
    let Some((&first, rest)) = path.split_first() else {
        return false;
    };
    let mut old_others = old.entries().iter().filter(|(key, _)| key.name != first);
    let mut new_others = new.entries().iter().filter(|(key, _)| key.name != first);
    loop {
        match (old_others.next(), new_others.next()) {
            (None, None) => break,
            (Some((old_key, old_value)), Some((new_key, new_value)))
                if old_key.name == new_key.name && same_data(&old_value.kind, &new_value.kind) => {}
            _ => return false,
        }
    }
    let old_table = old.get(first).and_then(Value::as_table);
    match (new.get(first), rest.is_empty()) {
        (None, true) => expected.is_none() && old.get(first).is_some(),
        (None, false) => {
            expected.is_none() && old_table.is_some_and(|table| only_holds(table, rest))
        }
        (Some(value), true) => expected
            .zip(value.as_table())
            .is_some_and(|(entries, table)| same_entries(table, entries)),
        (Some(value), false) => match (old.get(first), old_table) {
            (None, _) => expected
                .zip(value.as_table())
                .is_some_and(|(entries, table)| holds_only(table, rest, entries)),
            (Some(_), old_table) => {
                old_table
                    .zip(value.as_table())
                    .is_some_and(|(old_table, new_table)| {
                        same_except(old_table, new_table, rest, expected)
                    })
            }
        },
    }
}

/// Whether `table`, new to the document, holds only the tables down `path` to a table of exactly
/// `entries`: the tables an added table needed above it.
fn holds_only(table: &Table, path: &[&str], entries: &[(&str, ValueKind)]) -> bool {
    let (Some((&first, rest)), [(key, value)]) = (path.split_first(), table.entries()) else {
        return false;
    };
    key.name == first
        && value.as_table().is_some_and(|child| {
            if rest.is_empty() {
                same_entries(child, entries)
            } else {
                holds_only(child, rest, entries)
            }
        })
}

/// Whether `table` was made only to hold the table at `path` under it: no header defined it,
/// and it holds nothing else.
fn only_holds(table: &Table, path: &[&str]) -> bool {
    let (Some((&first, rest)), [(key, value)]) = (path.split_first(), table.entries()) else {
        return false;
    };
    table.kind() == TableKind::Implicit
        && key.name == first
        && (rest.is_empty()
            || value
                .as_table()
                .is_some_and(|child| only_holds(child, rest)))
}

/// Whether `table` holds exactly `entries`, in their order.
fn same_entries(table: &Table, entries: &[(&str, ValueKind)]) -> bool {
    table.len() == entries.len()
        && table
            .entries()
            .iter()
            .zip(entries)
            .all(|((key, value), (name, kind))| key.name == *name && same_data(&value.kind, kind))
}

/// Whether `a` and `b` hold the same data, ignoring spans and how each table was written. Two
/// NaNs of the same sign are the same, because the codec doesn't keep a NaN's other bits.
fn same_data(a: &ValueKind, b: &ValueKind) -> bool {
    match (a, b) {
        (ValueKind::String(a), ValueKind::String(b)) => a == b,
        (ValueKind::Integer(a), ValueKind::Integer(b)) => a == b,
        (ValueKind::Float(a), ValueKind::Float(b)) => {
            a.to_bits() == b.to_bits()
                || (a.is_nan() && b.is_nan() && a.is_sign_negative() == b.is_sign_negative())
        }
        (ValueKind::Boolean(a), ValueKind::Boolean(b)) => a == b,
        (ValueKind::Datetime(a), ValueKind::Datetime(b)) => a == b,
        (ValueKind::Array(a), ValueKind::Array(b)) => {
            a.len() == b.len()
                && a.items()
                    .iter()
                    .zip(b.items())
                    .all(|(a, b)| same_data(&a.kind, &b.kind))
        }
        (ValueKind::Table(a), ValueKind::Table(b)) => same_table(a, b),
        _ => false,
    }
}

/// Whether tables `a` and `b` hold the same entries, in the same order, with the same data.
fn same_table(a: &Table, b: &Table) -> bool {
    a.len() == b.len()
        && a.entries()
            .iter()
            .zip(b.entries())
            .all(|((a_key, a), (b_key, b))| a_key.name == b_key.name && same_data(&a.kind, &b.kind))
}

/// `path` as a dotted key: each key bare when it can be, and otherwise quoted.
fn path_text(path: &[&str]) -> String {
    path.iter()
        .map(|key| {
            let bare = !key.is_empty()
                && key
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
            if bare {
                (*key).to_owned()
            } else {
                format!("{key:?}")
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

/// Why reading or editing a [`Document`] failed. Each table is named by its path, as a dotted
/// key such as `mcp_servers.docs`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The text is longer than [`MAX_INPUT_BYTES`], or an edit would make it longer.
    TooLarge {
        /// The text's length in bytes.
        length: usize,
    },
    /// The text isn't UTF-8 from here on.
    NotUtf8(Position),
    /// Tables and arrays nest deeper than [`MAX_DEPTH`] here.
    TooDeep(Position),
    /// The text isn't TOML 1.1 here.
    Malformed {
        /// Where.
        at: Position,
        /// What is wrong, as the codec describes it.
        problem: String,
    },
    /// Something is already at the path of a table to add.
    Exists(String),
    /// Nothing is at the path of a table to remove or replace.
    Missing(String),
    /// The table isn't, or wouldn't be, under a header of its own.
    NoHeader(String),
    /// A table to add or replace would have no entries.
    NoEntries(String),
    /// A table under this one has a header outside this table's text, so its text is in pieces.
    Scattered(String),
    /// The codec refused to write an entry of this table.
    Refused {
        /// The table.
        path: String,
        /// What is wrong, as the codec describes it.
        problem: String,
    },
    /// The edited text didn't hold exactly the old data with this table changed.
    Tangled(String),
}

impl Error {
    /// The error for what the codec refused. The codec's error becomes text here, so that no
    /// type of the codec appears in Agenticforge's own API.
    fn from_codec(error: CodecError) -> Self {
        let CodecError::Toml {
            line, column, kind, ..
        } = error
        else {
            // The codec reads TOML only into `CodecError::Toml`. Any other variant is shown
            // where the text starts.
            return Self::Malformed {
                at: Position { line: 1, column: 1 },
                problem: error.to_string(),
            };
        };
        let at = Position { line, column };
        match kind {
            ErrorKind::InputTooLarge { length, .. } => Self::TooLarge { length },
            ErrorKind::InvalidUtf8 => Self::NotUtf8(at),
            ErrorKind::TooDeep { .. } => Self::TooDeep(at),
            problem => Self::Malformed {
                at,
                problem: problem.to_string(),
            },
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { length } => write!(
                f,
                "the TOML is {length} bytes, more than the {MAX_INPUT_BYTES} bytes Agenticforge \
                 reads"
            ),
            Self::NotUtf8(at) => write!(f, "the TOML isn't UTF-8 at {at}"),
            Self::TooDeep(at) => write!(
                f,
                "tables and arrays nest more than {MAX_DEPTH} levels deep at {at}"
            ),
            Self::Malformed { at, problem } => {
                write!(f, "the TOML is malformed at {at}: {problem}")
            }
            Self::Exists(path) => write!(f, "the table `{path}` already exists"),
            Self::Missing(path) => write!(f, "there is no table `{path}`"),
            Self::NoHeader(path) => write!(
                f,
                "the table `{path}` has no `[{path}]` header of its own, which Agenticforge \
                 needs to change the table as a whole; edit it by hand"
            ),
            Self::NoEntries(path) => write!(
                f,
                "the table `{path}` would have no entries, and Agenticforge writes no empty table"
            ),
            Self::Scattered(path) => write!(
                f,
                "the table `{path}` is written in pieces with other tables between them, so \
                 Agenticforge can't change it without touching them; edit it by hand"
            ),
            Self::Refused { path, problem } => {
                write!(f, "couldn't write the table `{path}`: {problem}")
            }
            Self::Tangled(path) => write!(
                f,
                "couldn't change the table `{path}` without changing other parts of the file; \
                 edit it by hand"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_rng::TestRng;

    /// A Codex configuration with other servers, settings, and comments.
    const CONFIG: &str = include_str!("../../tests/fixtures/formats/codex-config.toml");

    /// The text of `[mcp_servers.docs]` and the table under it in [`CONFIG`], up to the comment
    /// directly above the next header, which `remove_table` takes out.
    const DOCS_REGION: &str = "[mcp_servers.docs]\ncommand = \"agenticforge\"\nargs = [\n  \
                               \"mcp\",\n  \"docs\", # one argument a line\n]\n\n\
                               [mcp_servers.docs.env]\nDOCS_ROOT = \".\"\n# A comment at the \
                               end of a table's section goes with it.\n\n";

    fn at(line: usize, column: usize) -> Position {
        Position { line, column }
    }

    fn parse(text: &str) -> Document {
        Document::parse(text.as_bytes()).unwrap()
    }

    fn string(text: &str) -> ValueKind {
        ValueKind::String(text.to_owned())
    }

    fn strings(items: &[&str]) -> ValueKind {
        ValueKind::Array(Array::new(
            items.iter().map(|item| Value::from(string(item))).collect(),
        ))
    }

    fn command(name: &str) -> [(&'static str, ValueKind); 1] {
        [("command", string(name))]
    }

    /// Asserts that `text` is malformed TOML at `line` and `column`. The problem's wording is
    /// the codec's, so only its position is checked.
    #[track_caller]
    fn assert_malformed(text: &[u8], line: usize, column: usize) {
        match Document::parse(text) {
            Err(Error::Malformed { at: found, .. }) => assert_eq!(found, at(line, column)),
            other => panic!("{text:?} gave {other:?}, not Error::Malformed"),
        }
    }

    /// Asserts that `edit` fails with `expected` and leaves the document as it was.
    #[track_caller]
    fn assert_refused(
        text: &str,
        edit: impl FnOnce(&mut Document) -> Result<(), Error>,
        expected: &Error,
    ) {
        let mut document = parse(text);
        assert_eq!(edit(&mut document).as_ref(), Err(expected));
        assert_eq!(document.as_str(), text);
    }

    #[test]
    fn reads_a_codex_configuration() {
        let document = parse(CONFIG);
        let get = |path: &[&str]| document.get(path);
        assert_eq!(
            get(&["mcp_servers", "docs", "command"]).and_then(Value::as_str),
            Some("agenticforge")
        );
        assert_eq!(
            get(&["mcp_servers", "search", "command"]).and_then(Value::as_str),
            Some(r"C:\Tools\search.exe")
        );
        assert_eq!(get(&["retries"]).and_then(Value::as_integer), Some(16));
        assert!(get(&["mcp_servers", "docs"]).is_some_and(has_header));
        assert_eq!(
            get(&["mcp_servers"])
                .and_then(Value::as_table)
                .map(Table::kind),
            Some(TableKind::Implicit)
        );
        assert_eq!(get(&[]), None);
        assert_eq!(get(&["mcp_servers", "nope"]), None);
        assert_eq!(get(&["mcp_servers", "issues", "args", "0"]), None);
        assert_eq!(document.root().len(), 4);
        assert_eq!(document.as_str(), CONFIG);
        assert_eq!(document.into_string(), CONFIG);
    }

    #[test]
    fn reads_toml_1_1() {
        let document = parse("t = { a = 1, }\ns = \"\\e\\x41\"\nwhen = 07:32\n");
        assert_eq!(
            document.get(&["t", "a"]).and_then(Value::as_integer),
            Some(1)
        );
        assert_eq!(
            document.get(&["s"]).and_then(Value::as_str),
            Some("\u{1b}A")
        );
    }

    #[test]
    fn skips_a_byte_order_mark_and_keeps_it() {
        let document = parse("\u{feff}a = 1\n");
        assert_eq!(document.get(&["a"]).and_then(Value::as_integer), Some(1));
        assert_eq!(document.as_str(), "\u{feff}a = 1\n");
        assert_malformed("a = 1\n\u{feff}".as_bytes(), 2, 1);
    }

    #[test]
    fn rejects_truncated_input() {
        assert_malformed(b"[a", 1, 3);
        assert_malformed(b"a = \"b", 1, 5);
        assert_malformed(b"a =", 1, 4);
        assert_malformed(b"a = [1,", 1, 8);
        assert_malformed(b"a = \"\"\"\nb", 1, 5);
    }

    #[test]
    fn rejects_what_toml_does_not_allow() {
        assert_malformed(b"a = 1\na = 2\n", 2, 1);
        assert_malformed(b"[a]\n[a]\n", 2, 2);
        assert_malformed(b"a = 1\rb = 2\n", 1, 6);
        assert_malformed(b"a = 9223372036854775808\n", 1, 5);
    }

    #[test]
    fn rejects_text_that_is_not_utf_8() {
        assert_eq!(
            Document::parse(b"a = \"\xFF\"").map(|_| ()),
            Err(Error::NotUtf8(at(1, 6)))
        );
    }

    #[test]
    fn accepts_nesting_up_to_the_limit() {
        let arrays = format!("a = {}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        assert!(Document::parse(arrays.as_bytes()).is_ok());
        let keys = vec!["k"; MAX_DEPTH].join(".");
        assert!(Document::parse(format!("[{keys}]").as_bytes()).is_ok());
    }

    #[test]
    fn rejects_nesting_one_past_the_limit() {
        let arrays = format!(
            "a = {}{}",
            "[".repeat(MAX_DEPTH + 1),
            "]".repeat(MAX_DEPTH + 1)
        );
        assert_eq!(
            Document::parse(arrays.as_bytes()).map(|_| ()),
            Err(Error::TooDeep(at(1, 5 + MAX_DEPTH)))
        );
        let keys = vec!["k"; MAX_DEPTH + 1].join(".");
        assert!(matches!(
            Document::parse(format!("[{keys}]").as_bytes()),
            Err(Error::TooDeep(Position { line: 1, .. }))
        ));
    }

    #[test]
    fn accepts_text_up_to_the_size_limit() {
        let text = format!("#{}", "x".repeat(MAX_INPUT_BYTES - 1));
        assert_eq!(parse(&text).as_str().len(), MAX_INPUT_BYTES);
    }

    #[test]
    fn rejects_text_one_byte_past_the_size_limit() {
        let text = format!("#{}", "x".repeat(MAX_INPUT_BYTES));
        assert_eq!(
            Document::parse(text.as_bytes()).map(|_| ()),
            Err(Error::TooLarge {
                length: MAX_INPUT_BYTES + 1
            })
        );
    }

    #[test]
    fn adds_a_table_after_the_last_one_under_the_same_parent() {
        let mut document = parse(CONFIG);
        document
            .add_table(
                &["mcp_servers", "roadmap"],
                &[
                    ("command", string("agenticforge")),
                    ("args", strings(&["mcp", "roadmap"])),
                ],
            )
            .unwrap();
        let expected = CONFIG.replacen(
            "\"\"\"\n\n[profiles.fast]",
            "\"\"\"\n\n[mcp_servers.roadmap]\ncommand = \"agenticforge\"\nargs = [\"mcp\", \
             \"roadmap\"]\n\n[profiles.fast]",
            1,
        );
        assert_ne!(expected, CONFIG);
        assert_eq!(document.as_str(), expected);
    }

    #[test]
    fn adds_a_table_to_an_empty_file() {
        let mut document = parse("");
        document
            .add_table(&["mcp_servers", "docs"], &command("agenticforge"))
            .unwrap();
        assert_eq!(
            document.as_str(),
            "[mcp_servers.docs]\ncommand = \"agenticforge\"\n"
        );
    }

    #[test]
    fn adds_a_table_after_a_byte_order_mark() {
        let mut document = parse("\u{feff}");
        document
            .add_table(&["mcp_servers", "docs"], &command("agenticforge"))
            .unwrap();
        assert_eq!(
            document.as_str(),
            "\u{feff}[mcp_servers.docs]\ncommand = \"agenticforge\"\n"
        );
    }

    #[test]
    fn adds_a_table_with_the_file_s_crlf_line_breaks() {
        let mut document = parse("model = \"m\"\r\n");
        document
            .add_table(&["mcp_servers", "docs"], &command("agenticforge"))
            .unwrap();
        assert_eq!(
            document.as_str(),
            "model = \"m\"\r\n\r\n[mcp_servers.docs]\r\ncommand = \"agenticforge\"\r\n"
        );
    }

    #[test]
    fn writes_a_table_value_inline_and_quotes_keys_that_need_it() {
        let mut env = Table::new_inline();
        env.insert("LOG_LEVEL", string("warn"));
        env.insert("my var", string("a\"b"));
        let mut document = parse("");
        document
            .add_table(
                &["mcp_servers", "my server"],
                &[("command", string("s")), ("env", ValueKind::Table(env))],
            )
            .unwrap();
        assert_eq!(
            document.as_str(),
            "[mcp_servers.\"my server\"]\ncommand = \"s\"\nenv = { LOG_LEVEL = \"warn\", \
             \"my var\" = 'a\"b' }\n"
        );
    }

    #[test]
    fn refuses_to_add_a_table_that_exists() {
        for path in [&["mcp_servers", "docs"][..], &["mcp_servers"], &["model"]] {
            assert_refused(
                CONFIG,
                |document| document.add_table(path, &command("x")),
                &Error::Exists(path.join(".")),
            );
        }
        assert_refused(
            CONFIG,
            |document| document.add_table(&[], &command("x")),
            &Error::Exists(String::new()),
        );
    }

    #[test]
    fn refuses_to_add_a_table_without_entries() {
        assert_refused(
            CONFIG,
            |document| document.add_table(&["mcp_servers", "new"], &[]),
            &Error::NoEntries("mcp_servers.new".to_owned()),
        );
    }

    #[test]
    fn refuses_an_entry_given_twice() {
        let entries = [("command", string("a")), ("command", string("b"))];
        assert_refused(
            CONFIG,
            |document| document.add_table(&["mcp_servers", "new"], &entries),
            &Error::Refused {
                path: "mcp_servers.new".to_owned(),
                problem: "the entry \"command\" is given twice".to_owned(),
            },
        );
    }

    #[test]
    fn refuses_a_path_through_a_value_that_is_not_a_table() {
        assert_refused(
            "mcp_servers = \"x\"\n",
            |document| document.add_table(&["mcp_servers", "docs"], &command("x")),
            &Error::Refused {
                path: "mcp_servers.docs".to_owned(),
                problem: "a key needs a table, but the path reaches a string there".to_owned(),
            },
        );
    }

    #[test]
    fn refuses_a_table_that_would_have_no_header() {
        for text in [
            "mcp_servers = { issues = { command = \"i\" } }\n",
            "mcp_servers.issues.command = \"i\"\n",
        ] {
            assert_refused(
                text,
                |document| document.add_table(&["mcp_servers", "docs"], &command("x")),
                &Error::NoHeader("mcp_servers.docs".to_owned()),
            );
        }
    }

    #[test]
    fn refuses_a_value_nested_past_the_limit() {
        let mut deep = ValueKind::Integer(1);
        for _ in 0..MAX_DEPTH {
            deep = ValueKind::Array(Array::new(vec![Value::from(deep)]));
        }
        let mut document = parse(CONFIG);
        assert!(matches!(
            document.add_table(&["mcp_servers", "deep"], &[("args", deep)]),
            Err(Error::Refused { path, .. }) if path == "mcp_servers.deep"
        ));
        assert_eq!(document.as_str(), CONFIG);
    }

    #[test]
    fn removes_a_table_and_the_tables_under_it() {
        let mut document = parse(CONFIG);
        document.remove_table(&["mcp_servers", "docs"]).unwrap();
        assert!(CONFIG.contains(DOCS_REGION));
        assert_eq!(document.as_str(), CONFIG.replacen(DOCS_REGION, "", 1));
        assert_eq!(document.get(&["mcp_servers", "docs"]), None);
    }

    #[test]
    fn removes_a_table_whose_string_looks_like_headers_and_comments() {
        let region = "[mcp_servers.search]\ncommand = 'C:\\Tools\\search.exe'\nnotes = \"\"\"\n\
                      [not.a.header]\n# not a comment\n\"\"\"\n\n";
        let mut document = parse(CONFIG);
        document.remove_table(&["mcp_servers", "search"]).unwrap();
        assert!(CONFIG.contains(region));
        assert_eq!(document.as_str(), CONFIG.replacen(region, "", 1));
    }

    #[test]
    fn keeps_a_line_that_starts_with_a_hash_inside_a_string() {
        let mut document = parse("[a]\ns = \"\"\"\n# x\"\"\"\n[b]\nc = 1\n");
        document.remove_table(&["a"]).unwrap();
        assert_eq!(document.as_str(), "[b]\nc = 1\n");
    }

    #[test]
    fn keeps_the_comments_directly_above_the_next_header() {
        let mut document = parse("[a]\nx = 1\n# about a\n\n# about b\n#\n[b]\n");
        document.remove_table(&["a"]).unwrap();
        assert_eq!(document.as_str(), "# about b\n#\n[b]\n");
    }

    #[test]
    fn removes_the_last_table_with_the_blank_lines_above_it() {
        let mut document = parse(CONFIG);
        document.remove_table(&["profiles", "fast"]).unwrap();
        let region = "\n[profiles.fast]\nmodel = \"placeholder-fast\"\n";
        assert!(CONFIG.ends_with(region));
        assert_eq!(document.as_str(), &CONFIG[..CONFIG.len() - region.len()]);
        assert_eq!(document.get(&["profiles"]), None);
    }

    #[test]
    fn removes_a_last_table_that_ends_without_a_line_break() {
        let mut document = parse("x = 1\n\n\n[a]\ny = 2");
        document.remove_table(&["a"]).unwrap();
        assert_eq!(document.as_str(), "x = 1\n");
    }

    #[test]
    fn removes_a_parent_made_only_for_the_table() {
        let mut document = parse("[mcp_servers.only]\ncommand = \"x\"\n");
        document.remove_table(&["mcp_servers", "only"]).unwrap();
        assert_eq!(document.as_str(), "");
        assert!(document.root().is_empty());
    }

    #[test]
    fn keeps_a_parent_defined_by_its_own_header() {
        let mut document = parse("[mcp_servers]\n\n[mcp_servers.docs]\ncommand = \"x\"\n");
        document.remove_table(&["mcp_servers", "docs"]).unwrap();
        assert_eq!(document.as_str(), "[mcp_servers]\n");
        assert!(document.get(&["mcp_servers"]).is_some_and(has_header));
    }

    #[test]
    fn removes_a_table_defined_before_its_parent() {
        let mut document = parse("[a.b]\nx = 1\n\n[a]\ny = 2\n");
        document.remove_table(&["a", "b"]).unwrap();
        assert_eq!(document.as_str(), "[a]\ny = 2\n");
    }

    #[test]
    fn removes_the_arrays_of_tables_under_a_table() {
        let mut document = parse("[a]\nx = 1\n[[a.items]]\nn = 1\n[[a.items]]\nn = 2\n[b]\n");
        document.remove_table(&["a"]).unwrap();
        assert_eq!(document.as_str(), "[b]\n");
    }

    #[test]
    fn removes_a_table_from_a_file_with_crlf_line_breaks() {
        let config = CONFIG.replace('\n', "\r\n");
        let mut document = parse(&config);
        document.remove_table(&["mcp_servers", "docs"]).unwrap();
        assert_eq!(
            document.as_str(),
            CONFIG.replacen(DOCS_REGION, "", 1).replace('\n', "\r\n")
        );
    }

    #[test]
    fn removes_a_first_table_and_keeps_the_byte_order_mark() {
        let mut document = parse("\u{feff}[a]\nx = 1\n");
        document.remove_table(&["a"]).unwrap();
        assert_eq!(document.as_str(), "\u{feff}");
    }

    #[test]
    fn refuses_to_remove_a_table_that_does_not_exist() {
        for path in [&["mcp_servers", "nope"][..], &["nope", "docs"], &[]] {
            assert_refused(
                CONFIG,
                |document| document.remove_table(path),
                &Error::Missing(path_text(path)),
            );
        }
    }

    #[test]
    fn refuses_to_remove_a_table_without_a_header_of_its_own() {
        for (text, path) in [
            ("a = { b = 1 }\n", &["a"][..]),
            ("a.b = 1\n", &["a"]),
            ("[a.b]\n", &["a"]),
            ("[[a]]\n", &["a"]),
            ("x = 1\n", &["x"]),
        ] {
            assert_refused(
                text,
                |document| document.remove_table(path),
                &Error::NoHeader(path_text(path)),
            );
        }
    }

    #[test]
    fn refuses_to_remove_a_table_written_in_pieces() {
        for text in [
            "[a.b]\nx = 1\n[c]\ny = 2\n[a.b.d]\nz = 3\n",
            "[a.b.d]\nz = 3\n[a.b]\nx = 1\n",
        ] {
            assert_refused(
                text,
                |document| document.remove_table(&["a", "b"]),
                &Error::Scattered("a.b".to_owned()),
            );
        }
    }

    #[test]
    fn replaces_a_table_in_the_same_place() {
        let mut document = parse(CONFIG);
        document
            .replace_table(
                &["mcp_servers", "docs"],
                &[
                    ("command", string("agenticforge")),
                    ("args", strings(&["mcp", "docs", "--verbose"])),
                ],
            )
            .unwrap();
        let old = DOCS_REGION.strip_suffix('\n').unwrap();
        let new = "[mcp_servers.docs]\ncommand = \"agenticforge\"\nargs = [\"mcp\", \"docs\", \
                   \"--verbose\"]\n";
        assert_eq!(document.as_str(), CONFIG.replacen(old, new, 1));
        assert_eq!(document.get(&["mcp_servers", "docs", "env"]), None);
    }

    #[test]
    fn replaces_a_table_with_the_file_s_crlf_line_breaks() {
        let mut document = parse("[a]\r\nx = 1\r\n\r\n[b]\r\n");
        document
            .replace_table(&["a"], &[("y", ValueKind::Integer(2))])
            .unwrap();
        assert_eq!(document.as_str(), "[a]\r\ny = 2\r\n\r\n[b]\r\n");
    }

    #[test]
    fn replaces_a_last_table_that_ends_without_a_line_break() {
        let mut document = parse("[a]\nx = 1");
        document
            .replace_table(&["a"], &[("y", ValueKind::Integer(2))])
            .unwrap();
        assert_eq!(document.as_str(), "[a]\ny = 2\n");
    }

    #[test]
    fn refuses_a_replacement_that_can_not_be_made() {
        assert_refused(
            CONFIG,
            |document| document.replace_table(&["mcp_servers", "nope"], &command("x")),
            &Error::Missing("mcp_servers.nope".to_owned()),
        );
        assert_refused(
            CONFIG,
            |document| document.replace_table(&["mcp_servers"], &command("x")),
            &Error::NoHeader("mcp_servers".to_owned()),
        );
        assert_refused(
            CONFIG,
            |document| document.replace_table(&["mcp_servers", "docs"], &[]),
            &Error::NoEntries("mcp_servers.docs".to_owned()),
        );
        let mut document = parse(CONFIG);
        assert!(matches!(
            document.replace_table(&["mcp_servers", "docs"], &[("args", ValueKind::Float(f64::NAN)), ("args", string("x"))]),
            Err(Error::Refused { path, .. }) if path == "mcp_servers.docs"
        ));
    }

    #[test]
    fn compares_data_and_not_spans_or_table_kinds() {
        let old = parse("a = 1\nt = { x = [1.5, \"s\", true, 1979-05-27] }\n");
        let new = parse("t.x = [1.5, 's', true, 1979-05-27]\na = 1\n");
        assert!(same_data(
            &old.get(&["t"]).unwrap().kind,
            &new.get(&["t"]).unwrap().kind
        ));
        assert!(!same_table(old.root(), new.root()));
        assert!(same_data(
            &ValueKind::Float(f64::NAN),
            &ValueKind::Float(f64::from_bits(f64::NAN.to_bits() | 1))
        ));
        assert!(!same_data(
            &ValueKind::Float(f64::NAN),
            &ValueKind::Float(-f64::NAN)
        ));
        assert!(!same_data(&ValueKind::Float(0.0), &ValueKind::Float(-0.0)));
        assert!(!same_data(&ValueKind::Integer(1), &ValueKind::Float(1.0)));
        assert!(!same_data(&strings(&["a"]), &strings(&["a", "b"])));
    }

    #[test]
    fn notices_any_change_besides_the_table() {
        let check =
            |old: &str, new: &str, path: &[&str], expected: Option<&[(&str, ValueKind)]>| {
                same_except(parse(old).root(), parse(new).root(), path, expected)
            };
        let old = "a = 1\nb = 2\n[t]\nx = 1\n";
        assert!(check(old, "a = 1\nb = 2\n", &["t"], None));
        assert!(
            !check(old, "a = 1\nb = 3\n", &["t"], None),
            "a value changed"
        );
        assert!(!check(old, "a = 1\n", &["t"], None), "an entry went");
        assert!(
            !check(old, "a = 1\nb = 2\nc = 3\n", &["t"], None),
            "an entry came"
        );
        assert!(
            !check(old, "b = 2\na = 1\n", &["t"], None),
            "the order changed"
        );
        assert!(!check(old, old, &["t"], None), "the table stayed");
        assert!(
            !check(old, "a = 1\nb = 2\nt = 3\n", &["t"], None),
            "a value took its place"
        );
        assert!(!check(
            old,
            "a = 1\nb = 2\n",
            &["t"],
            Some(&[("x", ValueKind::Integer(1))])
        ));
        assert!(check(
            old,
            old,
            &["t"],
            Some(&[("x", ValueKind::Integer(1))])
        ));
        assert!(!check(
            old,
            old,
            &["t"],
            Some(&[("x", ValueKind::Integer(2))])
        ));
        assert!(!check(
            old,
            "a = 1\nb = 2\nt = 1\n",
            &["t"],
            Some(&[("x", ValueKind::Integer(1))])
        ));
        assert!(!check(old, old, &[], None), "an empty path");
    }

    #[test]
    fn notices_that_the_table_to_remove_was_never_there() {
        assert!(!same_except(
            parse("a = 1\n").root(),
            parse("a = 1\n").root(),
            &["t"],
            None
        ));
    }

    #[test]
    fn lets_only_the_tables_an_added_table_needs_come_with_it() {
        let x = [("x", ValueKind::Integer(1))];
        let check = |new: &str, path: &[&str]| {
            same_except(parse("a = 1\n").root(), parse(new).root(), path, Some(&x))
        };
        assert!(check("a = 1\n[p.q.t]\nx = 1\n", &["p", "q", "t"]));
        assert!(
            !check("a = 1\n[p.q.t]\nx = 2\n", &["p", "q", "t"]),
            "other entries"
        );
        assert!(
            !check("a = 1\n[p]\ny = 2\n[p.t]\nx = 1\n", &["p", "t"]),
            "the parent holds more"
        );
        assert!(
            !check("a = 1\n[p.u]\nx = 1\n", &["p", "t"]),
            "another table"
        );
        assert!(
            !check("a = 1\np = 1\n", &["p", "t"]),
            "a value, not a table"
        );
        assert!(
            !check("a = 1\np.t = 1\n", &["p", "t"]),
            "the table is a value"
        );
        assert!(!same_except(
            parse("a = 1\n").root(),
            parse("a = 1\n[p.t]\nx = 1\n").root(),
            &["p", "t"],
            None
        ));
        assert!(!same_except(
            parse("p = 1\n").root(),
            parse("[p.t]\nx = 1\n").root(),
            &["p", "t"],
            Some(&x)
        ));
    }

    #[test]
    fn lets_only_a_parent_made_for_the_table_go_with_it() {
        let check =
            |old: &str, path: &[&str]| same_except(parse(old).root(), parse("").root(), path, None);
        assert!(check("[p.q.t]\nx = 1\n", &["p", "q", "t"]));
        assert!(
            !check("[p]\n[p.t]\nx = 1\n", &["p", "t"]),
            "a header defined the parent"
        );
        assert!(
            !check("[p.t]\nx = 1\n[p.u]\n", &["p", "t"]),
            "the parent held more"
        );
        assert!(
            !check("p.y = 1\n[p.t]\nx = 1\n", &["p", "t"]),
            "dotted keys made the parent"
        );
        assert!(!check("[p.t]\nx = 1\n", &["p", "u"]), "another table");
        let changed = parse("[p.t]\nx = 1\n");
        assert!(!same_except(
            changed.root(),
            parse("[p.t]\nx = 2\n").root(),
            &["p"],
            None
        ));
        assert!(!same_except(
            parse("p = 1\n").root(),
            parse("").root(),
            &["p", "t"],
            None
        ));
        assert!(!same_except(
            parse("[p.t]\n").root(),
            parse("p = 1\n").root(),
            &["p", "t"],
            None
        ));
    }

    #[test]
    fn writes_a_path_as_a_dotted_key() {
        assert_eq!(
            path_text(&["mcp_servers", "docs-2_b"]),
            "mcp_servers.docs-2_b"
        );
        assert_eq!(
            path_text(&["mcp_servers", "my server", "a.b", "", "é"]),
            "mcp_servers.\"my server\".\"a.b\".\"\".\"é\""
        );
        assert_eq!(path_text(&[]), "");
    }

    #[test]
    fn finds_lines_and_their_starts() {
        let text = "ab\ncd\n\nef";
        assert_eq!(line_start(text, 0), 0);
        assert_eq!(line_start(text, 4), 3);
        assert_eq!(line_start(text, 6), 6);
        assert_eq!(line_start(text, 99), 0);
        assert_eq!(next_line_start(text, 0), 3);
        assert_eq!(next_line_start(text, 2), 3);
        assert_eq!(next_line_start(text, 7), text.len());
        assert_eq!(next_line_start(text, 99), text.len());
        assert_eq!(back_over(text, 7, 0, is_blank), 6);
        assert_eq!(back_over(text, 7, 7, is_blank), 7);
        assert_eq!(back_over(text, 0, 0, is_blank), 0);
        assert!(is_blank(" \t\r\n"));
        assert!(!is_blank(" x\n"));
        assert!(is_comment(" \t# x\n"));
        assert!(!is_comment("x # y\n"));
        assert_eq!(bom_len("\u{feff}x"), 3);
        assert_eq!(bom_len("x"), 0);
        assert!(uses_crlf("a\r\nb\n"));
        assert!(!uses_crlf("a\nb\r\n"));
        assert!(!uses_crlf("\n"));
        assert!(!uses_crlf("a"));
    }

    /// The base texts the property tests edit.
    fn bases() -> Vec<String> {
        vec![
            String::new(),
            "\u{feff}".to_owned(),
            "model = \"m\"".to_owned(),
            "[mcp_servers]\nkeep = true\n".to_owned(),
            CONFIG.to_owned(),
            CONFIG.replace('\n', "\r\n"),
        ]
    }

    /// A string of up to six characters from a pool of every kind the writer treats
    /// differently.
    fn random_string(rng: &mut TestRng) -> String {
        const POOL: &[char] = &[
            'a', 'Z', ' ', '"', '\\', '\'', '\n', '\r', '\t', '\u{0}', '\u{7f}', 'é', '𝄞', '#',
            '[', ']', '=', '.',
        ];
        (0..rng.below(7)).map(|_| *rng.pick(POOL)).collect()
    }

    /// A value nested at most `depth` levels, whose tables never repeat a key.
    fn random_value(rng: &mut TestRng, depth: usize) -> ValueKind {
        match rng.below(if depth == 0 { 4 } else { 6 }) {
            0 => ValueKind::String(random_string(rng)),
            1 => ValueKind::Integer(i64::from_ne_bytes(rng.next_u64().to_ne_bytes())),
            2 => {
                let any = f64::from_bits(rng.next_u64());
                ValueKind::Float(*rng.pick(&[
                    0.0,
                    -0.0,
                    1.5,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NAN,
                    -f64::NAN,
                    any,
                ]))
            }
            3 => ValueKind::Boolean(rng.below(2) == 1),
            4 => ValueKind::Array(Array::new(
                (0..rng.below(4))
                    .map(|_| Value::from(random_value(rng, depth - 1)))
                    .collect(),
            )),
            _ => {
                let mut table = Table::new_inline();
                for _ in 0..rng.below(4) {
                    let key = random_string(rng);
                    if !table.contains_key(&key) {
                        table.insert(key, random_value(rng, depth - 1));
                    }
                }
                ValueKind::Table(table)
            }
        }
    }

    /// One to four entries with different names.
    fn random_entries(rng: &mut TestRng) -> Vec<(&'static str, ValueKind)> {
        const NAMES: &[&str] = &["command", "args", "env", "my key", "", "é", "a.b"];
        let mut entries: Vec<(&'static str, ValueKind)> = Vec::new();
        for _ in 0..=rng.below(4) {
            let name = *rng.pick(NAMES);
            if entries.iter().all(|(other, _)| *other != name) {
                entries.push((name, random_value(rng, 3)));
            }
        }
        entries
    }

    fn non_blank_lines(text: &str) -> Vec<&str> {
        text.lines().filter(|line| !is_blank(line)).collect()
    }

    #[test]
    fn adding_removing_and_replacing_change_only_the_table() {
        const NAMES: &[&str] = &["roadmap", "my server", "a.b", "café", "x-1_2", ""];
        let bases = bases();
        for seed in 0..256 {
            let mut rng = TestRng::new(seed);
            let base_text = rng.pick(&bases);
            let base = parse(base_text);
            let path = ["mcp_servers", *rng.pick(NAMES)];
            let entries = random_entries(&mut rng);

            let mut added = base.clone();
            added
                .add_table(&path, &entries)
                .unwrap_or_else(|error| panic!("seed {seed}: adding failed: {error}"));
            assert!(
                same_except(base.root(), added.root(), &path, Some(&entries)),
                "seed {seed}: adding changed something else:\n{}",
                added.as_str()
            );

            let mut removed = added.clone();
            removed
                .remove_table(&path)
                .unwrap_or_else(|error| panic!("seed {seed}: removing failed: {error}"));
            assert!(
                same_table(base.root(), removed.root()),
                "seed {seed}: removing didn't give back the data"
            );
            assert_eq!(
                non_blank_lines(removed.as_str()),
                non_blank_lines(base_text),
                "seed {seed}"
            );

            let others = random_entries(&mut rng);
            let header = added.get(&path).map_or(0, |table| table.span.start);
            let before = &added.as_str()[..line_start(added.as_str(), header)];
            let mut replaced = added.clone();
            replaced
                .replace_table(&path, &others)
                .unwrap_or_else(|error| panic!("seed {seed}: replacing failed: {error}"));
            assert!(
                same_except(added.root(), replaced.root(), &path, Some(&others)),
                "seed {seed}: replacing changed something else:\n{}",
                replaced.as_str()
            );
            assert!(replaced.as_str().starts_with(before), "seed {seed}");
        }
    }

    #[test]
    fn describes_each_error() {
        let path = || "mcp_servers.docs".to_owned();
        let cases = [
            (
                Error::TooLarge { length: 1_048_577 },
                "the TOML is 1048577 bytes, more than the 1048576 bytes Agenticforge reads",
            ),
            (
                Error::NotUtf8(at(2, 3)),
                "the TOML isn't UTF-8 at line 2, column 3",
            ),
            (
                Error::TooDeep(at(1, 69)),
                "tables and arrays nest more than 64 levels deep at line 1, column 69",
            ),
            (
                Error::Malformed {
                    at: at(2, 1),
                    problem: "the key is defined twice".to_owned(),
                },
                "the TOML is malformed at line 2, column 1: the key is defined twice",
            ),
            (
                Error::Exists(path()),
                "the table `mcp_servers.docs` already exists",
            ),
            (
                Error::Missing(path()),
                "there is no table `mcp_servers.docs`",
            ),
            (
                Error::NoHeader(path()),
                "the table `mcp_servers.docs` has no `[mcp_servers.docs]` header of its own, \
                 which Agenticforge needs to change the table as a whole; edit it by hand",
            ),
            (
                Error::NoEntries(path()),
                "the table `mcp_servers.docs` would have no entries, and Agenticforge writes no \
                 empty table",
            ),
            (
                Error::Scattered(path()),
                "the table `mcp_servers.docs` is written in pieces with other tables between \
                 them, so Agenticforge can't change it without touching them; edit it by hand",
            ),
            (
                Error::Refused {
                    path: path(),
                    problem: "the entry \"command\" is given twice".to_owned(),
                },
                "couldn't write the table `mcp_servers.docs`: the entry \"command\" is given \
                 twice",
            ),
            (
                Error::Tangled(path()),
                "couldn't change the table `mcp_servers.docs` without changing other parts of \
                 the file; edit it by hand",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
        }
    }
}
