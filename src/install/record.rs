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

//! [`Record`], the record of installed entries, which a project keeps in [`RECORD`].
//!
//! The record says which clients the project uses, which entries Agenticforge installed, the
//! Doctrina commit or the module version each came from, and each file it wrote for them with the
//! hash of what it wrote, and for a rule's file the hash of its general text too, and each entry
//! it wrote in a client's configuration file with the hash of that entry. A project commits it, so
//! teammates share it, and a later command reads it back to tell the files Agenticforge wrote from
//! the user's own. It is read as hostile input:
//! [`Record::parse`] accepts only the lines that [`Record`] writes, with comments and blank
//! lines, and refuses anything else with the number of its line ("The record of installed
//! entries" in `docs/subsystems/install.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::path::check_fixed;
use super::{ConfigFormat, ConfigKey};

/// Where the record is, from the project root.
pub const RECORD: &str = ".agenticforge/installed";

/// The comment the record starts with.
const HEADER: &str = "# The entries Agenticforge installed in this project. Agenticforge writes \
                      this file; don't edit it.";

/// The word that starts the line of clients.
const CLIENTS: &str = "clients";

/// The number of hexadecimal digits in a Git commit hash.
const COMMIT_DIGITS: usize = 40;

/// The number of hexadecimal digits in a file's hash, 64 bits.
const HASH_DIGITS: usize = 16;

/// What Agenticforge installed in a project, and for which clients.
///
/// Its text, which [`fmt::Display`] writes and [`Record::parse`] reads, is a comment, the line of
/// clients, then each entry in the order of the numbers, each followed by its files, indented by
/// two spaces, in the order of their paths, then by its entries in configuration files, in the
/// order of their paths and keys. A file's hash follows its path, and a rule's file has the hash
/// of its general text after that. A configuration entry's line holds the file's path, the
/// entry's key, and the entry's hash. A module, such as an MCP server, has its version where a
/// rule or a skill has its Doctrina commit:
///
/// ```text
/// # The entries Agenticforge installed in this project. Agenticforge writes this file; don't edit it.
/// clients claude-code codex
/// 19 rule rust 1f21b083548f1e26b11ade42908654e72549abd6
///   .claude/rules/rust.md 9f3c0a6e1d2b4c58 2c7e19b0a4d3f615
/// 33 skill next-task 1f21b083548f1e26b11ade42908654e72549abd6
///   .agents/skills/next-task/SKILL.md 41b0c2d3e4f50617
///   .claude/skills/next-task/SKILL.md 41b0c2d3e4f50617
/// 39 mcp-server doctrina 0.1.1
///   .codex/config.toml mcp_servers.doctrina 5d0e2b7c1a3f4968
///   .mcp.json mcpServers.doctrina 5d0e2b7c1a3f4968
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    /// The names of the clients the project uses, as `--client` takes them, such as
    /// `claude-code`.
    pub clients: BTreeSet<String>,
    /// The installed entries, by number.
    pub entries: BTreeMap<u32, Installed>,
}

/// One installed entry in the [`Record`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    /// Its kind, as `agenticforge list --kind` takes it, such as `rule` or `mcp-server`.
    pub kind: String,
    /// Its name in the catalog, such as `rust`.
    pub name: String,
    /// Where what Agenticforge wrote for it came from: the full hash of the Doctrina commit, for
    /// a rule or a skill, or the version of the module, such as `0.1.1`, for an agent or an MCP
    /// server.
    pub source: String,
    /// Each file Agenticforge wrote for it, from the project root, with the hashes of what it
    /// wrote.
    pub files: BTreeMap<String, Written>,
    /// Each entry Agenticforge wrote for it in a client's configuration file, by the file's path
    /// from the project root and the entry's key, such as `mcpServers.doctrina`, with the hash of
    /// the entry as written ([`Fields::hash`](super::Fields::hash)).
    pub settings: BTreeMap<(String, ConfigKey), u64>,
}

