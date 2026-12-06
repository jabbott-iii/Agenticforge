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

//! A reader for the YAML front matter at the top of Doctrina's rules and skills, the subset that
//! "YAML front matter" in `docs/subsystems/formats.md` describes. Only `xtask` reads front
//! matter; the binary never parses YAML.
//!
//! Front matter is the block between a first line of `---` and the next line of `---`. The reader
//! accepts:
//!
//! - `key: value`, where the value is a plain scalar, a double-quoted string, or a single-quoted
//!   string, on the key's line;
//! - a list of strings, either as `[a, "b"]` on the key's line or as indented `- item` lines
//!   under `key:`;
//! - a map of strings, as indented `name: value` lines under `key:`, one level deep, which the
//!   `metadata` field of Agent Skills uses (SKILLS in `docs/specs.md`).
//!
//! Every value is read as text: `true` and `1.0` stay strings, and the caller decides what they
//! mean. Anything else, such as a comment, a block scalar, an anchor, or a deeper level of
//! nesting, is an error that names its line, so a new construct in Doctrina is noticed when it is
//! synced instead of being read wrong.

use std::fmt;

/// The front matter of a file: each key with its value, in the order of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FrontMatter {
    pub(crate) entries: Vec<(String, Value)>,
}

impl FrontMatter {
    /// Returns the value of `key`, if the front matter has it.
    pub(crate) fn get(&self, key: &str) -> Option<&Value> {
        self.entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value)
    }
}

/// A value in front matter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    /// A scalar, plain or quoted, with its quotes removed and its escapes decoded.
    Text(String),
    /// A list of strings.
    List(Vec<String>),
    /// A map of strings, in the order of the text.
    Map(Vec<(String, String)>),
}

/// Why front matter couldn't be read, and the line, from 1, where the reader stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Error {
    pub(crate) line: usize,
    pub(crate) problem: Problem,
}

/// What is wrong with a line of front matter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Problem {
    /// The front matter has no closing `---` line. The error's line is the opening one.
    Unclosed,
    /// A tab in a line's indentation, which YAML doesn't allow.
    Tab,
    /// A line that isn't `key: value` or `key:`, with a key of ASCII letters, digits, `-`, and
    /// `_`.
    NotAKey,
    /// A key given twice, at the top level or in one map.
    DuplicateKey(String),
    /// A `key:` with no value on its line and no indented lines under it. The error's line is the
    /// key's.
    MissingValue(String),
    /// An indented line that belongs to no `key:`, or one indented differently from the items
    /// before it in its list or map.
    Indentation,
    /// A YAML construct outside the subset, named.
    Unsupported(&'static str),
    /// A quoted string that doesn't close on its line.
    UnclosedQuote,
    /// An escape in a double-quoted string other than `\\`, `\"`, `\/`, `\n`, and `\t`.
    BadEscape(char),
    /// Text after the closing quote of a quoted string.
    AfterQuote,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Unclosed => write!(f, "the front matter has no closing `---` line"),
            Problem::Tab => write!(f, "a tab in the indentation; YAML indents with spaces"),
            Problem::NotAKey => write!(
                f,
                "expected `key: value` or `key:`, with a key of ASCII letters, digits, `-`, and `_`"
            ),
            Problem::DuplicateKey(key) => write!(f, "the key `{key}` appears twice"),
            Problem::MissingValue(key) => write!(
                f,
                "`{key}:` has no value on its line and no indented lines under it"
            ),
            Problem::Indentation => write!(
                f,
                "only the items of a list or a map under a `key:` are indented, each by the same \
                 amount"
            ),
            Problem::Unsupported(construct) => write!(
                f,
                "{construct} is outside the YAML subset that the front matter reader accepts"
            ),
            Problem::UnclosedQuote => write!(f, "a quoted string doesn't close on its line"),
            Problem::BadEscape(escape) => write!(
                f,
                "the escape `\\{escape}` isn't one of the five the reader decodes: `\\\\`, `\\\"`, \
                 `\\/`, `\\n`, and `\\t`"
            ),
            Problem::AfterQuote => write!(f, "text follows the closing quote"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl std::error::Error for Error {}

/// Reads the front matter at the start of `text`, the contents of a Markdown file. Returns `None`
/// when the first line isn't `---`, so the file has no front matter.
///
/// # Errors
///
/// An [`Error`] with the line and the [`Problem`], for front matter that never closes or that
/// uses YAML outside the subset.
pub(crate) fn parse(text: &str) -> Result<Option<FrontMatter>, Error> {
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line));
    if lines.next().map(|(_, line)| line) != Some("---") {
        return Ok(None);
    }
    let mut reader = Reader::default();
    for (number, line) in lines {
        if line == "---" {
            return reader
                .finish()
                .map_err(|failure| failure.at(number))
                .map(Some);
        }
        reader
            .line(number, line)
            .map_err(|failure| failure.at(number))?;
    }
    Err(Error {
        line: 1,
        problem: Problem::Unclosed,
    })
}

