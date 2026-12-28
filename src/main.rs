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

//! The `agenticforge` command.
//!
//! Everything it does is in the library's `cli` module: `main` hands it the arguments, standard
//! input, whether a person is at the terminal, the project in the current folder, the catalog,
//! standard output, and standard error, and exits with the code it returns.

use std::io::IsTerminal;
use std::process::ExitCode;

use agenticforge::catalog::CATALOG;
use agenticforge::cli::{self, Context, Interaction, Output};
use agenticforge::install::Project;

fn main() -> ExitCode {
    let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
    let interaction = if stdin.is_terminal() && stdout.is_terminal() {
        Interaction::Terminal
    } else {
        Interaction::Script
    };
    let context = Context {
        input: stdin.lock(),
        interaction,
        project: Project::new("."),
        catalog: CATALOG,
    };
    let mut output = Output::new(stdout.lock(), std::io::stderr().lock());
    cli::run(std::env::args_os().skip(1), context, &mut output).into()
}