/// The hashes the [`Record`] keeps of one file that Agenticforge wrote, which tell whether the
/// user changed the file since.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Written {
    /// The 64-bit FNV-1a hash of the bytes written ([`fnv1a`](super::fnv1a)).
    pub hash: u64,
    /// For a rule's file, the hash of its general text, the rule without its **Project details**
    /// values ([`general_hash`](super::general_hash)), so that an update can tell an edit to the
    /// rule from the values filled in. `None` for any other file.
    pub general: Option<u64>,
}

impl fmt::Display for Record {
    /// Writes the record's text. It parses back to the same record when every kind, name, and
    /// client is one or more of `a`–`z`, `0`–`9`, and `-`, every source is 40 lowercase
    /// hexadecimal digits or a version of three numbers, every entry has a file or a
    /// configuration entry, every path is a path in the project, every configuration file's
    /// name ends with `.json` or `.toml`, and every key is a [`ConfigKey`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{HEADER}")?;
        f.write_str(CLIENTS)?;
        for client in &self.clients {
            write!(f, " {client}")?;
        }
        f.write_str("\n")?;
        for (number, entry) in &self.entries {
            writeln!(f, "{number} {} {} {}", entry.kind, entry.name, entry.source)?;
            for (path, written) in &entry.files {
                write!(f, "  {path} {:016x}", written.hash)?;
                if let Some(general) = written.general {
                    write!(f, " {general:016x}")?;
                }
                f.write_str("\n")?;
            }
            for ((path, key), hash) in &entry.settings {
                writeln!(f, "  {path} {key} {hash:016x}")?;
            }
        }
        Ok(())
    }
}

impl Record {
    /// Reads a record from its text.
    ///
    /// Lines end with `\n` or `\r\n`, so a record checked out with Windows line endings still
    /// reads. An empty line, and a line that starts with `#`, are skipped. The other lines are:
    ///
    /// - `clients` followed by the names of the clients, each after one space;
    /// - an entry: its number, its kind, its name, and its source, separated by single spaces;
    /// - one of the entry's files, after it: two spaces, the path, one space, and the hash as 16
    ///   lowercase hexadecimal digits, then, for a rule's file, one space and the hash of its
    ///   general text, in the same form;
    /// - one of the entry's configuration entries, after it: two spaces, the file's path, one
    ///   space, the entry's key, one space, and the entry's hash, in the same form.
    ///
    /// A kind, a name, and a client are one or more of `a`–`z`, `0`–`9`, and `-`, a number is the
    /// digits 0 to 9 up to `u32::MAX`, a source is a commit of 40 lowercase hexadecimal digits or
    /// a version of three numbers separated by `.`, each `0` or digits that don't start with `0`,
    /// and a path is parts separated by `/`, each a part that a path in the project may have. A
    /// configuration file's path ends with `.json` or `.toml`, and its key is a [`ConfigKey`],
    /// which holds a `.` and so never looks like a hash. Whether each entry, client, path, and key
    /// is one Agenticforge knows, and whether the source suits the kind, is for the caller to
    /// check.
    ///
    /// # Errors
    ///
    /// Returns a [`RecordError`] with the number of the first line that is wrong:
    /// [`RecordProblem::Malformed`] for a line that is none of the above,
    /// [`RecordProblem::SecondClients`] for a second line of clients,
    /// [`RecordProblem::FileBeforeEntry`] for a file or a configuration entry before the first
    /// entry, [`RecordProblem::SecondEntry`] for a number listed before,
    /// [`RecordProblem::SecondFile`] for a path listed before as a file,
    /// [`RecordProblem::SecondSetting`] for a configuration entry listed before, and
    /// [`RecordProblem::NoFiles`] for an entry with neither files nor configuration entries.
    ///
    /// # Examples
    ///
    /// ```
    /// use agenticforge::install::Record;
    ///
    /// # fn main() -> Result<(), agenticforge::install::RecordError> {
    /// let text = "clients\n\
    ///             25 rule writing 1f21b083548f1e26b11ade42908654e72549abd6\n  \
    ///             .claude/rules/writing.md 0123456789abcdef\n";
    /// let record = Record::parse(text)?;
    /// assert!(record.clients.is_empty());
    /// let written = record.entries[&25].files[".claude/rules/writing.md"];
    /// assert_eq!(written.hash, 0x0123_4567_89ab_cdef);
    /// assert_eq!(written.general, None);
    /// # Ok(())
    /// # }
    /// ```
    pub fn parse(text: &str) -> Result<Self, RecordError> {
        let mut record = Self::default();
        let mut has_clients = false;
        // The paths and configuration entries of every entry, so no two entries claim one.
        let mut paths = BTreeSet::new();
        let mut settings = BTreeSet::new();
        // The entry whose files the next lines list, with the number of its line.
        let mut current: Option<(usize, u32, Installed)> = None;
        for (index, line) in text.split('\n').enumerate() {
            let line_number = index + 1;
            let refuse = |problem| RecordError {
                line: line_number,
                problem,
            };
            let line = line.strip_suffix('\r').unwrap_or(line);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(file) = line.strip_prefix("  ") {
                let Some((_, _, entry)) = current.as_mut() else {
                    return Err(refuse(RecordProblem::FileBeforeEntry));
                };
                match item_line(file).ok_or_else(|| refuse(RecordProblem::Malformed))? {
                    Item::File(path, written) => {
                        if !paths.insert(path) {
                            return Err(refuse(RecordProblem::SecondFile));
                        }
                        entry.files.insert(path.to_owned(), written);
                    }
                    Item::Setting(path, key, hash) => {
                        if !settings.insert((path, key.clone())) {
                            return Err(refuse(RecordProblem::SecondSetting));
                        }
                        entry.settings.insert((path.to_owned(), key), hash);
                    }
                }
                continue;
            }
            close(&mut record, current.take())?;
            let mut words = line.split(' ');
            if words.next() == Some(CLIENTS) {
                if has_clients {
                    return Err(refuse(RecordProblem::SecondClients));
                }
                has_clients = true;
                for client in words {
                    if !is_word(client) {
                        return Err(refuse(RecordProblem::Malformed));
                    }
                    record.clients.insert(client.to_owned());
                }
                continue;
            }
            let (number, entry) =
                entry_line(line).ok_or_else(|| refuse(RecordProblem::Malformed))?;
            if record.entries.contains_key(&number) {
                return Err(refuse(RecordProblem::SecondEntry(number)));
            }
            current = Some((line_number, number, entry));
        }
        close(&mut record, current)?;
        Ok(record)
    }
}

