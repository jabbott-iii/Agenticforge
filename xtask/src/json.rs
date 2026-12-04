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

//! A reader for JSON, as RFC 8259 defines it, for the output of `cargo metadata`.
//!
//! This reader came before `cargo xtask deps`, which needs it, could check a crate. Task M1.9
//! adopted the maintainer's `cargobay-codec` for JSON (ADR-0016), and task M4.1 builds the reader
//! and writer that the `agenticforge` package uses around it; `xtask` can switch to it then, so
//! the repository has one.
//!
//! The reader accepts exactly RFC 8259's grammar and nothing more: no byte order mark, no
//! comments, and no trailing commas. It also rejects what the RFC leaves unpredictable: a name
//! repeated in one object, and an escaped surrogate (half of a UTF-16 pair) without its other
//! half. Numbers stay as the text the input wrote, because `deps` reads none.

use std::collections::BTreeMap;
use std::fmt;
use std::iter::Peekable;
use std::str::CharIndices;

/// The deepest nesting of arrays and objects that [`parse`] accepts.
///
/// `cargo metadata` nests about six levels. The limit keeps a deeply nested input from using up
/// the stack, because the reader recurses once for each level.
pub(crate) const MAX_DEPTH: usize = 128;

/// A JSON value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    /// A number, as the text the input wrote, such as `-1.5e3`.
    Number(String),
    String(String),
    Array(Vec<Value>),
    /// An object's members by name. Each name is unique, because [`parse`] rejects a repeated one.
    Object(BTreeMap<String, Value>),
}

impl Value {
    /// Returns the member called `name`, or `None` if this isn't an object or has no such member.
    pub(crate) fn get(&self, name: &str) -> Option<&Value> {
        match self {
            Value::Object(members) => members.get(name),
            _ => None,
        }
    }

    /// Returns the text of a string, or `None` for any other value.
    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(text) => Some(text),
            _ => None,
        }
    }

    /// Returns the elements of an array, or `None` for any other value.
    pub(crate) fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(elements) => Some(elements),
            _ => None,
        }
    }
}

/// Why [`parse`] rejected its input, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Error {
    /// The byte offset in the input where the problem starts.
    pub(crate) offset: usize,
    pub(crate) kind: ErrorKind,
}

