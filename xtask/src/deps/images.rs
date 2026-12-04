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

//! The base image check: every `FROM` line in a Dockerfile is `FROM scratch`.
//!
//! The container image holds only the binary and its licenses, so it needs no base image
//! (ADR-0011). Dockerfile instructions are case-insensitive, so `from` counts too.
//!
//! The check reads lines, not instructions. A `FROM` line that continues onto the next line
//! fails as unreadable, and so does a line that starts with `FROM` inside another instruction,
//! such as a heredoc. Either way it can only fail when it isn't sure, never pass.

use super::{Location, Problem, Report};

/// Says whether `file`, a path from the repository root, is a Dockerfile or a Containerfile:
/// named `Dockerfile`, `Dockerfile.<anything>`, or `<anything>.Dockerfile`, in any case.
pub(super) fn is_dockerfile(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file).to_ascii_lowercase();
    ["dockerfile", "containerfile"].iter().any(|base| {
        name == *base
            || name
                .strip_prefix(base)
                .is_some_and(|rest| rest.starts_with('.'))
            || name
                .strip_suffix(base)
                .is_some_and(|rest| rest.ends_with('.'))
    })
}

/// Checks every `FROM` line in `text`, the contents of the Dockerfile `file`.
pub(super) fn check_dockerfile(file: &str, text: &str, report: &mut Report) {
    for (index, line) in text.lines().enumerate() {
        let mut words = line.split_whitespace();
        let is_from = words
            .next()
            .is_some_and(|word| word.trim_end_matches(ESCAPES).eq_ignore_ascii_case("FROM"));
        if !is_from {
            continue;
        }
        report.images += 1;
        let location = Location {
            file: file.to_owned(),
            line: index + 1,
        };
        // A line continues when it ends with the escape character: `\`, or `` ` `` after an
        // `escape` parser directive.
        let continues = line.trim_end().ends_with(ESCAPES);
        // Flags such as `--platform=linux/amd64` come before the image.
        let mut words = words.skip_while(|word| word.starts_with("--"));
        let image = words.next();
        let stage = (words.next(), words.next(), words.next());
        let problem = match (continues, image, stage) {
            (false, Some("scratch"), (None, None, None)) => continue,
            (false, Some("scratch"), (Some(keyword), Some(_), None))
                if keyword.eq_ignore_ascii_case("AS") =>
            {
                continue;
            }
            (false, Some(image), _) if image != "scratch" => Problem::BaseImage {
                location,
                image: image.to_owned(),
            },
            _ => Problem::UnreadableFrom(location),
        };
        report.problems.push(problem);
    }
}

/// The two escape characters a Dockerfile can use.
const ESCAPES: [char; 2] = ['\\', '`'];

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "Dockerfile";

    fn check(text: &str) -> Report {
        let mut report = Report::default();
        check_dockerfile(FILE, text, &mut report);
        report
    }

    fn at(line: usize) -> Location {
        Location {
            file: FILE.to_owned(),
            line,
        }
    }

    #[test]
    fn finds_dockerfiles_by_name() {
        for file in [
            "Dockerfile",
            "dockerfile",
            "release/Dockerfile",
            "Dockerfile.release",
            "release.Dockerfile",
            "Containerfile",
            "images/app.containerfile",
        ] {
            assert!(is_dockerfile(file), "{file}");
        }
        for file in [
            "Dockerfiles",
            "Dockerfile/README.md",
            "MyDockerfile",
            "docs/dockerfile.md.txt.bak/x",
            ".dockerignore",
        ] {
            assert!(!is_dockerfile(file), "{file}");
        }
    }

    #[test]
    fn accepts_from_scratch_in_every_form() {
        let text = "# syntax comment\n\
                    FROM scratch\n\
                    from scratch AS build\n\
                    \x20 FROM --platform=$BUILDPLATFORM scratch as final\n\
                    COPY --from=build /agenticforge /agenticforge\n\
                    ENTRYPOINT [\"/agenticforge\"]\n";
        assert_eq!(
            check(text),
            Report {
                images: 3,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_any_other_base_image() {
        let text = "FROM ubuntu:24.04\n\
                    FROM --platform=linux/amd64 alpine@sha256:0123 AS build\n\
                    From ${BASE}\n\
                    FROM SCRATCH\n";
        let image = |line, image: &str| Problem::BaseImage {
            location: at(line),
            image: image.to_owned(),
        };
        assert_eq!(
            check(text),
            Report {
                images: 4,
                problems: vec![
                    image(1, "ubuntu:24.04"),
                    image(2, "alpine@sha256:0123"),
                    image(3, "${BASE}"),
                    image(4, "SCRATCH"),
                ],
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_from_lines_it_cannot_read() {
        let text = "FROM \\\n  ubuntu\n\
                    FROM scratch \\\n  AS build\n\
                    FROM scratch`\n\
                    FROM\\\n\
                    FROM\n\
                    FROM --platform=linux/amd64\n\
                    FROM scratch AS\n\
                    FROM scratch AS build extra\n\
                    FROM scratch # comment\n\
                    FROM scratch TO build\n";
        let problems = [1, 3, 5, 6, 7, 8, 9, 10, 11, 12]
            .into_iter()
            .map(|line| Problem::UnreadableFrom(at(line)))
            .collect();
        assert_eq!(
            check(text),
            Report {
                images: 10,
                problems,
                ..Report::default()
            }
        );
    }

    #[test]
    fn ignores_comments_and_other_instructions() {
        let text = "# FROM ubuntu\n\
                    #FROM ubuntu\n\
                    RUN echo FROM ubuntu\n\
                    FROMAGE ubuntu\n\
                    \n";
        assert_eq!(check(text), Report::default());
    }
}
