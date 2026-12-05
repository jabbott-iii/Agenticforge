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

//! The one place the command writes to the terminal.
//!
//! The library never prints: clippy's `print_stdout` and `print_stderr` lints cover the whole
//! workspace. The binary hands [`Output`] its standard output and standard error, and tests hand
//! it two byte vectors, so they see exactly what a user would.

use std::error::Error;
use std::io::{self, Write};

/// Where `agenticforge` writes: results to standard output, errors to standard error.
#[derive(Debug)]
pub struct Output<O, E> {
    stdout: O,
    stderr: E,
}

impl<O: Write, E: Write> Output<O, E> {
    /// Wraps the writers for standard output and standard error.
    pub const fn new(stdout: O, stderr: E) -> Self {
        Self { stdout, stderr }
    }

    /// Returns the writers for standard output and standard error, in that order.
    pub fn into_parts(self) -> (O, E) {
        (self.stdout, self.stderr)
    }

    /// Standard output itself, for `agenticforge mcp`, which writes each MCP response to it as the
    /// response is ready.
    pub(crate) const fn stdout(&mut self) -> &mut O {
        &mut self.stdout
    }

    /// Writes `text` to standard output and flushes it, so a failure shows up here rather than
    /// when the process exits.
    pub(crate) fn result(&mut self, text: &str) -> io::Result<()> {
        self.stdout.write_all(text.as_bytes())?;
        self.stdout.flush()
    }

    /// Writes `error` to standard error as two lines: `error: ` followed by the error and each of
    /// its sources, joined with `: `, then `advice`, which says what the user can do.
    pub(crate) fn error(&mut self, error: &dyn Error, advice: &str) {
        let mut message = format!("error: {error}");
        let mut source = error.source();
        while let Some(cause) = source {
            message.push_str(": ");
            message.push_str(&cause.to_string());
            source = cause.source();
        }
        message.push('\n');
        message.push_str(advice);
        message.push('\n');
        // Ignoring a failed write is correct: with standard error gone, nothing is left to report
        // it on, and the exit code still tells the caller what happened.
        let _ = self
            .stderr
            .write_all(message.as_bytes())
            .and_then(|()| self.stderr.flush());
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fmt;

    /// A writer whose every write, or only its flush, fails with the message `disk full`.
    pub(crate) struct Failing {
        pub(crate) only_flush: bool,
    }

    impl Write for Failing {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.only_flush {
                Ok(buf.len())
            } else {
                Err(io::Error::other("disk full"))
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("disk full"))
        }
    }

    /// An error with an optional source, to check how chains are written.
    #[derive(Debug)]
    struct Layer(&'static str, Option<Box<Layer>>);

    impl fmt::Display for Layer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.0)
        }
    }

    impl Error for Layer {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.1
                .as_deref()
                .map(|layer| layer as &(dyn Error + 'static))
        }
    }

    #[test]
    fn result_writes_the_text_to_standard_output_only() {
        let mut output = Output::new(Vec::new(), Vec::new());
        output.result("one\ntwo\n").unwrap();
        assert_eq!(output.into_parts(), (b"one\ntwo\n".to_vec(), Vec::new()));
    }

    #[test]
    fn stdout_gives_standard_output_to_write_to() {
        let mut output = Output::new(Vec::new(), Vec::new());
        output.stdout().extend_from_slice(b"{}\n");
        assert_eq!(output.into_parts(), (b"{}\n".to_vec(), Vec::new()));
    }

    #[test]
    fn result_reports_a_failed_write() {
        let mut output = Output::new(Failing { only_flush: false }, Vec::new());
        let error = output.result("text").unwrap_err();
        assert_eq!(error.to_string(), "disk full");
    }

    #[test]
    fn result_reports_a_failed_flush() {
        let mut output = Output::new(Failing { only_flush: true }, Vec::new());
        let error = output.result("text").unwrap_err();
        assert_eq!(error.to_string(), "disk full");
    }

    #[test]
    fn error_writes_the_error_then_the_advice_to_standard_error_only() {
        let mut output = Output::new(Vec::new(), Vec::new());
        output.error(&Layer("it broke", None), "Do this instead.");
        let (stdout, stderr) = output.into_parts();
        assert_eq!(stdout, Vec::<u8>::new());
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            "error: it broke\nDo this instead.\n"
        );
    }

    #[test]
    fn error_joins_every_source_in_the_chain() {
        let chain = Layer(
            "outer",
            Some(Box::new(Layer(
                "middle",
                Some(Box::new(Layer("inner", None))),
            ))),
        );
        let mut output = Output::new(Vec::new(), Vec::new());
        output.error(&chain, "Advice.");
        assert_eq!(
            String::from_utf8(output.into_parts().1).unwrap(),
            "error: outer: middle: inner\nAdvice.\n"
        );
    }

    #[test]
    fn error_ignores_a_standard_error_that_fails() {
        let mut output = Output::new(Vec::new(), Failing { only_flush: false });
        output.error(&Layer("it broke", None), "Advice.");
        assert_eq!(output.into_parts().0, Vec::<u8>::new());
    }
}
