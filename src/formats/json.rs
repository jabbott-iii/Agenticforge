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

//! JSON as RFC 8259 defines it, for client configuration files and MCP messages.
//!
//! [`parse`] reads the whole of RFC 8259 and nothing more, through `cargobay-codec`, and refuses
//! three things the codec accepts or the RFC leaves open, so that Agenticforge never rewrites a
//! file it would change by accident:
//!
//! - **A byte order mark.** RFC 8259 says a writer must not add one. The codec skips it, but
//!   [`to_string_pretty`] wouldn't write it back.
//! - **Comments**, as in JSONC. Rewriting the file would lose them.
//! - **A key repeated in one object.** RFC 8259 calls the result unpredictable: some programs
//!   keep the first value, others the last.
//!
//! An object keeps its members in the order the text gives them. A number is a 64-bit integer,
//! or the nearest `f64` when it has a fraction or an exponent or doesn't fit 64 bits, so writing a
//! value back keeps each number's value but not always its spelling: `1e3` is written `1000.0`.
//!
//! ```
//! use agenticforge::formats::json::{self, Value};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let value = json::parse(br#"{"mcpServers": {"docs": {"command": "docs-server"}}}"#)?;
//! let command = value.get("mcpServers").and_then(|servers| servers.get("docs"));
//! assert_eq!(
//!     command.and_then(|docs| docs.get("command")).and_then(Value::as_str),
//!     Some("docs-server")
//! );
//! assert_eq!(
//!     json::to_string_pretty(&value),
//!     "{\n  \"mcpServers\": {\n    \"docs\": {\n      \"command\": \"docs-server\"\n    }\n  }\n}\n"
//! );
//! # Ok(())
//! # }
//! ```

use std::collections::HashSet;
use std::fmt;

use cargobay_codec::CodecError;
use cargobay_codec::json::{self as codec, Dialect, ErrorKind};
pub use cargobay_codec::json::{Number, Value};

use super::{MAX_DEPTH, MAX_INPUT_BYTES, Position};

/// The UTF-8 encoding of U+FEFF, the byte order mark.
const BYTE_ORDER_MARK: &[u8] = "\u{feff}".as_bytes();

/// Reads `bytes` as one JSON value.
///
/// # Errors
///
/// - [`Error::ByteOrderMark`] when `bytes` starts with one, checked first.
/// - [`Error::TooLarge`] when `bytes` is longer than [`MAX_INPUT_BYTES`], checked before anything
///   is parsed.
/// - [`Error::NotUtf8`] at the first byte that isn't UTF-8.
/// - [`Error::Comment`] at the first comment.
/// - [`Error::TooDeep`] where arrays and objects nest deeper than [`MAX_DEPTH`].
/// - [`Error::Malformed`] for anything else that isn't JSON, or a number longer than 1,024 bytes.
/// - [`Error::RepeatedKey`] for the first key, in the order of the text, that an object has
///   twice.
pub fn parse(bytes: &[u8]) -> Result<Value, Error> {
    if bytes.starts_with(BYTE_ORDER_MARK) {
        return Err(Error::ByteOrderMark);
    }
    let value =
        codec::parse_bytes(bytes, Dialect::Json, super::limits()).map_err(Error::from_codec)?;
    check_keys(&value)?;
    Ok(value)
}

/// Writes `value` with two spaces of indentation, `\n` line endings, and a line break at the
/// end.
///
/// An empty array or object stays on one line, as `[]` or `{}`. Text outside ASCII is written as
/// it is, and only `"`, `\`, and the control characters are escaped.
#[must_use]
pub fn to_string_pretty(value: &Value) -> String {
    let mut text = codec::to_string_pretty(value);
    text.push('\n');
    text
}

