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

//! The file formats Agenticforge reads and writes: [`json`] for client configuration and MCP
//! messages, [`toml`] for Codex's `.codex/config.toml`, and [`markdown`] for the
//! **Project details** section of a Doctrina rule.
//!
//! [`markdown`] is written here, for the one shape it reads (ADR-0002, no third-party code). The
//! other two wrap the maintainer's `cargobay-codec` crate (ADR-0016, `cargobay-codec` reads and
//! writes JSON and TOML). This is the only module that names the crate, so replacing it changes
//! one place. The wrappers add what Agenticforge needs on top of the codec: its own [limits], a
//! refusal of what can't be read or edited safely, and, for TOML, the removal and replacement of
//! a whole table. `docs/subsystems/formats.md` is the design.
//!
//! Every reader treats its input as hostile. Input over a limit, or malformed, gives an error and
//! never a panic. The codec keeps its own stack on the heap while it parses, so deep nesting
//! can't overflow the thread's stack.
//!
//! [limits]: MAX_INPUT_BYTES

pub mod json;
pub mod markdown;
pub mod toml;

use std::fmt;

use cargobay_codec::Limits;

/// The longest text the readers accept, in bytes: 1 MiB.
///
/// Client configuration files are a few kilobytes. A TOML tree takes up to about 49 bytes of
/// memory for each byte of text, as the codec's docs measure it, so this keeps a hostile file
/// under about 50 MiB of memory.
pub const MAX_INPUT_BYTES: usize = 1024 * 1024;

/// The deepest nesting of arrays, objects, and tables the readers accept.
///
/// A client's configuration nests about four levels. Writing and comparing a parsed value
/// recurses once for each level, so the limit also bounds the stack those take.
pub const MAX_DEPTH: usize = 64;

/// The longest string, or TOML key, the readers accept, in bytes after escapes are decoded.
///
/// A decoded string is never longer than its text, so [`MAX_INPUT_BYTES`] is reached first. The
/// limit is set anyway, so it doesn't depend on that.
pub const MAX_STRING_BYTES: usize = 1024 * 1024;

/// The limits passed to the codec for every read and edit. The other fields keep the codec's
/// defaults, which input under [`MAX_INPUT_BYTES`] can't reach, except `max_number_bytes`:
/// 1,024 bytes for the text of one number.
fn limits() -> Limits {
    Limits {
        max_input_bytes: MAX_INPUT_BYTES,
        max_depth: MAX_DEPTH,
        max_string_bytes: MAX_STRING_BYTES,
        ..Limits::DEFAULT
    }
}

/// Where a problem is in a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    /// The line, from 1. A line ends at a line feed, or at a carriage return and a line feed.
    pub line: usize,
    /// The column, from 1, counted in characters (Unicode scalar values), not bytes.
    pub column: usize,
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_agenticforge_s_limits_and_never_the_codec_s_input_size() {
        let limits = limits();
        assert_eq!(limits.max_input_bytes, 1_048_576);
        assert_eq!(limits.max_depth, 64);
        assert_eq!(limits.max_string_bytes, 1_048_576);
        assert_eq!(limits.max_number_bytes, 1024);
        assert_ne!(limits.max_input_bytes, Limits::DEFAULT.max_input_bytes);
    }

    #[test]
    fn shows_a_position_as_its_line_and_column() {
        let at = Position {
            line: 3,
            column: 14,
        };
        assert_eq!(at.to_string(), "line 3, column 14");
    }
}
