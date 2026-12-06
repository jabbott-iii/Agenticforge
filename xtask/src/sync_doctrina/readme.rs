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

//! Points the links in Doctrina's `README.md` that lead to files the copy leaves out, such as
//! its website's banner and its workflows, at those files on GitHub, at the copied commit.
//!
//! The copy holds only the rules, the skills, `LICENSE`, and `README.md`, so a relative link to
//! anything else would break in `catalog/doctrina/README.md` and fail `cargo xtask links`. The
//! link is rewritten instead of dropped, so it still leads to the file that Doctrina means (the
//! maintainer's choice on 2026-12-06). An image in an HTML `src` attribute gets a `raw/` URL, so
//! GitHub still shows it; every other link gets a `blob/` URL. Every other byte of the README
//! stays as Doctrina wrote it.

use std::collections::BTreeSet;

use super::{DOCTRINA, Error};
use crate::links::{self, markdown};

/// Where a link in the README leads.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// Somewhere the copy needs no change for: a file or folder in the copy, an anchor in the
    /// README, another site, or the placeholder of an example.
    Kept,
    /// A file the copy leaves out, given as its path from Doctrina's root followed by any query
    /// and fragment, still percent-encoded.
    Outside(String),
    /// A path that leads above Doctrina's root, or whose percent-encoding isn't UTF-8.
    Unreadable,
}

/// Returns `readme`, the text of Doctrina's `README.md` at `commit`, with each link to a file
/// outside `copied`, the paths in the copy, pointed at that file on GitHub.
pub(super) fn rewrite<'a>(
    readme: &str,
    commit: &str,
    copied: impl IntoIterator<Item = &'a str>,
) -> Result<String, Error> {
    let mut inside = BTreeSet::new();
    for path in copied {
        inside.insert(path.to_owned());
        for (end, _) in path.match_indices('/') {
            inside.insert(path.get(..end).unwrap_or_default().to_owned());
        }
    }
    let mut lines: Vec<String> = readme.split_inclusive('\n').map(str::to_owned).collect();
    for link in markdown::parse(readme).links {
        let unreadable = || Error::ReadmeLink {
            line: link.line,
            link: link.destination.clone(),
        };
        let path = match target(&link.destination, &inside) {
            Target::Kept => continue,
            Target::Outside(path) => path,
            Target::Unreadable => return Err(unreadable()),
        };
        let line = link
            .line
            .checked_sub(1)
            .and_then(|index| lines.get_mut(index))
            .ok_or_else(unreadable)?;
        // The destination must appear once on its line, as written, so that the rewrite can't
        // change other text. A link written with escapes, or twice on one line, is refused.
        let found: Vec<usize> = line
            .match_indices(link.destination.as_str())
            .map(|(start, _)| start)
            .collect();
        let [start] = found.as_slice() else {
            return Err(unreadable());
        };
        let before = line.get(..*start).unwrap_or_default();
        let after = line
            .get(start + link.destination.len()..)
            .unwrap_or_default();
        let is_image = before
            .trim_end_matches(['"', '\''])
            .to_ascii_lowercase()
            .ends_with("src=");
        let view = if is_image { "raw" } else { "blob" };
        *line = format!("{before}{DOCTRINA}/{view}/{commit}/{path}{after}");
    }
    Ok(lines.concat())
}