/// Adds `current`, the entry on the line it names, to `record`, once its files are read.
fn close(record: &mut Record, current: Option<(usize, u32, Installed)>) -> Result<(), RecordError> {
    let Some((line, number, entry)) = current else {
        return Ok(());
    };
    if entry.files.is_empty() && entry.settings.is_empty() {
        return Err(RecordError {
            line,
            problem: RecordProblem::NoFiles(number),
        });
    }
    record.entries.insert(number, entry);
    Ok(())
}

/// Reads an entry's line: its number, kind, name, and source.
fn entry_line(line: &str) -> Option<(u32, Installed)> {
    let words: Vec<&str> = line.split(' ').collect();
    let [number, kind, name, source] = words.as_slice() else {
        return None;
    };
    if !digits(number) {
        return None;
    }
    let number = number.parse().ok()?;
    let valid =
        is_word(kind) && is_word(name) && (is_hex(source, COMMIT_DIGITS) || is_version(source));
    valid.then(|| {
        (
            number,
            Installed {
                kind: (*kind).to_owned(),
                name: (*name).to_owned(),
                source: (*source).to_owned(),
                files: BTreeMap::new(),
                settings: BTreeMap::new(),
            },
        )
    })
}

/// One of an entry's lines in the record, after the entry's own.
enum Item<'a> {
    /// A file: its path, and its hashes.
    File(&'a str, Written),
    /// An entry in a configuration file: the file's path, the entry's key, and its hash.
    Setting(&'a str, ConfigKey, u64),
}

/// Reads one of an entry's lines, without its two leading spaces: a file's path, its hash, and
/// the hash of its general text, if it has one; or a configuration file's path, an entry's key,
/// and the entry's hash.
fn item_line(line: &str) -> Option<Item<'_>> {
    let words: Vec<&str> = line.split(' ').collect();
    let (path, rest) = words.split_first()?;
    if !path.split('/').all(|part| check_fixed(part).is_ok()) {
        return None;
    }
    match rest {
        [hash] => Some(Item::File(
            path,
            Written {
                hash: file_hash(hash)?,
                general: None,
            },
        )),
        [hash, general] if is_hex(hash, HASH_DIGITS) => Some(Item::File(
            path,
            Written {
                hash: file_hash(hash)?,
                general: Some(file_hash(general)?),
            },
        )),
        [key, hash] if ConfigFormat::of_name(path).is_some() => Some(Item::Setting(
            path,
            ConfigKey::parse(key)?,
            file_hash(hash)?,
        )),
        _ => None,
    }
}

