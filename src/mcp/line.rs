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

//! Reading one line of input, up to a limit.
//!
//! MCP over stdio ends each message with a line feed, and a client may send anything, so a line
//! is read in the reader's own chunks and kept only while it fits the limit. The rest of a longer
//! line is read and dropped, so memory stays at the limit whatever arrives.

use std::io::{self, BufRead};

/// What [`read`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Line {
    /// A line that fits the limit, now in the buffer, without its line feed. The last line of
    /// the input counts even without a line feed.
    Fits,
    /// A line longer than the limit, which was read and dropped; the buffer is empty.
    TooLong,
    /// The input ended before another line started.
    End,
}

/// Reads the next line of `input` into `line`, which it empties first, keeping at most `limit`
/// bytes.
///
/// A read that the operating system interrupts is tried again.
///
/// # Errors
///
/// Returns the first error from `input` other than an interruption. The part of the line read
/// before it is lost.
pub(super) fn read(input: &mut impl BufRead, line: &mut Vec<u8>, limit: usize) -> io::Result<Line> {
    line.clear();
    let mut too_long = false;
    loop {
        let available = match input.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok(match (too_long, line.is_empty()) {
                (true, _) => Line::TooLong,
                (false, true) => Line::End,
                (false, false) => Line::Fits,
            });
        }
        let end = available.iter().position(|&byte| byte == b'\n');
        // The part of this chunk that belongs to the line: up to the line feed, or all of it.
        let part = end.map_or(available, |end| available.split_at(end).0);
        if !too_long {
            if line.len().saturating_add(part.len()) > limit {
                too_long = true;
                line.clear();
            } else {
                line.extend_from_slice(part);
            }
        }
        let used = end.map_or(available.len(), |end| end.saturating_add(1));
        input.consume(used);
        if end.is_some() {
            return Ok(if too_long { Line::TooLong } else { Line::Fits });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufReader, Read};

    use super::*;

    /// Reads every line of `input`, through a buffer of `capacity` bytes, as each result and
    /// the text of each line that fits.
    fn read_all(input: &[u8], capacity: usize, limit: usize) -> Vec<(Line, String)> {
        let mut reader = BufReader::with_capacity(capacity, input);
        let mut line = Vec::new();
        let mut lines = Vec::new();
        loop {
            let found = read(&mut reader, &mut line, limit).unwrap();
            lines.push((found, String::from_utf8(line.clone()).unwrap()));
            if found == Line::End {
                return lines;
            }
        }
    }

    fn fits(text: &str) -> (Line, String) {
        (Line::Fits, text.to_owned())
    }

    fn too_long() -> (Line, String) {
        (Line::TooLong, String::new())
    }

    fn end() -> (Line, String) {
        (Line::End, String::new())
    }

    #[test]
    fn reads_each_line_without_its_line_feed_then_the_end() {
        assert_eq!(
            read_all(b"one\ntwo\n", 64, 16),
            [fits("one"), fits("two"), end()]
        );
    }

    #[test]
    fn ends_at_once_on_empty_input() {
        assert_eq!(read_all(b"", 64, 16), [end()]);
    }

    #[test]
    fn reads_a_last_line_without_a_line_feed() {
        assert_eq!(
            read_all(b"one\ntwo", 64, 16),
            [fits("one"), fits("two"), end()]
        );
    }

    #[test]
    fn reads_empty_lines_as_empty() {
        assert_eq!(
            read_all(b"\n\r\na\n", 64, 16),
            [fits(""), fits("\r"), fits("a"), end()]
        );
    }

    #[test]
    fn keeps_a_line_of_exactly_the_limit() {
        assert_eq!(read_all(b"abcd\n", 64, 4), [fits("abcd"), end()]);
    }

    #[test]
    fn drops_a_line_one_byte_past_the_limit_and_reads_the_next() {
        assert_eq!(
            read_all(b"abcde\nfg\n", 64, 4),
            [too_long(), fits("fg"), end()]
        );
    }

    #[test]
    fn drops_a_last_line_past_the_limit_without_a_line_feed() {
        assert_eq!(
            read_all(b"ab\ncdefg", 64, 4),
            [fits("ab"), too_long(), end()]
        );
    }

    #[test]
    fn reads_the_same_lines_whatever_the_size_of_the_reader_s_chunks() {
        let input = b"one\n\ntwo-two\nthree3\nabcdefghij\nfour";
        let expected = [
            fits("one"),
            fits(""),
            fits("two-two"),
            fits("three3"),
            too_long(),
            fits("four"),
            end(),
        ];
        for capacity in 1..=input.len() + 1 {
            assert_eq!(
                read_all(input, capacity, 7),
                expected,
                "capacity {capacity}"
            );
        }
    }

    #[test]
    fn keeps_no_more_than_the_limit_of_a_long_line() {
        let input = [b'a'; 100];
        let mut reader = BufReader::with_capacity(8, &input[..]);
        let mut line = Vec::new();
        assert_eq!(read(&mut reader, &mut line, 10).unwrap(), Line::TooLong);
        assert!(line.capacity() < 100, "{}", line.capacity());
    }

    #[test]
    fn empties_the_buffer_before_reading() {
        let mut line = b"old".to_vec();
        assert_eq!(read(&mut &b"new\n"[..], &mut line, 16).unwrap(), Line::Fits);
        assert_eq!(line, b"new");
        assert_eq!(read(&mut &b""[..], &mut line, 16).unwrap(), Line::End);
        assert_eq!(line, b"");
    }

    /// A reader that is interrupted once, then gives its text, then fails with `error`.
    struct Flaky {
        interrupted: bool,
        text: &'static [u8],
        error: io::ErrorKind,
    }

    impl Read for Flaky {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(io::ErrorKind::Interrupted.into());
            }
            if self.text.is_empty() {
                return Err(self.error.into());
            }
            let count = self.text.len().min(buf.len());
            let (now, later) = self.text.split_at(count);
            buf[..count].copy_from_slice(now);
            self.text = later;
            Ok(count)
        }
    }

    #[test]
    fn tries_an_interrupted_read_again() {
        let mut reader = BufReader::new(Flaky {
            interrupted: false,
            text: b"a\n",
            error: io::ErrorKind::BrokenPipe,
        });
        let mut line = Vec::new();
        assert_eq!(read(&mut reader, &mut line, 16).unwrap(), Line::Fits);
        assert_eq!(line, b"a");
    }

    #[test]
    fn returns_any_other_error_from_the_input() {
        let mut reader = BufReader::new(Flaky {
            interrupted: false,
            text: b"partial",
            error: io::ErrorKind::BrokenPipe,
        });
        let mut line = Vec::new();
        let error = read(&mut reader, &mut line, 16).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    }
}
