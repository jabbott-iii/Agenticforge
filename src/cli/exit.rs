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

//! The exit codes, one for each way a run of `agenticforge` can end.
//!
//! They are part of the public API ("The public API" in `docs/05-release.md`), and `docs/cli.md`
//! lists each one. The test in `tests/cli_doc.rs` fails when the two disagree.

use std::process::ExitCode;

/// How a run of `agenticforge` ended, which decides its exit code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Exit {
    /// The command did what was asked. Exit code 0.
    Success,
    /// The command failed while running, for example because its output couldn't be written.
    /// Exit code 1.
    Failure,
    /// The command line, or the numbers typed at the prompt, were invalid. Exit code 2.
    Usage,
    /// The plan was refused before anything was written, because of what is in the project: a
    /// symbolic link, a file Agenticforge didn't write, or a record of installed entries it can't
    /// use. Exit code 3.
    Refused,
    /// Nothing was written because the user declined the plan, or because no one could be asked
    /// and `--yes` was missing. Exit code 4.
    Declined,
}

impl Exit {
    /// Every outcome, in the order of its exit code.
    pub const ALL: [Self; 5] = [
        Self::Success,
        Self::Failure,
        Self::Usage,
        Self::Refused,
        Self::Declined,
    ];

    /// The exit code the process ends with.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Failure => 1,
            Self::Usage => 2,
            Self::Refused => 3,
            Self::Declined => 4,
        }
    }
}

impl From<Exit> for ExitCode {
    fn from(exit: Exit) -> Self {
        Self::from(exit.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lists_the_codes_from_zero_with_no_gaps() {
        assert_eq!(Exit::ALL.map(Exit::code), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn each_outcome_has_its_documented_code() {
        assert_eq!(Exit::Success.code(), 0);
        assert_eq!(Exit::Failure.code(), 1);
        assert_eq!(Exit::Usage.code(), 2);
        assert_eq!(Exit::Refused.code(), 3);
        assert_eq!(Exit::Declined.code(), 4);
    }

    #[test]
    fn converts_to_the_process_exit_code() {
        assert_eq!(ExitCode::from(Exit::Usage), ExitCode::from(2));
        assert_eq!(ExitCode::from(Exit::Success), ExitCode::SUCCESS);
    }
}
