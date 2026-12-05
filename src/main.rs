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
//! input, standard output, and standard error, and exits with the code it returns.

use std::process::ExitCode;

use agenticforge::cli::{self, Output};

fn main() -> ExitCode {
    let mut output = Output::new(std::io::stdout().lock(), std::io::stderr().lock());
    let input = std::io::stdin().lock();
    cli::run(std::env::args_os().skip(1), input, &mut output).into()
}