/// Whether `text` is a version of three numbers separated by `.`, each `0` or digits that don't
/// start with `0`, as SemVer writes a release.
fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| digits(part) && (*part == "0" || !part.starts_with('0')))
}

/// Reads a hash written as [`HASH_DIGITS`] lowercase hexadecimal digits.
fn file_hash(word: &str) -> Option<u64> {
    if !is_hex(word, HASH_DIGITS) {
        return None;
    }
    u64::from_str_radix(word, 16).ok()
}

/// Whether `text` is one or more of the digits 0 to 9.
fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `text` is one or more of `a`–`z`, `0`–`9`, and `-`.
fn is_word(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Whether `text` is exactly `length` lowercase hexadecimal digits.
fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Why a record couldn't be read: the line that is wrong, and what is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordError {
    /// The line, counted from 1.
    pub line: usize,
    /// What is wrong with it.
    pub problem: RecordProblem,
}

/// What is wrong with a line of a record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordProblem {
    /// The line isn't a comment, the line of clients, an entry, or one of an entry's files or
    /// configuration entries.
    Malformed,
    /// The line lists the clients, which a line before it already did.
    SecondClients,
    /// The line lists a file or a configuration entry before any entry.
    FileBeforeEntry,
    /// The line lists the entry with this number, which a line before it already did.
    SecondEntry(u32),
    /// The line lists a file that a line before it already did, for this entry or another.
    SecondFile,
    /// The line lists a configuration entry that a line before it already did, for this entry or
    /// another.
    SecondSetting,
    /// The line lists the entry with this number, and neither a file nor a configuration entry
    /// follows it.
    NoFiles(u32),
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {} of \"{RECORD}\" ", self.line)?;
        match self.problem {
            RecordProblem::Malformed => f.write_str(
                "isn't a comment, the clients, an entry, or one of an entry's files or \
                 configuration entries",
            ),
            RecordProblem::SecondClients => f.write_str("lists the clients a second time"),
            RecordProblem::FileBeforeEntry => f.write_str("lists a file before any entry"),
            RecordProblem::SecondEntry(number) => {
                write!(f, "lists entry {number} a second time")
            }
            RecordProblem::SecondFile => f.write_str("lists a file a second time"),
            RecordProblem::SecondSetting => {
                f.write_str("lists an entry of a configuration file a second time")
            }
            RecordProblem::NoFiles(number) => write!(
                f,
                "lists entry {number} with no files and no configuration entries"
            ),
        }
    }
}