/// A problem found on a line, before the reader knows which line to blame: the line itself, or
/// the line of a `key:` whose block turned out to be empty.
enum Failure {
    Here(Problem),
    EmptyBlock { key: String, line: usize },
}

impl Failure {
    /// Places the failure, found while reading line `number`.
    fn at(self, number: usize) -> Error {
        match self {
            Failure::Here(problem) => Error {
                line: number,
                problem,
            },
            Failure::EmptyBlock { key, line } => Error {
                line,
                problem: Problem::MissingValue(key),
            },
        }
    }
}

impl From<Problem> for Failure {
    fn from(problem: Problem) -> Self {
        Failure::Here(problem)
    }
}

/// The front matter read so far, and the block that the next indented line belongs to.
#[derive(Default)]
struct Reader {
    entries: Vec<(String, Value)>,
    block: Block,
}

/// What an indented line would belong to.
#[derive(Default)]
enum Block {
    /// Nothing: the last key had its value on its own line.
    #[default]
    None,
    /// A `key:` with nothing after it yet, on the line given.
    Open { key: String, line: usize },
    /// A `key:` followed by `- item` lines, each indented by `indent` spaces.
    List {
        key: String,
        indent: usize,
        items: Vec<String>,
    },
    /// A `key:` followed by `name: value` lines, each indented by `indent` spaces.
    Map {
        key: String,
        indent: usize,
        entries: Vec<(String, String)>,
    },
}

impl Reader {
    /// Reads line `number` of the file, a line of front matter other than the closing `---`.
    fn line(&mut self, number: usize, line: &str) -> Result<(), Failure> {
        let content = line.trim_start_matches([' ', '\t']);
        if content.is_empty() {
            // A blank line ends nothing: a list may have blank lines between its items.
            return Ok(());
        }
        let indentation = line.get(..line.len() - content.len()).unwrap_or_default();
        if indentation.contains('\t') {
            return Err(Problem::Tab.into());
        }
        if content.starts_with('#') {
            return Err(Problem::Unsupported("a comment").into());
        }
        if indentation.is_empty() {
            self.top_level(number, content)
        } else {
            self.indented(indentation.len(), content)
        }
    }

    /// Reads line `number`, which starts at the left margin: `key: value` or `key:`.
    fn top_level(&mut self, number: usize, content: &str) -> Result<(), Failure> {
        self.close()?;
        let (key, value) = key_value(content)?;
        if self.entries.iter().any(|(name, _)| *name == key) {
            return Err(Problem::DuplicateKey(key).into());
        }
        if value.is_empty() {
            self.block = Block::Open { key, line: number };
        } else {
            let value = if value.starts_with('[') {
                Value::List(flow_list(value)?)
            } else {
                Value::Text(scalar(value)?)
            };
            self.entries.push((key, value));
        }
        Ok(())
    }

    /// Reads an indented line: an item of the list, or an entry of the map, under the last
    /// `key:`.
    fn indented(&mut self, indent: usize, content: &str) -> Result<(), Failure> {
        self.block = match std::mem::take(&mut self.block) {
            Block::None => return Err(Problem::Indentation.into()),
            Block::Open { key, .. } => {
                if let Some(item) = list_item(content) {
                    Block::List {
                        key,
                        indent,
                        items: vec![scalar(item)?],
                    }
                } else {
                    let (name, value) = key_value(content)?;
                    Block::Map {
                        key,
                        indent,
                        entries: vec![(name, map_value(value)?)],
                    }
                }
            }
            Block::List {
                key,
                indent: expected,
                mut items,
            } => {
                let item = list_item(content)
                    .filter(|_| indent == expected)
                    .ok_or(Problem::Indentation)?;
                items.push(scalar(item)?);
                Block::List { key, indent, items }
            }
            Block::Map {
                key,
                indent: expected,
                mut entries,
            } => {
                if indent != expected {
                    return Err(Problem::Indentation.into());
                }
                let (name, value) = key_value(content)?;
                if entries.iter().any(|(existing, _)| *existing == name) {
                    return Err(Problem::DuplicateKey(name).into());
                }
                entries.push((name, map_value(value)?));
                Block::Map {
                    key,
                    indent,
                    entries,
                }
            }
        };
        Ok(())
    }