/// The ways JSON text can be invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ErrorKind {
    /// The input ended inside a value, or held no value at all.
    UnexpectedEnd,
    /// A character that can't start or continue a value here.
    UnexpectedCharacter(char),
    /// A control character, U+0000 to U+001F, written unescaped in a string.
    ControlCharacter,
    /// A backslash followed by something other than RFC 8259's escapes.
    InvalidEscape,
    /// A `\u` escape of a surrogate without its other half.
    UnpairedSurrogate,
    /// A number outside RFC 8259's grammar, such as `01`, `1.`, or `-`.
    InvalidNumber,
    /// Arrays and objects nested deeper than [`MAX_DEPTH`].
    TooDeep,
    /// A name that appears twice in one object.
    DuplicateName(String),
    /// Text after the value, other than whitespace.
    TrailingCharacters,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let offset = self.offset;
        match &self.kind {
            ErrorKind::UnexpectedEnd => write!(f, "the JSON ends early, at byte {offset}"),
            ErrorKind::UnexpectedCharacter(c) => {
                write!(f, "unexpected {c:?} in the JSON at byte {offset}")
            }
            ErrorKind::ControlCharacter => {
                write!(
                    f,
                    "unescaped control character in a JSON string at byte {offset}"
                )
            }
            ErrorKind::InvalidEscape => write!(f, "invalid JSON escape at byte {offset}"),
            ErrorKind::UnpairedSurrogate => {
                write!(
                    f,
                    "unpaired UTF-16 surrogate in a JSON string at byte {offset}"
                )
            }
            ErrorKind::InvalidNumber => write!(f, "invalid JSON number at byte {offset}"),
            ErrorKind::TooDeep => write!(
                f,
                "JSON nested deeper than {MAX_DEPTH} levels at byte {offset}"
            ),
            ErrorKind::DuplicateName(name) => {
                write!(f, "the JSON object name {name:?} repeats at byte {offset}")
            }
            ErrorKind::TrailingCharacters => {
                write!(f, "unexpected text after the JSON value at byte {offset}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Parses `text` as one JSON value, with optional whitespace around it.
///
/// # Errors
///
/// Returns an [`Error`] at the first place where `text` leaves RFC 8259's grammar, repeats a name
/// in an object, escapes an unpaired surrogate, or nests deeper than [`MAX_DEPTH`].
pub(crate) fn parse(text: &str) -> Result<Value, Error> {
    let mut parser = Parser {
        chars: text.char_indices().peekable(),
        len: text.len(),
    };
    let value = parser.value(0)?;
    parser.skip_whitespace();
    match parser.peek() {
        None => Ok(value),
        Some(_) => Err(parser.error(ErrorKind::TrailingCharacters)),
    }
}

struct Parser<'a> {
    chars: Peekable<CharIndices<'a>>,
    /// The input's length in bytes, the offset reported at its end.
    len: usize,
}

impl Parser<'_> {
    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }

    /// The byte offset of the next character, or the input's length at its end.
    fn offset(&mut self) -> usize {
        self.chars.peek().map_or(self.len, |&(offset, _)| offset)
    }

    fn error(&mut self, kind: ErrorKind) -> Error {
        Error {
            offset: self.offset(),
            kind,
        }
    }

    /// The error for the next character, which doesn't fit the grammar here.
    fn unexpected(&mut self) -> Error {
        match self.peek() {
            Some(c) => self.error(ErrorKind::UnexpectedCharacter(c)),
            None => self.error(ErrorKind::UnexpectedEnd),
        }
    }

    /// Consumes the next character if it is `expected`.
    fn eat(&mut self, expected: char) -> bool {
        self.chars.next_if(|&(_, c)| c == expected).is_some()
    }

    fn expect(&mut self, expected: char) -> Result<(), Error> {
        if self.eat(expected) {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    /// Skips RFC 8259's whitespace: space, tab, line feed, and carriage return, and nothing else.
    fn skip_whitespace(&mut self) {
        while self
            .chars
            .next_if(|&(_, c)| matches!(c, ' ' | '\t' | '\n' | '\r'))
            .is_some()
        {}
    }

    /// Parses one value, inside `depth` arrays and objects.
    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        self.skip_whitespace();
        match self.peek() {
            Some('{') => self.object(depth),
            Some('[') => self.array(depth),
            Some('"') => self.string().map(Value::String),
            Some('t') => self.literal("true", Value::Bool(true)),
            Some('f') => self.literal("false", Value::Bool(false)),
            Some('n') => self.literal("null", Value::Null),
            Some('-' | '0'..='9') => self.number(),
            _ => Err(self.unexpected()),
        }
    }

    /// Returns the depth inside a new array or object, or an error past [`MAX_DEPTH`].
    fn enter(&mut self, depth: usize) -> Result<usize, Error> {
        if depth < MAX_DEPTH {
            Ok(depth + 1)
        } else {
            Err(self.error(ErrorKind::TooDeep))
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, Error> {
        let inner = self.enter(depth)?;
        self.expect('{')?;
        let mut members = BTreeMap::new();
        self.skip_whitespace();
        if self.eat('}') {
            return Ok(Value::Object(members));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some('"') {
                return Err(self.unexpected());
            }
            let name_offset = self.offset();
            let name = self.string()?;
            if members.contains_key(&name) {
                return Err(Error {
                    offset: name_offset,
                    kind: ErrorKind::DuplicateName(name),
                });
            }
            self.skip_whitespace();
            self.expect(':')?;
            let value = self.value(inner)?;
            members.insert(name, value);
            self.skip_whitespace();
            if self.eat('}') {
                return Ok(Value::Object(members));
            }
            self.expect(',')?;
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, Error> {
        let inner = self.enter(depth)?;
        self.expect('[')?;
        let mut elements = Vec::new();
        self.skip_whitespace();
        if self.eat(']') {
            return Ok(Value::Array(elements));
        }
        loop {
            elements.push(self.value(inner)?);
            self.skip_whitespace();
            if self.eat(']') {
                return Ok(Value::Array(elements));
            }
            self.expect(',')?;
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> Result<Value, Error> {
        for expected in word.chars() {
            self.expect(expected)?;
        }
        Ok(value)
    }

    /// Parses a number: `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`.
    fn number(&mut self) -> Result<Value, Error> {
        let start = self.offset();
        let invalid = Error {
            offset: start,
            kind: ErrorKind::InvalidNumber,
        };
        let mut text = String::new();
        if self.eat('-') {
            text.push('-');
        }
        if self.eat('0') {
            // RFC 8259 allows no leading zeros, so a zero is the whole integer part.
            text.push('0');
            if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                return Err(invalid);
            }
        } else if self.push_digits(&mut text) == 0 {
            return Err(invalid);
        }
        if self.eat('.') {
            text.push('.');
            if self.push_digits(&mut text) == 0 {
                return Err(invalid);
            }
        }
        if let Some((_, e)) = self.chars.next_if(|&(_, c)| c == 'e' || c == 'E') {
            text.push(e);
            if let Some((_, sign)) = self.chars.next_if(|&(_, c)| c == '+' || c == '-') {
                text.push(sign);
            }
            if self.push_digits(&mut text) == 0 {
                return Err(invalid);
            }
        }
        Ok(Value::Number(text))
    }

    /// Moves the ASCII digits at the front of the input to `text`, and returns how many it moved.
    fn push_digits(&mut self, text: &mut String) -> usize {
        let mut count = 0;
        while let Some((_, digit)) = self.chars.next_if(|&(_, c)| c.is_ascii_digit()) {
            text.push(digit);
            count += 1;
        }
        count
    }

    fn string(&mut self) -> Result<String, Error> {
        self.expect('"')?;
        let mut text = String::new();
        loop {
            match self.peek() {
                None => return Err(self.error(ErrorKind::UnexpectedEnd)),
                Some('"') => {
                    self.chars.next();
                    return Ok(text);
                }
                Some('\\') => text.push(self.escape()?),
                Some(c) if c < '\u{20}' => return Err(self.error(ErrorKind::ControlCharacter)),
                Some(c) => {
                    self.chars.next();
                    text.push(c);
                }
            }
        }
    }

    /// Parses one escape, from its backslash, and returns the character it stands for.
    fn escape(&mut self) -> Result<char, Error> {
        let start = self.offset();
        let at_start = |kind| Error {
            offset: start,
            kind,
        };
        self.expect('\\')?;
        let Some((_, letter)) = self.chars.next() else {
            return Err(self.error(ErrorKind::UnexpectedEnd));
        };
        let simple = match letter {
            '"' => '"',
            '\\' => '\\',
            '/' => '/',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let first = self.hex4(start)?;
                let decoded = if (0xD800..=0xDBFF).contains(&first) {
                    // A high surrogate counts only when a `\u` escape of a low surrogate follows.
                    if !(self.eat('\\') && self.eat('u')) {
                        return Err(at_start(ErrorKind::UnpairedSurrogate));
                    }
                    let second = self.hex4(start)?;
                    char::decode_utf16([first, second]).next()
                } else {
                    char::decode_utf16([first]).next()
                };
                return match decoded {
                    Some(Ok(c)) => Ok(c),
                    _ => Err(at_start(ErrorKind::UnpairedSurrogate)),
                };
            }
            _ => return Err(at_start(ErrorKind::InvalidEscape)),
        };
        Ok(simple)
    }

    /// Reads the four hexadecimal digits of a `\u` escape that starts at byte `escape_start`.
    fn hex4(&mut self, escape_start: usize) -> Result<u16, Error> {
        let mut unit = 0_u16;
        for _ in 0..4 {
            let Some((_, c)) = self.chars.next() else {
                return Err(self.error(ErrorKind::UnexpectedEnd));
            };
            let Some(digit) = c.to_digit(16).and_then(|d| u16::try_from(d).ok()) else {
                return Err(Error {
                    offset: escape_start,
                    kind: ErrorKind::InvalidEscape,
                });
            };
            // Before the last digit, `unit` is at most 0xFFF, so the result fits in 16 bits.
            unit = unit * 16 + digit;
        }
        Ok(unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(members: &[(&str, Value)]) -> Value {
        Value::Object(
            members
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.clone()))
                .collect(),
        )
    }

    fn string(text: &str) -> Value {
        Value::String(text.to_owned())
    }

    fn number(text: &str) -> Value {
        Value::Number(text.to_owned())
    }

    fn error(offset: usize, kind: ErrorKind) -> Result<Value, Error> {
        Err(Error { offset, kind })
    }

    #[test]
    fn reads_each_kind_of_value() {
        assert_eq!(parse("null"), Ok(Value::Null));
        assert_eq!(parse("true"), Ok(Value::Bool(true)));
        assert_eq!(parse("false"), Ok(Value::Bool(false)));
        assert_eq!(parse("\"text\""), Ok(string("text")));
        assert_eq!(parse("[]"), Ok(Value::Array(vec![])));
        assert_eq!(parse("{}"), Ok(object(&[])));
    }

    #[test]
    fn reads_nested_arrays_and_objects() {
        assert_eq!(
            parse(r#"{"a": [1, {"b": null}], "c": "d"}"#),
            Ok(object(&[
                (
                    "a",
                    Value::Array(vec![number("1"), object(&[("b", Value::Null)])])
                ),
                ("c", string("d")),
            ]))
        );
    }

    #[test]
    fn skips_the_four_whitespace_characters_and_no_others() {
        assert_eq!(
            parse(" \t\r\n[ 1 ,\n2 ] \n"),
            Ok(Value::Array(vec![number("1"), number("2")]))
        );
        assert_eq!(
            parse("\u{c}1"),
            error(0, ErrorKind::UnexpectedCharacter('\u{c}'))
        );
        assert_eq!(
            parse("\u{a0}1"),
            error(0, ErrorKind::UnexpectedCharacter('\u{a0}'))
        );
    }

    #[test]
    fn keeps_numbers_as_written() {
        for text in [
            "0", "-0", "7", "-12", "0.5", "10.25", "1e3", "1E+3", "-2.5e-10",
        ] {
            assert_eq!(parse(text), Ok(number(text)), "{text}");
        }
    }

    #[test]
    fn rejects_numbers_outside_the_grammar() {
        for text in ["-", "01", "-01", "1.", "1.e3", "1e", "1e+", "-a"] {
            assert_eq!(parse(text), error(0, ErrorKind::InvalidNumber), "{text}");
        }
        assert_eq!(parse("+1"), error(0, ErrorKind::UnexpectedCharacter('+')));
        assert_eq!(parse(".5"), error(0, ErrorKind::UnexpectedCharacter('.')));
        assert_eq!(parse("NaN"), error(0, ErrorKind::UnexpectedCharacter('N')));
        assert_eq!(parse("[1, 02]"), error(4, ErrorKind::InvalidNumber));
    }

    #[test]
    fn decodes_every_escape() {
        assert_eq!(
            parse(r#""\" \\ \/ \b \f \n \r \t A é 𝄞""#),
            Ok(string("\" \\ / \u{8} \u{c} \n \r \t A é \u{1D11E}"))
        );
    }

    #[test]
    fn keeps_unescaped_non_ascii_text() {
        assert_eq!(parse("\"é 𝄞 \u{2028}\""), Ok(string("é 𝄞 \u{2028}")));
    }

    #[test]
    fn rejects_invalid_escapes() {
        assert_eq!(parse(r#""a\x""#), error(2, ErrorKind::InvalidEscape));
        assert_eq!(parse(r#""\u12G4""#), error(1, ErrorKind::InvalidEscape));
        assert_eq!(parse(r#""\'""#), error(1, ErrorKind::InvalidEscape));
    }

    #[test]
    fn rejects_unpaired_surrogates() {
        assert_eq!(parse(r#""\uD834""#), error(1, ErrorKind::UnpairedSurrogate));
        assert_eq!(
            parse(r#""\uD834x""#),
            error(1, ErrorKind::UnpairedSurrogate)
        );
        assert_eq!(
            parse(r#""\uD834A""#),
            error(1, ErrorKind::UnpairedSurrogate)
        );
        assert_eq!(parse(r#""\uDD1E""#), error(1, ErrorKind::UnpairedSurrogate));
    }

    #[test]
    fn rejects_control_characters_in_strings() {
        assert_eq!(parse("\"a\nb\""), error(2, ErrorKind::ControlCharacter));
        assert_eq!(parse("\"\u{0}\""), error(1, ErrorKind::ControlCharacter));
        assert_eq!(parse("\"\u{1f}\""), error(1, ErrorKind::ControlCharacter));
    }

    #[test]
    fn rejects_truncated_input() {
        for (text, offset) in [
            ("", 0),
            ("[", 1),
            ("[1,", 3),
            ("{\"a\"", 4),
            ("{\"a\":", 5),
            ("\"abc", 4),
            ("\"\\", 2),
            ("\"\\u12", 5),
            ("tru", 3),
        ] {
            assert_eq!(
                parse(text),
                error(offset, ErrorKind::UnexpectedEnd),
                "{text}"
            );
        }
    }

    #[test]
    fn rejects_forms_that_rfc_8259_does_not_allow() {
        assert_eq!(parse("[1,]"), error(3, ErrorKind::UnexpectedCharacter(']')));
        assert_eq!(
            parse("{\"a\":1,}"),
            error(7, ErrorKind::UnexpectedCharacter('}'))
        );
        assert_eq!(
            parse("{a:1}"),
            error(1, ErrorKind::UnexpectedCharacter('a'))
        );
        assert_eq!(
            parse("['a']"),
            error(1, ErrorKind::UnexpectedCharacter('\''))
        );
        assert_eq!(parse("True"), error(0, ErrorKind::UnexpectedCharacter('T')));
        assert_eq!(parse("nul1"), error(3, ErrorKind::UnexpectedCharacter('1')));
        assert_eq!(
            parse("[1 2]"),
            error(3, ErrorKind::UnexpectedCharacter('2'))
        );
        assert_eq!(
            parse("{\"a\" 1}"),
            error(5, ErrorKind::UnexpectedCharacter('1'))
        );
        assert_eq!(
            parse("\u{feff}{}"),
            error(0, ErrorKind::UnexpectedCharacter('\u{feff}'))
        );
        assert_eq!(
            parse("// x\n1"),
            error(0, ErrorKind::UnexpectedCharacter('/'))
        );
    }

    #[test]
    fn rejects_text_after_the_value() {
        assert_eq!(parse("{} {}"), error(3, ErrorKind::TrailingCharacters));
        assert_eq!(parse("1 x"), error(2, ErrorKind::TrailingCharacters));
    }

    #[test]
    fn rejects_a_repeated_name() {
        assert_eq!(
            parse(r#"{"a": 1, "b": 2, "a": 3}"#),
            error(17, ErrorKind::DuplicateName("a".to_owned()))
        );
    }

    #[test]
    fn allows_the_same_name_in_different_objects() {
        assert_eq!(
            parse(r#"[{"a": 1}, {"a": 2}]"#),
            Ok(Value::Array(vec![
                object(&[("a", number("1"))]),
                object(&[("a", number("2"))]),
            ]))
        );
    }

    #[test]
    fn accepts_nesting_up_to_the_limit() {
        let text = format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        let mut expected = Value::Array(vec![]);
        for _ in 1..MAX_DEPTH {
            expected = Value::Array(vec![expected]);
        }
        assert_eq!(parse(&text), Ok(expected));
    }

    #[test]
    fn rejects_nesting_one_past_the_limit() {
        let arrays = format!("{}{}", "[".repeat(MAX_DEPTH + 1), "]".repeat(MAX_DEPTH + 1));
        assert_eq!(parse(&arrays), error(MAX_DEPTH, ErrorKind::TooDeep));
        let objects = format!(
            "{}{{}}{}",
            "{\"a\":".repeat(MAX_DEPTH),
            "}".repeat(MAX_DEPTH)
        );
        assert_eq!(parse(&objects), error(5 * MAX_DEPTH, ErrorKind::TooDeep));
    }

    #[test]
    fn reports_byte_offsets_after_multibyte_characters() {
        // "é" is two bytes in UTF-8, so the stray `x` is at byte 6, not character 5.
        assert_eq!(
            parse("[\"é\" x]"),
            error(6, ErrorKind::UnexpectedCharacter('x'))
        );
    }

    #[test]
    fn get_as_str_and_as_array_return_none_for_other_values() {
        let value = parse(r#"{"s": "t", "a": [true]}"#).unwrap();
        assert_eq!(value.get("s").and_then(Value::as_str), Some("t"));
        assert_eq!(
            value.get("a").and_then(Value::as_array),
            Some(&[Value::Bool(true)][..])
        );
        assert_eq!(value.get("missing"), None);
        assert_eq!(value.get("s").and_then(Value::as_array), None);
        assert_eq!(value.get("a").and_then(Value::as_str), None);
        assert_eq!(Value::Null.get("s"), None);
    }

    #[test]
    fn describes_each_error() {
        let cases = [
            (ErrorKind::UnexpectedEnd, "the JSON ends early, at byte 3"),
            (
                ErrorKind::UnexpectedCharacter('x'),
                "unexpected 'x' in the JSON at byte 3",
            ),
            (
                ErrorKind::ControlCharacter,
                "unescaped control character in a JSON string at byte 3",
            ),
            (ErrorKind::InvalidEscape, "invalid JSON escape at byte 3"),
            (
                ErrorKind::UnpairedSurrogate,
                "unpaired UTF-16 surrogate in a JSON string at byte 3",
            ),
            (ErrorKind::InvalidNumber, "invalid JSON number at byte 3"),
            (
                ErrorKind::TooDeep,
                "JSON nested deeper than 128 levels at byte 3",
            ),
            (
                ErrorKind::DuplicateName("a".to_owned()),
                "the JSON object name \"a\" repeats at byte 3",
            ),
            (
                ErrorKind::TrailingCharacters,
                "unexpected text after the JSON value at byte 3",
            ),
        ];
        for (kind, message) in cases {
            assert_eq!(Error { offset: 3, kind }.to_string(), message);
        }
    }
}