/// Sorts `destination`, a link in the README at Doctrina's root, by where it leads, given
/// `inside`, the files and folders in the copy.
fn target(destination: &str, inside: &BTreeSet<String>) -> Target {
    if destination == links::PLACEHOLDER
        || links::has_scheme(destination)
        || destination.starts_with("//")
    {
        return Target::Kept;
    }
    let (path, rest) =
        destination.split_at(destination.find(['?', '#']).unwrap_or(destination.len()));
    if path.is_empty() {
        return Target::Kept;
    }
    let Some(normalized) = links::join("", path) else {
        return Target::Unreadable;
    };
    match links::percent_decode(&normalized) {
        None => Target::Unreadable,
        Some(decoded) if decoded.is_empty() || inside.contains(&decoded) => Target::Kept,
        Some(_) => Target::Outside(format!("{normalized}{rest}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "3a1670f175afca65f1bb948bfcd3eb90d7a9d16d";
    const COPIED: [&str; 4] = [
        "LICENSE",
        "README.md",
        "rules/writing.md",
        "skills/next-task/SKILL.md",
    ];

    fn rewritten(readme: &str) -> Result<String, Error> {
        rewrite(readme, COMMIT, COPIED)
    }

    #[test]
    fn keeps_links_into_the_copy_and_elsewhere() {
        let readme = "# Doctrina\n\n\
                      [Writing](rules/writing.md#project-details) [Rules](rules/) \
                      [Skill](./skills/next-task/SKILL.md) [Skills](/skills) [Root](/) \
                      [License](LICENSE)\n\
                      [Top](#doctrina) [Query](?tab=readme) [Site](https://jabbott.dev/Doctrina/) \
                      [Net](//example.com/x) [example](…) <https://example.com>\n\
                      ```markdown\n[Outside](site/index.md)\n```\n";
        assert_eq!(rewritten(readme).unwrap(), readme);
    }

    #[test]
    fn points_links_to_files_left_out_at_github() {
        let readme = "<p><a href=\"https://jabbott.dev/\"><img src=\"site/assets/img/banner.png\"\n\
                      \x20 width=\"1280\" alt=\"Banner\"></a></p>\r\n\
                      The [Plugin workflow](.github/workflows/plugin.yml) bundles it.\n\
                      See the [notes](./docs/../docs/notes%20one.md?plain=1#top) and the \
                      <a href='site/'>site</a> and <img SRC='logo.svg'>.\n\
                      \n\
                      [ref]: courses/py101/README.md\n";
        let blob = format!("{DOCTRINA}/blob/{COMMIT}");
        let raw = format!("{DOCTRINA}/raw/{COMMIT}");
        assert_eq!(
            rewritten(readme).unwrap(),
            format!(
                "<p><a href=\"https://jabbott.dev/\"><img src=\"{raw}/site/assets/img/banner.png\"\n\
                 \x20 width=\"1280\" alt=\"Banner\"></a></p>\r\n\
                 The [Plugin workflow]({blob}/.github/workflows/plugin.yml) bundles it.\n\
                 See the [notes]({blob}/docs/notes%20one.md?plain=1#top) and the \
                 <a href='{blob}/site'>site</a> and <img SRC='{raw}/logo.svg'>.\n\
                 \n\
                 [ref]: {blob}/courses/py101/README.md\n"
            )
        );
    }

    #[test]
    fn refuses_a_link_it_cannot_rewrite() {
        let cases = [
            (
                "[Up](../Agenticforge/README.md)\n",
                1,
                "../Agenticforge/README.md",
            ),
            ("# Title\n[Bad](site/%FF.md)\n", 2, "site/%FF.md"),
            ("[a](site/x.md) and [b](site/x.md)\n", 1, "site/x.md"),
            ("[Escaped](site/a\\_b.md)\n", 1, "site/a_b.md"),
        ];
        for (readme, line, link) in cases {
            assert_eq!(
                rewritten(readme).unwrap_err(),
                Error::ReadmeLink {
                    line,
                    link: link.to_owned(),
                }
            );
        }
    }

    #[test]
    fn sorts_each_kind_of_destination() {
        let inside: BTreeSet<String> = ["rules", "rules/writing.md"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        let cases = [
            ("rules/writing.md", Target::Kept),
            ("rules", Target::Kept),
            ("#anchor", Target::Kept),
            ("./", Target::Kept),
            ("mailto:me@example.com", Target::Kept),
            ("site/x.png", Target::Outside("site/x.png".to_owned())),
            (
                "/site/x.png#top",
                Target::Outside("site/x.png#top".to_owned()),
            ),
            ("..", Target::Unreadable),
            ("x%C3%28", Target::Unreadable),
        ];
        for (destination, expected) in cases {
            assert_eq!(target(destination, &inside), expected, "{destination}");
        }
    }
}