    /// Ends the block of the last `key:`, and stores its value.
    fn close(&mut self) -> Result<(), Failure> {
        match std::mem::take(&mut self.block) {
            Block::None => {}
            Block::Open { key, line } => return Err(Failure::EmptyBlock { key, line }),
            Block::List { key, items, .. } => self.entries.push((key, Value::List(items))),
            Block::Map { key, entries, .. } => self.entries.push((key, Value::Map(entries))),
        }
        Ok(())
    }

    /// Ends the front matter at its closing `---` line.
    fn finish(mut self) -> Result<FrontMatter, Failure> {
        self.close()?;
        Ok(FrontMatter {
            entries: self.entries,
        })
    }
}

/// Splits `key: value` or `key:` into its key and its value, with spaces trimmed. The value is
/// empty for `key:`.
fn key_value(content: &str) -> Result<(String, &str), Problem> {
    let (key, value) = content.split_once(':').ok_or(Problem::NotAKey)?;
    let key_ok = !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
    if !key_ok || !(value.is_empty() || value.starts_with(' ')) {
        return Err(Problem::NotAKey);
    }
    Ok((key.to_owned(), value.trim()))
}

/// Returns the text of a `- item` line, or `None` for any other line.
fn list_item(content: &str) -> Option<&str> {
    if content == "-" {
        Some("")
    } else {
        content.strip_prefix("- ").map(str::trim)
    }
}

/// Reads the value of an entry in a map: a scalar, since maps hold only strings.
fn map_value(value: &str) -> Result<String, Problem> {
    if value.is_empty() {
        return Err(Problem::Unsupported("a block nested in a map"));
    }
    scalar(value)
}

/// Reads a scalar that fills the rest of its line: double-quoted, single-quoted, or plain.
fn scalar(text: &str) -> Result<String, Problem> {
    let (value, rest) = match text.chars().next() {
        Some('"') => double_quoted(text)?,
        Some('\'') => single_quoted(text)?,
        _ => return plain(text),
    };
    if rest.trim().is_empty() {
        Ok(value)
    } else {
        Err(Problem::AfterQuote)
    }
}

/// Reads a plain scalar, refusing text that YAML would read as something other than a string of
/// the same characters.
fn plain(text: &str) -> Result<String, Problem> {
    let mut chars = text.chars();
    let (first, second) = (chars.next(), chars.next());
    let refused = match first {
        None => Some("an empty value"),
        Some('[' | ']' | '{' | '}' | ',') => Some("a flow collection in this place"),
        Some('#') => Some("a comment"),
        Some('&' | '*' | '!') => Some("an anchor, alias, or tag"),
        Some('|' | '>') => Some("a block scalar"),
        Some('%' | '@' | '`') => Some("a value starting with a reserved character"),
        Some('-' | '?' | ':') if matches!(second, None | Some(' ')) => {
            Some("a nested block or a complex key")
        }
        Some(_) if text.contains(" #") => Some("a comment"),
        Some(_) if text.contains(": ") || text.ends_with(':') => Some("a nested map"),
        Some(_) => None,
    };
    match refused {
        Some(construct) => Err(Problem::Unsupported(construct)),
        None => Ok(text.trim_end().to_owned()),
    }
}

/// Reads a flow list, `[a, "b"]`, that fills the rest of its line.
fn flow_list(text: &str) -> Result<Vec<String>, Problem> {
    let inner = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .ok_or(Problem::Unsupported(
            "a flow list that doesn't end its line",
        ))?
        .trim();
    let mut items = Vec::new();
    if inner.is_empty() {
        return Ok(items);
    }
    let mut rest = inner;
    loop {
        let (item, after) = flow_item(rest)?;
        items.push(item);
        match after.trim_start().strip_prefix(',') {
            Some(next) => rest = next.trim_start(),
            None if after.trim().is_empty() => return Ok(items),
            None => return Err(Problem::AfterQuote),
        }
    }
}