/// Writes `value` on one line, with no whitespace between tokens and no line break at the end.
///
/// This is the form of an MCP message on standard input and output, where a line break ends
/// the message. The text has none: a line feed or carriage return inside a string is escaped as
/// `\n` or `\r`, like every other control character, and only `"`, `\`, and the control
/// characters are escaped.
#[must_use]
pub fn to_string_compact(value: &Value) -> String {
    codec::to_string_compact(value)
}

/// Refuses the first key, in the order of the text, that an object in `value` has twice.
///
/// It recurses once for each level, which [`MAX_DEPTH`] bounds for a parsed value.
fn check_keys(value: &Value) -> Result<(), Error> {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(()),
        Value::Array(items) => items.iter().try_for_each(check_keys),
        Value::Object(members) => {
            let mut keys = HashSet::with_capacity(members.len());
            for (key, member) in members {
                if !keys.insert(key.as_str()) {
                    return Err(Error::RepeatedKey(key.clone()));
                }
                check_keys(member)?;
            }
            Ok(())
        }
    }
}

/// Why [`parse`] refused its input.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The text starts with a byte order mark, which RFC 8259 doesn't let a writer add.
    ByteOrderMark,
    /// The text is longer than [`MAX_INPUT_BYTES`].
    TooLarge {
        /// The text's length in bytes.
        length: usize,
    },
    /// The text isn't UTF-8 from here on.
    NotUtf8(Position),
    /// A comment, which JSON doesn't have, and which rewriting the file would lose.
    Comment(Position),
    /// Arrays and objects nest deeper than [`MAX_DEPTH`] here.
    TooDeep(Position),
    /// The text isn't JSON here.
    Malformed {
        /// Where.
        at: Position,
        /// What is wrong, as the codec describes it.
        problem: String,
    },
    /// An object has this key twice.
    RepeatedKey(String),
}