impl std::error::Error for RecordError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_rng::TestRng;

    const COMMIT: &str = "1f21b083548f1e26b11ade42908654e72549abd6";

    fn entry(kind: &str, name: &str, files: &[(&str, u64, Option<u64>)]) -> Installed {
        Installed {
            kind: kind.to_owned(),
            name: name.to_owned(),
            source: COMMIT.to_owned(),
            files: files
                .iter()
                .map(|&(path, hash, general)| (path.to_owned(), Written { hash, general }))
                .collect(),
            settings: BTreeMap::new(),
        }
    }

    /// An MCP server's entry at `version`, with the entries `settings` lists in configuration
    /// files: each file's path, the entry's key, and its hash.
    fn server(name: &str, version: &str, settings: &[(&str, &str, u64)]) -> Installed {
        Installed {
            kind: "mcp-server".to_owned(),
            name: name.to_owned(),
            source: version.to_owned(),
            files: BTreeMap::new(),
            settings: settings
                .iter()
                .map(|&(path, key, hash)| ((path.to_owned(), ConfigKey::parse(key).unwrap()), hash))
                .collect(),
        }
    }

    /// A record with two clients, a rule with the hash of its general text, a skill with two
    /// files, and an MCP server with an entry in two configuration files.
    fn sample() -> Record {
        Record {
            clients: ["claude-code", "codex"].map(str::to_owned).into(),
            entries: [
                (
                    19,
                    entry(
                        "rule",
                        "rust",
                        &[(".claude/rules/rust.md", 0x9f3c, Some(0xab))],
                    ),
                ),
                (
                    33,
                    entry(
                        "skill",
                        "next-task",
                        &[
                            (".agents/skills/next-task/SKILL.md", u64::MAX, None),
                            (".claude/skills/next-task/SKILL.md", 0, None),
                        ],
                    ),
                ),
                (
                    39,
                    server(
                        "doctrina",
                        "0.1.0",
                        &[
                            (".mcp.json", "mcpServers.doctrina", 0x12),
                            (".codex/config.toml", "mcp_servers.doctrina", 0x34),
                        ],
                    ),
                ),
            ]
            .into(),
        }
    }

    const SAMPLE: &str = "\
# The entries Agenticforge installed in this project. Agenticforge writes this file; don't edit it.
clients claude-code codex
19 rule rust 1f21b083548f1e26b11ade42908654e72549abd6
  .claude/rules/rust.md 0000000000009f3c 00000000000000ab
33 skill next-task 1f21b083548f1e26b11ade42908654e72549abd6
  .agents/skills/next-task/SKILL.md ffffffffffffffff
  .claude/skills/next-task/SKILL.md 0000000000000000
39 mcp-server doctrina 0.1.0
  .codex/config.toml mcp_servers.doctrina 0000000000000034
  .mcp.json mcpServers.doctrina 0000000000000012