/// Reads one item of a flow list, and returns it with the text after it.
fn flow_item(text: &str) -> Result<(String, &str), Problem> {
    match text.chars().next() {
        Some('"') => double_quoted(text),
        Some('\'') => single_quoted(text),
        _ => {
            let end = text.find(',').unwrap_or(text.len());
            let (item, rest) = text.split_at(end);
            if item.contains(['[', ']', '{', '}']) {
                return Err(Problem::Unsupported("a flow collection in this place"));
            }
            Ok((plain(item.trim())?, rest))
        }
    }
}

/// Reads the double-quoted string at the start of `text`, and returns its value and the text
/// after its closing quote.
fn double_quoted(text: &str) -> Result<(String, &str), Problem> {
    let mut value = String::new();
    let mut chars = text.char_indices().skip(1);
    while let Some((index, character)) = chars.next() {
        match character {
            // The quote is one byte long, so the text after it starts on a character boundary.
            '"' => return Ok((value, text.get(index + 1..).unwrap_or_default())),
            '\\' => match chars.next() {
                Some((_, '\\')) => value.push('\\'),
                Some((_, '"')) => value.push('"'),
                Some((_, '/')) => value.push('/'),
                Some((_, 'n')) => value.push('\n'),
                Some((_, 't')) => value.push('\t'),
                Some((_, other)) => return Err(Problem::BadEscape(other)),
                None => return Err(Problem::UnclosedQuote),
            },
            other => value.push(other),
        }
    }
    Err(Problem::UnclosedQuote)
}