impl Error {
    /// The error for what the codec refused. The codec's error becomes text here, so that no
    /// type of the codec appears in Agenticforge's own API.
    fn from_codec(error: CodecError) -> Self {
        let CodecError::Json {
            line, column, kind, ..
        } = error
        else {
            // `codec::parse_bytes` returns only `CodecError::Json`. Any other variant is shown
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
            ErrorKind::CommentNotAllowed => Self::Comment(at),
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
            Self::ByteOrderMark => f.write_str(
                "the JSON starts with a byte order mark, which JSON doesn't allow; save the file \
                 as UTF-8 without one",
            ),
            Self::TooLarge { length } => write!(
                f,
                "the JSON is {length} bytes, more than the {MAX_INPUT_BYTES} bytes Agenticforge \
                 reads"
            ),
            Self::NotUtf8(at) => write!(f, "the JSON isn't UTF-8 at {at}"),
            Self::Comment(at) => write!(
                f,
                "the JSON has a comment at {at}; remove the comments, which rewriting the file \
                 would lose"
            ),
            Self::TooDeep(at) => write!(
                f,
                "arrays and objects nest more than {MAX_DEPTH} levels deep at {at}"
            ),
            Self::Malformed { at, problem } => {
                write!(f, "the JSON is malformed at {at}: {problem}")
            }
            Self::RepeatedKey(key) => write!(
                f,
                "an object has the key {key:?} twice, and programs differ on which value they \
                 use; remove one"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_rng::TestRng;

    fn at(line: usize, column: usize) -> Position {
        Position { line, column }
    }

    fn object(members: &[(&str, Value)]) -> Value {
        Value::Object(
            members
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect(),
        )
    }

    /// Asserts that `text` is malformed at `line` and `column`. The problem's wording is the
    /// codec's, so only its position is checked.
    #[track_caller]
    fn assert_malformed(text: &str, line: usize, column: usize) {
        match parse(text.as_bytes()) {
            Err(Error::Malformed { at: found, .. }) => {
                assert_eq!(found, at(line, column), "{text:?}");
            }
            other => panic!("{text:?} gave {other:?}, not Error::Malformed"),
        }
    }

    #[test]
    fn reads_each_kind_of_value() {
        assert_eq!(parse(b"null"), Ok(Value::Null));
        assert_eq!(parse(b"true"), Ok(Value::Bool(true)));
        assert_eq!(parse(b"false"), Ok(Value::Bool(false)));
        assert_eq!(parse(b"-12"), Ok(Value::from(-12_i64)));
        assert_eq!(parse(b"18446744073709551615"), Ok(Value::from(u64::MAX)));
        assert_eq!(
            parse(b"2.5"),
            Ok(Value::Number(Number::from_f64(2.5).unwrap()))
        );
        assert_eq!(parse(b"\"text\""), Ok(Value::from("text")));
        assert_eq!(parse(b"[]"), Ok(Value::Array(vec![])));
        assert_eq!(parse(b"{}"), Ok(object(&[])));
    }

    #[test]
    fn keeps_members_in_the_order_of_the_text() {
        assert_eq!(
            parse(br#"{"b": [1, {"c": null}], "a": "d"}"#),
            Ok(object(&[
                (
                    "b",
                    Value::Array(vec![Value::from(1_i64), object(&[("c", Value::Null)])])
                ),
                ("a", Value::from("d")),
            ]))
        );
    }

    #[test]
    fn skips_the_four_whitespace_characters_and_no_others() {
        assert_eq!(
            parse(b" \t\r\n[ 1 ,\n2 ] \n"),
            Ok(Value::Array(vec![Value::from(1_i64), Value::from(2_i64)]))
        );
        assert_malformed("\u{c}1", 1, 1);
        assert_malformed("\u{a0}1", 1, 1);
    }

    #[test]
    fn decodes_every_escape() {
        assert_eq!(
            parse(br#""\" \\ \/ \b \f \n \r \t \u0041 \u00e9 \uD834\uDD1E""#),
            Ok(Value::from("\" \\ / \u{8} \u{c} \n \r \t A é \u{1D11E}"))
        );
        assert_eq!(
            parse("\"é 𝄞 \u{2028}\"".as_bytes()),
            Ok(Value::from("é 𝄞 \u{2028}"))
        );
    }

    #[test]
    fn rejects_numbers_outside_the_grammar() {
        // Each is reported where it goes wrong: at the missing digit, or at the number's start
        // when the whole number is wrong.
        for (text, column) in [
            ("-", 2),
            ("01", 1),
            ("-01", 1),
            ("1.", 3),
            ("1.e3", 3),
            ("1e", 3),
            ("1e+", 4),
            ("+1", 1),
            (".5", 1),
            ("NaN", 1),
            ("1e400", 1),
        ] {
            assert_malformed(text, 1, column);
        }
        assert_malformed("[1, 02]", 1, 5);
    }

    #[test]
    fn rejects_a_number_longer_than_1024_bytes() {
        // The nearest `f64` to the longest number, which `str::parse` rounds correctly.
        let longest = format!("0.{}", "1".repeat(1022));
        assert_eq!(longest.len(), 1024);
        assert_eq!(
            parse(longest.as_bytes()).map(|value| value.as_f64()),
            Ok(Some(longest.parse::<f64>().unwrap()))
        );
        assert_malformed(&format!("0.{}", "1".repeat(1023)), 1, 1);
    }

    #[test]
    fn rejects_invalid_escapes_and_unpaired_surrogates() {
        assert_malformed(r#""a\x""#, 1, 3);
        assert_malformed(r#""\u12G4""#, 1, 2);
        assert_malformed(r#""\'""#, 1, 2);
        assert_malformed(r#""\uD834""#, 1, 2);
        assert_malformed(r#""\uD834x""#, 1, 2);
        assert_malformed(r#""\uDD1E""#, 1, 2);
    }

    #[test]
    fn rejects_control_characters_in_strings() {
        assert_malformed("\"a\nb\"", 1, 3);
        assert_malformed("\"\u{0}\"", 1, 2);
        assert_malformed("\"\u{1f}\"", 1, 2);
    }

    #[test]
    fn rejects_truncated_input() {
        for (text, line, column) in [
            ("", 1, 1),
            ("[", 1, 2),
            ("[1,", 1, 4),
            ("{\"a\"", 1, 5),
            ("{\"a\":", 1, 6),
            ("{\n  \"a\": [\n", 3, 1),
            ("\"abc", 1, 1),
            ("\"\\", 1, 2),
            ("\"\\u12", 1, 2),
            ("tru", 1, 1),
        ] {
            assert_malformed(text, line, column);
        }
    }

    #[test]
    fn rejects_forms_that_rfc_8259_does_not_allow() {
        assert_malformed("[1,]", 1, 3);
        assert_malformed("{\"a\":1,}", 1, 7);
        assert_malformed("{a:1}", 1, 2);
        assert_malformed("['a']", 1, 2);
        assert_malformed("True", 1, 1);
        assert_malformed("[1 2]", 1, 4);
        assert_malformed("{\"a\" 1}", 1, 6);
        assert_malformed("{} {}", 1, 4);
        assert_malformed("1 x", 1, 3);
    }

    #[test]
    fn reports_columns_in_characters_after_multibyte_ones() {
        // "é" takes two bytes in UTF-8, so the stray `x` is the seventh byte but the sixth
        // character: column 6.
        assert_malformed("[\"é\" x]", 1, 6);
    }

    #[test]
    fn rejects_a_byte_order_mark() {
        assert_eq!(parse(b"\xEF\xBB\xBF{}"), Err(Error::ByteOrderMark));
        assert_eq!(parse(b"\xEF\xBB\xBF"), Err(Error::ByteOrderMark));
        // Anywhere else, U+FEFF is a character like any other: text in a string, and outside one
        // an error.
        assert_eq!(
            parse("\"\u{feff}\"".as_bytes()),
            Ok(Value::from("\u{feff}"))
        );
        assert_malformed(" \u{feff}{}", 1, 2);
    }

    #[test]
    fn rejects_comments_where_they_start() {
        assert_eq!(parse(b"// note\n{}"), Err(Error::Comment(at(1, 1))));
        assert_eq!(
            parse(b"{\n  \"a\": 1 /* note */\n}"),
            Err(Error::Comment(at(2, 10)))
        );
    }

    #[test]
    fn rejects_text_that_is_not_utf_8() {
        assert_eq!(parse(b"\"\xFF\""), Err(Error::NotUtf8(at(1, 2))));
        assert_eq!(parse(b"[1,\n\"\xC3\"]"), Err(Error::NotUtf8(at(2, 2))));
        // A surrogate encoded directly, as CESU-8 or Java's modified UTF-8 would.
        assert_eq!(parse(b"\"\xED\xA0\x80\""), Err(Error::NotUtf8(at(1, 2))));
    }

    #[test]
    fn rejects_a_repeated_key() {
        assert_eq!(
            parse(br#"{"a": 1, "b": 2, "a": 3}"#),
            Err(Error::RepeatedKey("a".to_owned()))
        );
        // Keys are compared exactly, after escapes are decoded.
        assert_eq!(
            parse(br#"{"a": 1, "a": 2}"#),
            Err(Error::RepeatedKey("a".to_owned()))
        );
        assert_eq!(
            parse(br#"{"a": 1, "A": 2}"#),
            Ok(object(&[
                ("a", Value::from(1_i64)),
                ("A", Value::from(2_i64))
            ]))
        );
    }

    #[test]
    fn rejects_a_repeated_key_inside_arrays_and_objects() {
        assert_eq!(
            parse(br#"[{"outer": {"x": 1, "x": 2}}]"#),
            Err(Error::RepeatedKey("x".to_owned()))
        );
    }

    #[test]
    fn reports_the_repeated_key_that_comes_first_in_the_text() {
        // The inner object's `y` repeats before the outer object's `x` does.
        assert_eq!(
            parse(br#"{"x": {"y": 1, "y": 2}, "x": 3}"#),
            Err(Error::RepeatedKey("y".to_owned()))
        );
    }

    #[test]
    fn allows_the_same_key_in_different_objects() {
        assert_eq!(
            parse(br#"[{"a": 1}, {"a": 2}]"#),
            Ok(Value::Array(vec![
                object(&[("a", Value::from(1_i64))]),
                object(&[("a", Value::from(2_i64))]),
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
        assert_eq!(parse(text.as_bytes()), Ok(expected));
    }

    #[test]
    fn rejects_nesting_one_past_the_limit() {
        let arrays = format!("{}{}", "[".repeat(MAX_DEPTH + 1), "]".repeat(MAX_DEPTH + 1));
        assert_eq!(
            parse(arrays.as_bytes()),
            Err(Error::TooDeep(at(1, MAX_DEPTH + 1)))
        );
        let objects = format!(
            "{}{{}}{}",
            "{\"a\":".repeat(MAX_DEPTH),
            "}".repeat(MAX_DEPTH)
        );
        assert_eq!(
            parse(objects.as_bytes()),
            Err(Error::TooDeep(at(1, 5 * MAX_DEPTH + 1)))
        );
    }

    #[test]
    fn rejects_deep_nesting_without_overflowing_the_stack() {
        let text = "[".repeat(MAX_INPUT_BYTES);
        assert_eq!(
            parse(text.as_bytes()),
            Err(Error::TooDeep(at(1, MAX_DEPTH + 1)))
        );
    }

    #[test]
    fn accepts_text_up_to_the_size_limit() {
        // A string of spaces, in quotes, exactly `MAX_INPUT_BYTES` long.
        let text = format!("\"{}\"", " ".repeat(MAX_INPUT_BYTES - 2));
        assert_eq!(
            parse(text.as_bytes()).map(|value| value.as_str().map(str::len)),
            Ok(Some(MAX_INPUT_BYTES - 2))
        );
    }

    #[test]
    fn rejects_text_one_byte_past_the_size_limit() {
        let text = format!("\"{}\"", " ".repeat(MAX_INPUT_BYTES - 1));
        assert_eq!(
            parse(text.as_bytes()),
            Err(Error::TooLarge {
                length: MAX_INPUT_BYTES + 1
            })
        );
    }

    #[test]
    fn writes_two_space_indentation_and_ends_with_a_line_break() {
        let value = parse(br#"{"a":[1,2.5,"x",{}],"b":{"c":[]},"d":null}"#).unwrap();
        assert_eq!(
            to_string_pretty(&value),
            "{\n  \"a\": [\n    1,\n    2.5,\n    \"x\",\n    {}\n  ],\n  \"b\": {\n    \"c\": []\n  },\n  \"d\": null\n}\n"
        );
        assert_eq!(to_string_pretty(&Value::Null), "null\n");
    }

    #[test]
    fn keeps_a_number_s_value_but_not_its_spelling() {
        // `-0` has no integer form, so it becomes the float `-0.0`, keeping its sign. One past
        // `u64::MAX` becomes the nearest `f64`.
        let value = parse(b"[1e3, 1E+3, -0, 0.10, 18446744073709551616]").unwrap();
        assert_eq!(
            to_string_pretty(&value),
            "[\n  1000.0,\n  1000.0,\n  -0.0,\n  0.1,\n  1.8446744073709552e19\n]\n"
        );
    }

    #[test]
    fn escapes_only_quotes_backslashes_and_control_characters() {
        let value = Value::from("\"\\/\u{0}\u{1f}\u{7f}é𝄞\u{2028}");
        assert_eq!(
            to_string_pretty(&value),
            "\"\\\"\\\\/\\u0000\\u001f\u{7f}é𝄞\u{2028}\"\n"
        );
    }

    #[test]
    fn writes_one_line_with_no_whitespace_between_tokens() {
        let value =
            parse(b"{ \"a\" : [ 1 , 2.5 , \"x y\" , { } ] ,\n \"b\" : { \"c\" : [ ] } }").unwrap();
        assert_eq!(
            to_string_compact(&value),
            r#"{"a":[1,2.5,"x y",{}],"b":{"c":[]}}"#
        );
        assert_eq!(to_string_compact(&Value::Null), "null");
    }

    #[test]
    fn writes_line_breaks_in_strings_as_escapes_on_one_line() {
        let value = Value::Array(vec![
            Value::from("one\ntwo\r\nthree"),
            Value::Object(vec![("key\n".to_owned(), Value::from("\u{2028}\t"))]),
        ]);
        let written = to_string_compact(&value);
        assert_eq!(
            written,
            "[\"one\\ntwo\\r\\nthree\",{\"key\\n\":\"\u{2028}\\t\"}]"
        );
        assert!(!written.contains(['\n', '\r']));
    }

    /// A Claude Code `.mcp.json` with servers besides the one Agenticforge adds.
    const MCP_JSON: &str = include_str!("../../tests/fixtures/formats/mcp.json");

    #[test]
    fn adding_a_server_to_a_real_file_leaves_the_others_as_they_were() {
        let mut value = parse(MCP_JSON.as_bytes()).unwrap();
        let Value::Object(root) = &mut value else {
            panic!("the fixture is an object")
        };
        let Some((_, Value::Object(servers))) =
            root.iter_mut().find(|(key, _)| key == "mcpServers")
        else {
            panic!("the fixture has `mcpServers`")
        };
        servers.push((
            "roadmap".to_owned(),
            object(&[
                ("command", Value::from("agenticforge")),
                (
                    "args",
                    Value::Array(vec![Value::from("mcp"), Value::from("roadmap")]),
                ),
            ]),
        ));
        let written = to_string_pretty(&value);

        // The fixture is written the way the writer writes, so the new text is the old with the
        // server added after the last one.
        let end = "\n    }\n  }\n}\n";
        assert!(MCP_JSON.ends_with(end));
        let added = "\n    },\n    \"roadmap\": {\n      \"command\": \"agenticforge\",\n      \
                     \"args\": [\n        \"mcp\",\n        \"roadmap\"\n      ]\n    }\n  }\n}\n";
        assert_eq!(
            written,
            format!("{}{added}", &MCP_JSON[..MCP_JSON.len() - end.len()])
        );

        let reread = parse(written.as_bytes()).unwrap();
        assert_eq!(reread, value);
        let original = parse(MCP_JSON.as_bytes()).unwrap();
        let original_servers = original.get("mcpServers").and_then(Value::as_object);
        let reread_servers = reread.get("mcpServers").and_then(Value::as_object);
        assert_eq!(original_servers.map(<[_]>::len), Some(2));
        assert_eq!(
            reread_servers.and_then(|servers| servers.get(..2)),
            original_servers
        );
    }

    /// A string of up to eight characters, drawn from a pool that holds every kind the writer
    /// treats differently.
    fn string(rng: &mut TestRng) -> String {
        const POOL: &[char] = &[
            'a', 'Z', '0', ' ', '"', '\\', '/', '\u{0}', '\n', '\t', '\u{1f}', '\u{7f}', 'é',
            '\u{2028}', '\u{feff}', '\u{ffff}', '𝄞',
        ];
        (0..rng.below(9)).map(|_| *rng.pick(POOL)).collect()
    }

    /// Any number: an integer from 0 up, a negative integer, or a finite float.
    fn number(rng: &mut TestRng) -> Number {
        match rng.below(3) {
            0 => Number::from(rng.next_u64() >> rng.below(64)),
            1 => Number::from(-1 - i64::try_from(rng.next_u64() >> (rng.below(63) + 1)).unwrap()),
            _ => loop {
                // Any bit pattern, so subnormals, both zeros, and the extremes come up; NaN and
                // the infinities aren't JSON, so they're drawn again.
                if let Some(float) = Number::from_f64(f64::from_bits(rng.next_u64())) {
                    break float;
                }
            },
        }
    }

    /// A value nested at most `depth` levels, whose objects never repeat a key.
    fn value(rng: &mut TestRng, depth: usize) -> Value {
        let kinds = if depth == 0 { 4 } else { 6 };
        match rng.below(kinds) {
            0 => Value::Null,
            1 => Value::Bool(rng.below(2) == 1),
            2 => Value::Number(number(rng)),
            3 => Value::String(string(rng)),
            4 => Value::Array((0..rng.below(5)).map(|_| value(rng, depth - 1)).collect()),
            _ => {
                let mut members: Vec<(String, Value)> = Vec::new();
                for _ in 0..rng.below(5) {
                    let key = string(rng);
                    if members.iter().all(|(other, _)| *other != key) {
                        members.push((key, value(rng, depth - 1)));
                    }
                }
                Value::Object(members)
            }
        }
    }

    #[test]
    fn reading_what_was_written_gives_the_same_value() {
        for seed in 0..512 {
            let mut rng = TestRng::new(seed);
            let original = value(&mut rng, 5);
            let written = to_string_pretty(&original);
            assert_eq!(
                parse(written.as_bytes()),
                Ok(original),
                "seed {seed} wrote {written:?}"
            );
        }
    }

    #[test]
    fn reading_what_was_written_on_one_line_gives_the_same_value() {
        for seed in 0..512 {
            let mut rng = TestRng::new(seed);
            let original = value(&mut rng, 5);
            let written = to_string_compact(&original);
            assert!(!written.contains(['\n', '\r']), "seed {seed}: {written:?}");
            assert_eq!(
                parse(written.as_bytes()),
                Ok(original),
                "seed {seed} wrote {written:?}"
            );
        }
    }

    #[test]
    fn writing_what_was_read_gives_the_same_text() {
        for seed in 0..512 {
            let mut rng = TestRng::new(seed);
            let written = to_string_pretty(&value(&mut rng, 5));
            let reread = parse(written.as_bytes()).unwrap();
            assert_eq!(to_string_pretty(&reread), written, "seed {seed}");
        }
    }

    #[test]
    fn describes_each_error() {
        let cases = [
            (
                Error::ByteOrderMark,
                "the JSON starts with a byte order mark, which JSON doesn't allow; save the file \
                 as UTF-8 without one",
            ),
            (
                Error::TooLarge { length: 1_048_577 },
                "the JSON is 1048577 bytes, more than the 1048576 bytes Agenticforge reads",
            ),
            (
                Error::NotUtf8(at(2, 3)),
                "the JSON isn't UTF-8 at line 2, column 3",
            ),
            (
                Error::Comment(at(2, 3)),
                "the JSON has a comment at line 2, column 3; remove the comments, which \
                 rewriting the file would lose",
            ),
            (
                Error::TooDeep(at(1, 65)),
                "arrays and objects nest more than 64 levels deep at line 1, column 65",
            ),
            (
                Error::Malformed {
                    at: at(1, 4),
                    problem: "found '2' where `,` or `]` was expected".to_owned(),
                },
                "the JSON is malformed at line 1, column 4: found '2' where `,` or `]` was \
                 expected",
            ),
            (
                Error::RepeatedKey("command".to_owned()),
                "an object has the key \"command\" twice, and programs differ on which value \
                 they use; remove one",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
        }
    }

    #[test]
    fn describes_a_malformed_text_with_the_codec_s_words() {
        assert_eq!(
            parse(b"[1 2]").map_err(|error| error.to_string()),
            Err(
                "the JSON is malformed at line 1, column 4: found '2' where `,` or `]` was \
                 expected"
                    .to_owned()
            )
        );
    }
}
