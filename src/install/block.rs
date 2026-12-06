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

//! The managed block: the lines that Agenticforge owns in a shared file such as `AGENTS.md`,
//! between two marker lines it writes. [`splice`] puts a new block into a file's text and keeps
//! every byte outside the markers as it was ("Managed blocks" in the design).

/// The line that opens the block.
pub(crate) const BEGIN: &str = "<!-- agenticforge:begin -->";

/// The line that closes the block.
pub(crate) const END: &str = "<!-- agenticforge:end -->";

/// The markers of a file are out of order, or there is more than one of either, so Agenticforge
/// can't tell which lines are its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Misplaced;

/// Returns `text`, a file's contents, with the lines between its markers replaced by `block`.
///
/// - A file with no markers gets the block at its end, after a blank line, and its own bytes
///   stay as they are, ahead of it.
/// - `None`, a file that doesn't exist yet, and an empty file get the block alone.
/// - A marker is a whole line that holds only the marker, with `\n`, `\r\n`, or the end of the
///   text after it, so a project checked out with Windows line endings keeps its block. It is
///   found anywhere, a fenced code block included.
///
/// The new block is the `BEGIN` line, `block`, and the `END` line, each line ending with `\n`.
/// `block` must not hold a marker line.
///
/// # Errors
///
/// [`Misplaced`] when `text` has an `END` line before its `BEGIN` line, only one of the two, or
/// either one more than once.
pub(crate) fn splice(text: Option<&str>, block: &str) -> Result<String, Misplaced> {
    let lines = marked(block);
    let Some(text) = text else {
        return Ok(lines);
    };
    let (mut begin, mut end) = (None, None);
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let bare = line.strip_suffix('\n').unwrap_or(line);
        let bare = bare.strip_suffix('\r').unwrap_or(bare);
        let (found, at) = match bare {
            BEGIN => (&mut begin, start),
            END => (&mut end, offset),
            _ => continue,
        };
        if found.replace(at).is_some() {
            return Err(Misplaced);
        }
    }
    match (begin, end) {
        (None, None) => Ok(format!("{text}{}{lines}", separator(text))),
        // `begin` is where the `BEGIN` line starts, and `end` where the `END` line ends, so both
        // are on character boundaries.
        (Some(begin), Some(end)) if begin < end => {
            Ok(format!("{}{lines}{}", &text[..begin], &text[end..]))
        }
        _ => Err(Misplaced),
    }
}

/// The block's lines: the `BEGIN` line, `block` with a `\n` after its last line, and the `END`
/// line.
fn marked(block: &str) -> String {
    let newline = if block.is_empty() || block.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{BEGIN}\n{block}{newline}{END}\n")
}

/// What goes between `text` and a block added after it, so a blank line separates them: nothing
/// when `text` is empty or already ends with a blank line, `\n` when it ends with a line break,
/// and `\n\n` when its last line has none.
fn separator(text: &str) -> &'static str {
    if text.is_empty() || text.ends_with("\n\n") || text.ends_with("\n\r\n") {
        ""
    } else if text.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The block `rules` between its markers, as [`splice`] writes it.
    const BLOCK: &str = "<!-- agenticforge:begin -->\nrules\n<!-- agenticforge:end -->\n";

    #[test]
    fn creates_a_file_with_the_block_alone() {
        assert_eq!(splice(None, "rules\n"), Ok(BLOCK.to_owned()));
        assert_eq!(splice(Some(""), "rules\n"), Ok(BLOCK.to_owned()));
    }

    #[test]
    fn ends_the_block_s_last_line_and_writes_an_empty_one() {
        assert_eq!(splice(None, "rules"), Ok(BLOCK.to_owned()));
        assert_eq!(splice(None, "a\nb"), splice(None, "a\nb\n"));
        assert_eq!(
            splice(None, ""),
            Ok("<!-- agenticforge:begin -->\n<!-- agenticforge:end -->\n".to_owned())
        );
    }

    #[test]
    fn adds_the_block_after_a_blank_line_and_keeps_the_text_before_it() {
        for (text, separator) in [
            ("# Project\n", "\n"),
            ("# Project", "\n\n"),
            ("# Project\n\n", ""),
            ("# Project\r\n", "\n"),
            ("# Project\r\n\r\n", ""),
            ("\n", "\n"),
        ] {
            assert_eq!(
                splice(Some(text), "rules\n"),
                Ok(format!("{text}{separator}{BLOCK}")),
                "{text:?}"
            );
        }
    }

    #[test]
    fn replaces_the_lines_between_the_markers_and_nothing_else() {
        let before = "# Project\n\nIntro.\n\n";
        let after = "\n## More\n\nText.";
        let old = "<!-- agenticforge:begin -->\nold\nlines\n<!-- agenticforge:end -->\n";
        assert_eq!(
            splice(Some(&format!("{before}{old}{after}")), "rules\n"),
            Ok(format!("{before}{BLOCK}{after}"))
        );
    }

    #[test]
    fn replaces_a_block_at_the_start_and_one_at_the_end_without_a_line_break() {
        let old = "<!-- agenticforge:begin -->\n<!-- agenticforge:end -->";
        assert_eq!(splice(Some(old), "rules\n"), Ok(BLOCK.to_owned()));
        assert_eq!(
            splice(Some(&format!("{old}\nafter\n")), "rules\n"),
            Ok(format!("{BLOCK}after\n"))
        );
    }

    #[test]
    fn finds_markers_with_windows_line_endings() {
        let old =
            "text\r\n<!-- agenticforge:begin -->\r\nold\r\n<!-- agenticforge:end -->\r\nmore\r\n";
        assert_eq!(
            splice(Some(old), "rules\n"),
            Ok(format!("text\r\n{BLOCK}more\r\n"))
        );
    }

    #[test]
    fn ignores_a_marker_that_shares_its_line_with_other_text() {
        for text in [
            "Text <!-- agenticforge:begin -->\n",
            "<!-- agenticforge:end --> text\n",
            " <!-- agenticforge:begin -->\n",
            "<!-- agenticforge:begin -->\r\r\n",
            "`<!-- agenticforge:end -->`\n",
        ] {
            assert_eq!(
                splice(Some(text), "rules\n"),
                Ok(format!("{text}\n{BLOCK}")),
                "{text:?}"
            );
        }
    }

    #[test]
    fn refuses_markers_out_of_order_alone_or_repeated() {
        let (begin, end) = (
            "<!-- agenticforge:begin -->\n",
            "<!-- agenticforge:end -->\n",
        );
        for text in [
            begin.to_owned(),
            end.to_owned(),
            format!("{end}{begin}"),
            format!("{begin}{begin}{end}"),
            format!("{begin}{end}{end}"),
            format!("{begin}{end}{begin}{end}"),
            format!("{end}text\n{begin}"),
        ] {
            assert_eq!(splice(Some(&text), "rules\n"), Err(Misplaced), "{text:?}");
        }
    }

    #[test]
    fn a_second_splice_changes_only_the_block() {
        let text = "# Project\n\nWords.\n";
        let first = splice(Some(text), "one\n").unwrap();
        let second = splice(Some(&first), "two\nthree\n").unwrap();
        assert_eq!(
            second,
            "# Project\n\nWords.\n\n<!-- agenticforge:begin -->\ntwo\nthree\n\
             <!-- agenticforge:end -->\n"
        );
        assert_eq!(splice(Some(&second), "two\nthree\n"), Ok(second));
    }
}