";

    fn refused(text: &str) -> RecordError {
        Record::parse(text).unwrap_err()
    }

    fn error(line: usize, problem: RecordProblem) -> RecordError {
        RecordError { line, problem }
    }

    #[test]
    fn writes_the_header_the_clients_and_each_entry_with_its_files() {
        assert_eq!(sample().to_string(), SAMPLE);
    }

    #[test]
    fn writes_an_empty_record_as_the_header_and_no_clients() {
        assert_eq!(
            Record::default().to_string(),
            format!("{HEADER}\nclients\n")
        );
    }

    #[test]
    fn reads_what_it_writes() {
        assert_eq!(Record::parse(SAMPLE).unwrap(), sample());
        assert_eq!(
            Record::parse(&Record::default().to_string()).unwrap(),
            Record::default()
        );
    }

    #[test]
    fn reads_windows_line_endings_comments_and_blank_lines() {
        let text = SAMPLE
            .replace('\n', "\r\n")
            .replace("clients", "\n# A note\r\nclients");
        assert_eq!(Record::parse(&text).unwrap(), sample());
    }

    #[test]
    fn reads_an_empty_text_and_one_without_clients_as_empty() {
        assert_eq!(Record::parse("").unwrap(), Record::default());
        assert_eq!(
            Record::parse("# only a comment").unwrap(),
            Record::default()
        );
    }

    #[test]
    fn reads_a_number_with_leading_zeros_and_the_largest_number() {
        let text = format!("019 rule rust {COMMIT}\n  a 0000000000000001\n");
        assert_eq!(
            Record::parse(&text)
                .unwrap()
                .entries
                .keys()
                .collect::<Vec<_>>(),
            [&19]
        );
        let text = format!("4294967295 rule rust {COMMIT}\n  a 0000000000000001\n");
        assert!(
            Record::parse(&text)
                .unwrap()
                .entries
                .contains_key(&u32::MAX)
        );
    }

    #[test]
    fn refuses_a_line_that_is_none_of_its_kinds() {
        let entry = format!("19 rule rust {COMMIT}");
        let lines = [
            // The sketch of an earlier design, with one Doctrina line for the whole record.
            format!("doctrina {COMMIT}"),
            " 19 rule rust".to_owned(),
            // One word too few, one too many, and two spaces between words.
            format!("19 rule {COMMIT}"),
            format!("{entry} extra"),
            format!("19  rule rust {COMMIT}"),
            // A number that isn't one, or is one past `u32::MAX`.
            format!("+19 rule rust {COMMIT}"),
            format!("4294967296 rule rust {COMMIT}"),
            // A kind or a name with a capital, a space, or an underscore.
            format!("19 Rule rust {COMMIT}"),
            format!("19 rule rust_2 {COMMIT}"),
            // A commit that is short, long, in capitals, or not hexadecimal.
            format!("19 rule rust {}", &COMMIT[1..]),
            format!("19 rule rust {COMMIT}0"),
            format!("19 rule rust {}", COMMIT.to_uppercase()),
            format!("19 rule rust {}g", &COMMIT[1..]),
            // A version of two or four numbers, an empty number, a number with a leading zero, a
            // sign, a letter, or a prefix.
            "39 mcp-server doctrina 0.1".to_owned(),
            "39 mcp-server doctrina 0.1.0.0".to_owned(),
            "39 mcp-server doctrina 0..1".to_owned(),
            "39 mcp-server doctrina 0.01.0".to_owned(),
            "39 mcp-server doctrina 0.1.+1".to_owned(),
            "39 mcp-server doctrina 0.1.0a".to_owned(),
            "39 mcp-server doctrina v0.1.0".to_owned(),
            // A client that isn't a word, or two spaces before one.
            "clients Claude".to_owned(),
            "clients  codex".to_owned(),
            "clients codex ".to_owned(),
            "clientsx".to_owned(),
        ];
        for line in lines {
            assert_eq!(
                refused(&format!("{line}\n")),
                error(1, RecordProblem::Malformed),
                "{line:?}"
            );
        }
    }

    #[test]
    fn refuses_a_file_line_with_a_bad_path_or_hash() {
        let files = [
            // A path with `..`, an empty part, a leading `/`, a backslash, or a space.
            "../a 0000000000000001",
            "a//b 0000000000000001",
            "/a 0000000000000001",
            "a\\b 0000000000000001",
            "a b 0000000000000001",
            // A hash that is short, long, in capitals, with a sign, or missing.
            "a 000000000000001",
            "a 00000000000000001",
            "a 000000000000000A",
            "a +000000000000001",
            "a",
            "a ",
            // A general text's hash that is short or not hexadecimal, a space after it, two
            // spaces before it, or a third hash.
            "a 0000000000000001 000000000000001",
            "a 0000000000000001 000000000000000g",
            "a 0000000000000001 0000000000000002 ",
            "a 0000000000000001  0000000000000002",
            "a 0000000000000001 0000000000000002 0000000000000003",
        ];
        for file in files {
            let text = format!("19 rule rust {COMMIT}\n  {file}\n");
            assert_eq!(
                refused(&text),
                error(2, RecordProblem::Malformed),
                "{file:?}"
            );
        }
    }

    #[test]
    fn reads_versions_with_zeros_and_numbers_of_several_digits() {
        for version in ["0.0.0", "10.20.300", "1.0.0"] {
            let text = format!("39 mcp-server doctrina {version}\n  a.json a.b 0000000000000001\n");
            assert_eq!(
                Record::parse(&text).unwrap().entries[&39].source,
                version,
                "{version}"
            );
        }
    }

    #[test]
    fn reads_a_configuration_entry_in_a_json_or_toml_file_in_any_case() {
        let text = "39 mcp-server doctrina 0.1.0\n  \
                    a.json a.b 0000000000000001\n  \
                    b/c.TOML x.y-z.w_1 0000000000000002\n";
        let record = Record::parse(text).unwrap();
        assert_eq!(
            record.entries[&39],
            server(
                "doctrina",
                "0.1.0",
                &[("a.json", "a.b", 1), ("b/c.TOML", "x.y-z.w_1", 2)]
            )
        );
    }

    #[test]
    fn refuses_a_configuration_entry_line_with_a_bad_path_key_or_hash() {
        let settings = [
            // A file that isn't JSON or TOML, or has no extension.
            "a.yaml a.b 0000000000000001",
            "a a.b 0000000000000001",
            // A key of one name, with an empty name, or with a character a name can't have.
            "a.json a 0000000000000001",
            "a.json a..b 0000000000000001",
            "a.json .a.b 0000000000000001",
            "a.json a.b. 0000000000000001",
            "a.json a.b$ 0000000000000001",
            "a.json a.\"b\" 0000000000000001",
            // A hash that is short, long, or in capitals, or a word after it.
            "a.json a.b 000000000000001",
            "a.json a.b 00000000000000001",
            "a.json a.b 000000000000000A",
            "a.json a.b 0000000000000001 x",
            // A path with `..`.
            "../a.json a.b 0000000000000001",
        ];
        for setting in settings {
            let text = format!("39 mcp-server doctrina 0.1.0\n  {setting}\n");
            assert_eq!(
                refused(&text),
                error(2, RecordProblem::Malformed),
                "{setting:?}"
            );
        }
    }

    #[test]
    fn refuses_a_configuration_entry_listed_twice_for_one_entry_or_two() {
        let text = "39 mcp-server doctrina 0.1.0\n  \
                    a.json a.b 0000000000000001\n  \
                    a.json a.b 0000000000000002\n";
        assert_eq!(refused(text), error(3, RecordProblem::SecondSetting));
        let text = "39 mcp-server doctrina 0.1.0\n  \
                    a.json a.b 0000000000000001\n\
                    40 mcp-server roadmap 0.1.0\n  \
                    a.json a.b 0000000000000001\n";
        assert_eq!(refused(text), error(4, RecordProblem::SecondSetting));
        // The same key in another file, and another key in the same file, are other entries.
        let text = "39 mcp-server doctrina 0.1.0\n  \
                    a.json a.b 0000000000000001\n  \
                    b.json a.b 0000000000000001\n  \
                    a.json a.c 0000000000000001\n";
        assert_eq!(Record::parse(text).unwrap().entries[&39].settings.len(), 3);
    }

    #[test]
    fn refuses_a_second_line_of_clients() {
        assert_eq!(
            refused("clients\n# note\nclients codex\n"),
            error(3, RecordProblem::SecondClients)
        );
    }

    #[test]
    fn refuses_a_file_before_any_entry() {
        assert_eq!(
            refused("clients\n  a 0000000000000001\n"),
            error(2, RecordProblem::FileBeforeEntry)
        );
    }

    #[test]
    fn refuses_an_entry_listed_twice() {
        let text = format!(
            "19 rule rust {COMMIT}\n  a 0000000000000001\n19 rule go {COMMIT}\n  b 0000000000000001\n"
        );
        assert_eq!(refused(&text), error(3, RecordProblem::SecondEntry(19)));
    }

    #[test]
    fn refuses_a_file_listed_twice_for_one_entry_or_two() {
        let text = format!("19 rule rust {COMMIT}\n  a 0000000000000001\n  a 0000000000000002\n");
        assert_eq!(refused(&text), error(3, RecordProblem::SecondFile));
        let text = format!(
            "19 rule rust {COMMIT}\n  a 0000000000000001\n20 rule go {COMMIT}\n  a 0000000000000001\n"
        );
        assert_eq!(refused(&text), error(4, RecordProblem::SecondFile));
    }

    #[test]
    fn refuses_an_entry_with_no_files() {
        let text = format!("19 rule rust {COMMIT}\n20 rule go {COMMIT}\n  a 0000000000000001\n");
        assert_eq!(refused(&text), error(1, RecordProblem::NoFiles(19)));
        let text = format!("clients\n19 rule rust {COMMIT}\n# end\n");
        assert_eq!(refused(&text), error(2, RecordProblem::NoFiles(19)));
    }

    #[test]
    fn an_error_names_the_line_and_the_problem() {
        let message = |line, problem| error(line, problem).to_string();
        assert_eq!(
            message(3, RecordProblem::Malformed),
            "line 3 of \".agenticforge/installed\" isn't a comment, the clients, an entry, or \
             one of an entry's files or configuration entries"
        );
        assert_eq!(
            message(1, RecordProblem::SecondClients),
            "line 1 of \".agenticforge/installed\" lists the clients a second time"
        );
        assert_eq!(
            message(2, RecordProblem::FileBeforeEntry),
            "line 2 of \".agenticforge/installed\" lists a file before any entry"
        );
        assert_eq!(
            message(4, RecordProblem::SecondEntry(19)),
            "line 4 of \".agenticforge/installed\" lists entry 19 a second time"
        );
        assert_eq!(
            message(5, RecordProblem::SecondFile),
            "line 5 of \".agenticforge/installed\" lists a file a second time"
        );
        assert_eq!(
            message(6, RecordProblem::NoFiles(7)),
            "line 6 of \".agenticforge/installed\" lists entry 7 with no files and no \
             configuration entries"
        );
        assert_eq!(
            message(7, RecordProblem::SecondSetting),
            "line 7 of \".agenticforge/installed\" lists an entry of a configuration file a \
             second time"
        );
    }

    /// A word of one to eight characters from `a`–`z`, `0`–`9`, and `-`.
    fn random_word(rng: &mut TestRng) -> String {
        const CHARACTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789-";
        (0..=rng.below(8))
            .map(|_| char::from(*rng.pick(CHARACTERS)))
            .collect()
    }

    /// A path of one to four parts, each from the characters a path part may have, ending with
    /// another character than `.`.
    fn random_path(rng: &mut TestRng) -> String {
        const CHARACTERS: &[u8] = b"Az09._-";
        (0..=rng.below(4))
            .map(|_| {
                let mut part: String = (0..rng.below(6))
                    .map(|_| char::from(*rng.pick(CHARACTERS)))
                    .collect();
                part.push('x');
                part
            })
            .collect::<Vec<_>>()
            .join("/")
    }

    fn random_record(rng: &mut TestRng) -> Record {
        let mut record = Record::default();
        for _ in 0..rng.below(4) {
            record.clients.insert(random_word(rng));
        }
        for _ in 0..rng.below(5) {
            let number = u32::try_from(rng.next_u64() >> 32).unwrap_or_default();
            let source = if rng.below(2) == 0 {
                format!("{:040x}", u128::from(rng.next_u64()))
            } else {
                [0, 1, 2].map(|_| rng.below(1000).to_string()).join(".")
            };
            let mut installed = Installed {
                kind: random_word(rng),
                name: random_word(rng),
                source,
                files: BTreeMap::new(),
                settings: BTreeMap::new(),
            };
            // One to four files and entries in configuration files, in any mix.
            for _ in 0..=rng.below(3) {
                let path = format!("{number}/{}", random_path(rng));
                if rng.below(2) == 0 {
                    let hash = rng.next_u64();
                    let general = (rng.below(2) == 0).then(|| rng.next_u64());
                    installed.files.insert(path, Written { hash, general });
                } else {
                    let extension = rng.pick(&["json", "toml", "JSON"]);
                    let names: Vec<String> = (0..=rng.below(3)).map(|_| random_word(rng)).collect();
                    let key = format!("{}.{}", random_word(rng), names.join("."));
                    installed.settings.insert(
                        (
                            format!("{path}.{extension}"),
                            ConfigKey::parse(&key).unwrap(),
                        ),
                        rng.next_u64(),
                    );
                }
            }
            record.entries.insert(number, installed);
        }
        record
    }

    #[test]
    fn reads_back_every_record_it_writes() {
        for seed in 0..512 {
            let record = random_record(&mut TestRng::new(seed));
            assert_eq!(
                Record::parse(&record.to_string()),
                Ok(record),
                "seed {seed}"
            );
        }
    }
}