/// Reads the single-quoted string at the start of `text`, where `''` stands for one quote, and
/// returns its value and the text after its closing quote.
fn single_quoted(text: &str) -> Result<(String, &str), Problem> {
    let mut value = String::new();
    let mut chars = text.char_indices().skip(1).peekable();
    while let Some((index, character)) = chars.next() {
        if character != '\'' {
            value.push(character);
        } else if chars.next_if(|&(_, next)| next == '\'').is_some() {
            value.push('\'');
        } else {
            return Ok((value, text.get(index + 1..).unwrap_or_default()));
        }
    }
    Err(Problem::UnclosedQuote)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Value {
        Value::Text(value.to_owned())
    }

    fn list(items: &[&str]) -> Value {
        Value::List(items.iter().map(|item| (*item).to_owned()).collect())
    }

    fn entries(pairs: Vec<(&str, Value)>) -> FrontMatter {
        FrontMatter {
            entries: pairs
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        }
    }

    /// Parses `body` as the front matter between `---` lines, and returns the error.
    fn error_in(body: &str) -> Error {
        parse(&format!("---\n{body}---\n# Title\n")).unwrap_err()
    }

    fn at(line: usize, problem: Problem) -> Error {
        Error { line, problem }
    }

    #[test]
    fn reads_no_front_matter_when_the_first_line_is_not_three_dashes() {
        for text in [
            "",
            "# Title\n---\nname: x\n---\n",
            "--- \nname: x\n---\n",
            "----\n",
        ] {
            assert_eq!(parse(text), Ok(None), "{text:?}");
        }
    }

    #[test]
    fn reads_a_rule_with_a_list_of_paths() {
        let rule =
            "---\npaths:\n  - \"**/*.rs\"\n\n  - \"Cargo.lock\"\n  - .cargo/**\n---\n\n# Rust\n";
        assert_eq!(
            parse(rule),
            Ok(Some(entries(vec![(
                "paths",
                list(&["**/*.rs", "Cargo.lock", ".cargo/**"])
            )])))
        );
    }

    #[test]
    fn reads_a_skill_with_scalars_and_a_map() {
        let skill = "---\r\n\
                     name: next-task\r\n\
                     description: Pick the next task (or the one given), and carry it through.\r\n\
                     argument-hint: \"[a description, \\\"backlog: <item>\\\", or #42]\"\r\n\
                     disable-model-invocation: true\r\n\
                     license: MIT\r\n\
                     metadata:\r\n\
                     \x20 author: \"Joseph Abbott III\"\r\n\
                     \x20 version: \"1.0.0\"\r\n\
                     ---\r\n";
        let parsed = parse(skill).unwrap().unwrap();
        assert_eq!(
            parsed,
            entries(vec![
                ("name", text("next-task")),
                (
                    "description",
                    text("Pick the next task (or the one given), and carry it through.")
                ),
                (
                    "argument-hint",
                    text("[a description, \"backlog: <item>\", or #42]")
                ),
                ("disable-model-invocation", text("true")),
                ("license", text("MIT")),
                (
                    "metadata",
                    Value::Map(vec![
                        ("author".to_owned(), "Joseph Abbott III".to_owned()),
                        ("version".to_owned(), "1.0.0".to_owned()),
                    ])
                ),
            ])
        );
        assert_eq!(parsed.get("license"), Some(&text("MIT")));
        assert_eq!(parsed.get("paths"), None);
    }

    #[test]
    fn reads_flow_lists_quotes_and_escapes() {
        let body = "---\n\
                    paths: [\"**/*.rs\", 'it''s', plain item , \"a,b\"]\n\
                    none: []\n\
                    single: 'say \"hi\"'\n\
                    double: \"back\\\\slash \\\"quote\\\" \\/ tab\\tline\\n\"\n\
                    colon: a:b and c# d\n\
                    unicode: café\n\
                    ---\n";
        assert_eq!(
            parse(body),
            Ok(Some(entries(vec![
                ("paths", list(&["**/*.rs", "it's", "plain item", "a,b"])),
                ("none", list(&[])),
                ("single", text("say \"hi\"")),
                ("double", text("back\\slash \"quote\" / tab\tline\n")),
                ("colon", text("a:b and c# d")),
                ("unicode", text("café")),
            ])))
        );
        assert_eq!(parse("---\n---\n"), Ok(Some(entries(vec![]))));
    }

    #[test]
    fn refuses_front_matter_that_never_closes() {
        assert_eq!(parse("---\nname: x\n"), Err(at(1, Problem::Unclosed)));
        assert_eq!(parse("---\n"), Err(at(1, Problem::Unclosed)));
    }

    #[test]
    fn refuses_a_tab_in_the_indentation() {
        assert_eq!(error_in("paths:\n\t- a\n"), at(3, Problem::Tab));
        assert_eq!(error_in("paths:\n  \t- a\n"), at(3, Problem::Tab));
    }

    #[test]
    fn refuses_a_line_that_is_not_a_key() {
        for body in [
            "name\n",
            "a:b\n",
            ": value\n",
            "\"name\": x\n",
            "na me: x\n",
            "café: x\n",
            "? name\n",
        ] {
            assert_eq!(error_in(body), at(2, Problem::NotAKey), "{body:?}");
        }
        assert_eq!(error_in("metadata:\n  author\n"), at(3, Problem::NotAKey));
    }

    #[test]
    fn refuses_a_key_given_twice() {
        assert_eq!(
            error_in("name: a\nlicense: MIT\nname: b\n"),
            at(4, Problem::DuplicateKey("name".to_owned()))
        );
        assert_eq!(
            error_in("paths:\n  - a\npaths: [b]\n"),
            at(4, Problem::DuplicateKey("paths".to_owned()))
        );
        assert_eq!(
            error_in("metadata:\n  a: \"1\"\n  a: \"2\"\n"),
            at(4, Problem::DuplicateKey("a".to_owned()))
        );
    }

    #[test]
    fn refuses_a_key_with_no_value() {
        assert_eq!(
            error_in("paths:\nname: x\n"),
            at(2, Problem::MissingValue("paths".to_owned()))
        );
        assert_eq!(
            error_in("name: x\npaths:\n\n"),
            at(3, Problem::MissingValue("paths".to_owned()))
        );
    }

    #[test]
    fn refuses_indentation_outside_a_block_or_that_changes_within_one() {
        let cases = [
            ("  name: x\n", 2),
            ("name: x\n  more text\n", 3),
            ("paths:\n  - a\n    - b\n", 4),
            ("paths:\n  - a\n  b: c\n", 4),
            ("metadata:\n  a: b\n    c: d\n", 4),
        ];
        for (body, line) in cases {
            assert_eq!(error_in(body), at(line, Problem::Indentation), "{body:?}");
        }
    }

    #[test]
    fn refuses_yaml_outside_the_subset() {
        let cases = [
            ("# A comment\n", "a comment"),
            ("paths:\n  # A comment\n", "a comment"),
            ("name: x # A comment\n", "a comment"),
            ("name: #x\n", "a comment"),
            ("description: |\n", "a block scalar"),
            ("description: >-\n", "a block scalar"),
            ("name: &anchor x\n", "an anchor, alias, or tag"),
            ("name: *anchor\n", "an anchor, alias, or tag"),
            ("name: !!str x\n", "an anchor, alias, or tag"),
            ("name: @x\n", "a value starting with a reserved character"),
            ("name: `x`\n", "a value starting with a reserved character"),
            ("name: %x\n", "a value starting with a reserved character"),
            ("metadata: {a: b}\n", "a flow collection in this place"),
            ("name: ]\n", "a flow collection in this place"),
            ("name: ,x\n", "a flow collection in this place"),
            ("paths:\n  - [a]\n", "a flow collection in this place"),
            ("paths: [a, [b]]\n", "a flow collection in this place"),
            ("paths: [a, {b: c}]\n", "a flow collection in this place"),
            ("metadata:\n  a: [b]\n", "a flow collection in this place"),
            ("paths: [a, b\n", "a flow list that doesn't end its line"),
            (
                "paths: [a] # list\n",
                "a flow list that doesn't end its line",
            ),
            ("name: - x\n", "a nested block or a complex key"),
            ("name: -\n", "a nested block or a complex key"),
            ("paths:\n  - ? a\n", "a nested block or a complex key"),
            ("paths:\n  - - a\n", "a nested block or a complex key"),
            ("name: a: b\n", "a nested map"),
            ("name: a:\n", "a nested map"),
            ("paths:\n  - a: b\n", "a nested map"),
            ("paths:\n  -\n", "an empty value"),
            ("paths: [a, ]\n", "an empty value"),
            ("paths: [, a]\n", "an empty value"),
            ("metadata:\n  a:\n", "a block nested in a map"),
        ];
        for (body, construct) in cases {
            let line = body.lines().count() + 1;
            assert_eq!(
                error_in(body),
                at(line, Problem::Unsupported(construct)),
                "{body:?}"
            );
        }
    }

    #[test]
    fn refuses_quotes_that_do_not_close_or_escapes_it_does_not_decode() {
        let cases = [
            ("name: \"abc\n", Problem::UnclosedQuote),
            ("name: 'abc\n", Problem::UnclosedQuote),
            ("name: 'it''\n", Problem::UnclosedQuote),
            ("name: \"abc\\\n", Problem::UnclosedQuote),
            ("paths: [\"a]\n", Problem::UnclosedQuote),
            ("name: \"\\u0041\"\n", Problem::BadEscape('u')),
            ("name: \"\\'\"\n", Problem::BadEscape('\'')),
            ("name: \"a\" b\n", Problem::AfterQuote),
            ("name: 'a'b\n", Problem::AfterQuote),
            ("paths: [\"a\" b]\n", Problem::AfterQuote),
            ("paths:\n  - \"a\" b\n", Problem::AfterQuote),
        ];
        for (body, problem) in cases {
            let line = body.lines().count() + 1;
            assert_eq!(error_in(body), at(line, problem), "{body:?}");
        }
    }

    #[test]
    fn describes_each_problem() {
        let cases = [
            (
                Problem::Unclosed,
                "the front matter has no closing `---` line",
            ),
            (
                Problem::Tab,
                "a tab in the indentation; YAML indents with spaces",
            ),
            (
                Problem::NotAKey,
                "expected `key: value` or `key:`, with a key of ASCII letters, digits, `-`, and `_`",
            ),
            (
                Problem::DuplicateKey("name".to_owned()),
                "the key `name` appears twice",
            ),
            (
                Problem::MissingValue("paths".to_owned()),
                "`paths:` has no value on its line and no indented lines under it",
            ),
            (
                Problem::Indentation,
                "only the items of a list or a map under a `key:` are indented, each by the same \
                 amount",
            ),
            (
                Problem::Unsupported("a comment"),
                "a comment is outside the YAML subset that the front matter reader accepts",
            ),
            (
                Problem::UnclosedQuote,
                "a quoted string doesn't close on its line",
            ),
            (
                Problem::BadEscape('u'),
                "the escape `\\u` isn't one of the five the reader decodes: `\\\\`, `\\\"`, `\\/`, \
                 `\\n`, and `\\t`",
            ),
            (Problem::AfterQuote, "text follows the closing quote"),
        ];
        for (problem, message) in cases {
            assert_eq!(problem.to_string(), message);
        }
        assert_eq!(
            at(3, Problem::Tab).to_string(),
            "line 3: a tab in the indentation; YAML indents with spaces"
        );
    }
}
