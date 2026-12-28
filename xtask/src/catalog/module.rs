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

//! The agent and MCP server modules in `catalog/agents/` and `catalog/mcp-servers/`, as
//! `docs/subsystems/modules.md` describes (ADR-0007, agents and MCP servers are modules of
//! Markdown and first-party Rust): reading each module's folder, writing `src/modules.rs`, which
//! compiles each numbered module into the library, and finding each module that changed since
//! [`BASE`] without a new version.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::io;
use std::path::Path;

use agenticforge::catalog::Version;

use super::index::{ARRAY_WIDTH, LICENSE_HEADER};
use super::register::{Kind, Line};
use super::{BASE, Error, Found, Summary, git, parse_front_matter};
use crate::front_matter::Value;
use crate::repo;
use crate::sync_doctrina::MAX_FILE_BYTES;

/// Where the modules of one kind live, and the Markdown files that each one has.
pub(super) struct Home {
    /// The kind of module.
    pub(super) kind: Kind,
    /// The folder that holds one folder for each module, from the repository root.
    pub(super) folder: &'static str,
    /// The Markdown files of a module, which the index embeds, in the order of their paths. A
    /// module has each of them and `mod.rs`, and any other file in its folder is Rust.
    markdown: &'static [&'static str],
}

/// The homes of the agents and the MCP servers.
pub(super) const HOMES: [Home; 2] = [
    Home {
        kind: Kind::Agent,
        folder: "catalog/agents",
        markdown: &["CHANGELOG.md", "README.md", "agent.md"],
    },
    Home {
        kind: Kind::McpServer,
        folder: "catalog/mcp-servers",
        markdown: &["CHANGELOG.md", "README.md"],
    },
];

/// The generated list of modules, from the repository root.
pub(super) const MODULES_RS: &str = "src/modules.rs";

/// The longest module name, in bytes: the Agent Skills limit for a name.
const MAX_NAME: usize = 64;

/// The files of a module that are never installed in a project, so a change to only these needs
/// no new version: the maintainer's choice on 2026-12-09.
const NEVER_INSTALLED: [&str; 2] = ["CHANGELOG.md", "README.md"];

/// What `src/modules.rs` says about itself, after the license header.
const PREAMBLE: &str = "
//! The agent and MCP server modules compiled into the binary: each one's `mod.rs`, from
//! `catalog/agents/<name>/` or `catalog/mcp-servers/<name>/`, as a module named after its number,
//! and `MODULES`, the description that each one exports.
//!
//! `cargo xtask catalog` writes this file from `catalog/numbers.txt` and the module folders. Never
//! edit it by hand: `cargo xtask catalog --check` fails when it differs from what the command would
//! write.

use crate::catalog::Module;
";

/// A module as its folder holds it: the folder, from the repository root; what the index holds
/// for it; and its version, the newest in its `CHANGELOG.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Module {
    pub(super) folder: String,
    pub(super) found: Found,
    pub(super) version: Version,
}

/// The modules, by kind and name.
pub(super) type Modules = BTreeMap<(Kind, String), Module>;

/// What is wrong with a module's folder or a file in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModuleProblem {
    /// The folder's name isn't a module name.
    Name,
    /// The folder has no such file, which every module of its kind has.
    Missing(&'static str),
    /// The file is neither one of the module's Markdown files nor a Rust file.
    Unexpected,
    /// The file is larger than [`MAX_FILE_BYTES`], by its size in bytes.
    TooLarge(u64),
    /// The `CHANGELOG.md` names no version in its first `## ` heading.
    NoVersion,
    /// The front matter of `agent.md` has no `name`, or one that isn't the folder's name.
    AgentName,
    /// The front matter of `agent.md` has no `description`.
    AgentDescription,
}

impl ModuleProblem {
    /// Describes the problem with `path`, the module's folder or the file in it.
    pub(super) fn describe(&self, f: &mut fmt::Formatter<'_>, path: &str) -> fmt::Result {
        match self {
            ModuleProblem::Name => write!(
                f,
                "the module folder {path} needs a name of 1 to {MAX_NAME} lowercase ASCII letters, \
                 digits, and hyphens, with no hyphen at either end or next to another"
            ),
            ModuleProblem::Missing(file) => write!(
                f,
                "the module {path} has no {file}: a module has README.md, CHANGELOG.md, and \
                 mod.rs, and an agent also has agent.md"
            ),
            ModuleProblem::Unexpected => write!(
                f,
                "{path} can't be in a module: a module's folder holds its README.md, \
                 CHANGELOG.md, and mod.rs, an agent's agent.md, and other Rust files, whose \
                 folders and names are lowercase Rust names"
            ),
            ModuleProblem::TooLarge(bytes) => write!(
                f,
                "{path} is {bytes} bytes, over the limit of 1 MiB (1,048,576 bytes)"
            ),
            ModuleProblem::NoVersion => write!(
                f,
                "{path} names no version in its first `## ` heading, such as `## 0.1.0`, which \
                 gives the module's newest version"
            ),
            ModuleProblem::AgentName => write!(
                f,
                "the front matter of {path} needs a `name` that is its folder's name"
            ),
            ModuleProblem::AgentDescription => write!(
                f,
                "the front matter of {path} needs a `description` that says what the agent does \
                 and when to use it"
            ),
        }
    }
}

/// Returns each kind of module, by the name that `catalog/numbers.txt` gives it, with the folder
/// that holds its modules, from the repository root.
pub(crate) fn module_kinds() -> impl Iterator<Item = (String, &'static str)> {
    HOMES
        .iter()
        .map(|home| (home.kind.to_string(), home.folder))
}

/// Returns the home of the modules of `kind`, or `None` for a rule or a skill.
pub(super) fn home_of(kind: Kind) -> Option<&'static Home> {
    HOMES.iter().find(|home| home.kind == kind)
}

/// Says whether `text` is a module name: 1 to [`MAX_NAME`] lowercase ASCII letters, digits, and
/// hyphens, with no hyphen at either end or next to another, the Agent Skills rule for names.
pub(crate) fn is_module_name(text: &str) -> bool {
    (1..=MAX_NAME).contains(&text.len())
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// Says whether `path`, a path in a module's folder, names a Rust file: folders and a file stem
/// that are lowercase Rust names, and the extension `.rs`.
fn is_rust_file(path: &str) -> bool {
    let (folders, file) = match path.rsplit_once('/') {
        Some((folders, file)) => (Some(folders), file),
        None => (None, path),
    };
    file.strip_suffix(".rs").is_some_and(is_rust_name)
        && folders.is_none_or(|folders| folders.split('/').all(is_rust_name))
}

/// Says whether `text` is a lowercase Rust name: an ASCII lowercase letter, then ASCII lowercase
/// letters, digits, and `_`.
fn is_rust_name(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && bytes.all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}

/// Reads every module under `root`, without following symbolic links. A folder of modules that
/// doesn't exist holds none.
pub(super) fn read_modules(root: &Path) -> Result<Modules, Error> {
    let mut modules = Modules::new();
    for home in &HOMES {
        for name in module_names(root, home.folder)? {
            let module = read_module(root, home, &name)?;
            modules.insert((home.kind, name), module);
        }
    }
    // Keys differ by kind or by name, so a name seen twice belongs to an agent and an MCP server.
    let mut names = BTreeSet::new();
    if let Some((_, name)) = modules.keys().find(|(_, name)| !names.insert(name)) {
        return Err(Error::SharedName(name.clone()));
    }
    Ok(modules)
}

/// Returns the names of the module folders in `folder`, from `root`, in order. Each must be a
/// folder, not a symbolic link, with a module name.
fn module_names(root: &Path, folder: &str) -> Result<Vec<String>, Error> {
    for path in ["catalog", folder] {
        match fs::symlink_metadata(root.join(path)) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(Error::NotAFolder(path.to_owned())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(read_error(path)(source)),
        }
    }
    let mut names = Vec::new();
    for (name, file_type) in entries(root, folder)? {
        let path = format!("{folder}/{name}");
        if !file_type.is_dir() {
            return Err(Error::NotAFolder(path));
        }
        if !is_module_name(&name) {
            return Err(Error::Module {
                path,
                problem: ModuleProblem::Name,
            });
        }
        names.push(name);
    }
    Ok(names)
}

/// Returns the name and type of each entry of `folder`, from `root`, in the order of their names.
fn entries(root: &Path, folder: &str) -> Result<Vec<(String, fs::FileType)>, Error> {
    let mut entries = fs::read_dir(root.join(folder))
        .map_err(read_error(folder))?
        .map(|entry| {
            let entry = entry?;
            // A name that isn't UTF-8 can't be a module's or a Rust name, so the checks refuse it.
            let name = entry.file_name().to_string_lossy().into_owned();
            Ok((name, entry.file_type()?))
        })
        .collect::<io::Result<Vec<_>>>()
        .map_err(read_error(folder))?;
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(entries)
}

/// Returns what turns an I/O error in reading `file` into the catalog's error.
fn read_error(file: &str) -> impl Fn(io::Error) -> Error + '_ {
    move |source| Error::Read {
        file: file.to_owned(),
        source,
    }
}

/// Returns the path of each file in `folder`, from `root`, by its path in the folder, in order.
/// It refuses a symbolic link, or anything else that is neither a file nor a folder.
fn files_of(root: &Path, folder: &str) -> Result<Vec<String>, Error> {
    let mut files = Vec::new();
    let mut folders = vec![String::new()];
    while let Some(inner) = folders.pop() {
        let (here, prefix) = if inner.is_empty() {
            (folder.to_owned(), String::new())
        } else {
            (format!("{folder}/{inner}"), format!("{inner}/"))
        };
        for (name, file_type) in entries(root, &here)? {
            let path = format!("{prefix}{name}");
            if file_type.is_dir() {
                folders.push(path);
            } else if file_type.is_file() {
                files.push(path);
            } else {
                return Err(Error::NotAFile(format!("{folder}/{path}")));
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Reads the module `name`, whose folder is in `home`, under `root`.
fn read_module(root: &Path, home: &Home, name: &str) -> Result<Module, Error> {
    let folder = format!("{}/{name}", home.folder);
    let problem = |path: String, problem| Error::Module { path, problem };
    let files = files_of(root, &folder)?;
    if let Some(file) = files
        .iter()
        .find(|file| !home.markdown.contains(&file.as_str()) && !is_rust_file(file))
    {
        return Err(problem(
            format!("{folder}/{file}"),
            ModuleProblem::Unexpected,
        ));
    }
    if let Some(missing) = home
        .markdown
        .iter()
        .chain(&["mod.rs"])
        .find(|needed| !files.iter().any(|file| file == **needed))
    {
        return Err(problem(folder, ModuleProblem::Missing(missing)));
    }
    let mut texts = BTreeMap::new();
    for file in home.markdown {
        texts.insert(*file, read_markdown(root, &format!("{folder}/{file}"))?);
    }
    let version = texts
        .get("CHANGELOG.md")
        .map(String::as_str)
        .and_then(Version::newest)
        .ok_or_else(|| problem(format!("{folder}/CHANGELOG.md"), ModuleProblem::NoVersion))?;
    let description = texts
        .get("agent.md")
        .map(|agent| agent_description(&format!("{folder}/agent.md"), agent, name))
        .transpose()?;
    let files = home
        .markdown
        .iter()
        .map(|file| ((*file).to_owned(), format!("{folder}/{file}")))
        .collect();
    Ok(Module {
        folder,
        found: Found {
            summary: Summary::Module,
            paths: Vec::new(),
            files,
            description,
        },
        version,
    })
}

/// Reads `file`, from `root`, a Markdown file that the index embeds: UTF-8 text of at most
/// [`MAX_FILE_BYTES`].
fn read_markdown(root: &Path, file: &str) -> Result<String, Error> {
    let path = root.join(file);
    let read = read_error(file);
    let bytes = fs::symlink_metadata(&path).map_err(&read)?.len();
    if bytes > MAX_FILE_BYTES {
        return Err(Error::Module {
            path: file.to_owned(),
            problem: ModuleProblem::TooLarge(bytes),
        });
    }
    let bytes = fs::read(&path).map_err(read)?;
    String::from_utf8(bytes).map_err(|_| Error::NotUtf8(file.to_owned()))
}

/// Returns the `description` in the front matter of `text`, the `agent.md` at `file` of the agent
/// `name`. It refuses a front matter without one, or whose `name` isn't `name`.
fn agent_description(file: &str, text: &str, name: &str) -> Result<String, Error> {
    let front_matter = parse_front_matter(file, text)?;
    let field = |key| match front_matter.as_ref().and_then(|parsed| parsed.get(key)) {
        Some(Value::Text(text)) => Some(text.trim()),
        Some(Value::List(_) | Value::Map(_)) | None => None,
    };
    let problem = |problem| Error::Module {
        path: file.to_owned(),
        problem,
    };
    if field("name") != Some(name) {
        return Err(problem(ModuleProblem::AgentName));
    }
    field("description")
        .filter(|description| !description.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| problem(ModuleProblem::AgentDescription))
}

/// Returns the name of the Rust module that `src/modules.rs` compiles the module numbered
/// `number` as: `m` and the number.
pub(super) fn rust_name(number: usize) -> String {
    format!("m{number}")
}

/// Returns the text of `src/modules.rs` for `lines`, the register's lines of the entries in the
/// catalog, in the order of their numbers. Only the lines of modules are used.
///
/// The text is laid out the way rustfmt lays it out, as the index is: a blank line before each
/// module keeps rustfmt from sorting the modules by name, which puts `m100` before `m39`, and the
/// array of `MODULES` is on one line when it has one item or its items fit in [`ARRAY_WIDTH`],
/// and otherwise one item to a line, because rustfmt never packs paths of two parts.
pub(super) fn write(lines: &[&Line]) -> String {
    let mut out = format!("{LICENSE_HEADER}{PREAMBLE}");
    let mut items = Vec::new();
    for line in lines {
        let Some(home) = home_of(line.kind) else {
            continue;
        };
        let module = rust_name(line.number);
        // Writing to a `String` can't fail.
        let _ = write!(
            out,
            "\n#[path = \"../{}/{}/mod.rs\"]\npub(crate) mod {module};\n",
            home.folder, line.name
        );
        items.push(format!("{module}::MODULE"));
    }
    out.push_str("\n/// Every module, in the order of their numbers.\n");
    let prefix = "pub static MODULES: &[Module] = &[";
    let joined = items.join(", ");
    // rustfmt keeps an array on one line when its items fit in `array_width` and the line fits in
    // `max_width`. Here the second follows from the first: the 34 characters of `prefix`, at most
    // 60 of items, and `];` make at most 96. One item, `m<u32>::MODULE`, is at most 19.
    if items.len() <= 1 || joined.len() <= ARRAY_WIDTH {
        let _ = writeln!(out, "{prefix}{joined}];");
    } else {
        let _ = writeln!(out, "{prefix}");
        for item in items {
            let _ = writeln!(out, "    {item},");
        }
        out.push_str("];\n");
    }
    out
}

/// A module that changed since [`BASE`] without a version above the one it had there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Unbumped {
    pub(super) kind: Kind,
    pub(super) name: String,
    pub(super) base: Version,
    pub(super) now: Version,
}

impl fmt::Display for Unbumped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Unbumped {
            kind,
            name,
            base,
            now,
        } = self;
        write!(
            f,
            "{kind} {name} changed since {BASE} but its version, {now}, isn't above {base} there; \
             raise it in its mod.rs and add a section for it at the head of its CHANGELOG.md"
        )
    }
}

/// Returns each module of `modules`, the modules under `root`, that changed since [`BASE`]
/// without a version above the one it had there, as "Versions" in `docs/subsystems/modules.md`
/// describes.
///
/// A file counts as changed when it was added, changed, or removed since [`BASE`], in a commit or
/// not, or isn't tracked yet and `.gitignore` doesn't exclude it. A change to only a module's
/// `README.md` or `CHANGELOG.md`, which are never installed, needs no new version, and neither
/// does a module that [`BASE`] doesn't have, or that is gone here.
pub(super) fn unbumped(root: &Path, modules: &Modules) -> Result<Vec<Unbumped>, Error> {
    let folders = HOMES.map(|home| home.folder);
    let mut diff = git(root);
    diff.args(["diff", "--name-only", "--no-renames", "-z", BASE, "--"])
        .args(folders);
    let mut untracked = git(root);
    untracked
        .args(["ls-files", "--others", "--exclude-standard", "-z", "--"])
        .args(folders);
    let mut changed = BTreeSet::new();
    for (name, mut command) in [("git diff", diff), ("git ls-files", untracked)] {
        let paths = repo::output(name, &mut command).map_err(Error::Changes)?;
        changed.extend(paths.split('\0').filter_map(changed_module));
    }
    let mut found = Vec::new();
    for key in changed {
        let Some(module) = modules.get(&key) else {
            continue;
        };
        let (kind, name) = key;
        match base_version(root, &module.folder)? {
            Some(base) if module.version <= base => found.push(Unbumped {
                kind,
                name,
                base,
                now: module.version,
            }),
            Some(_) | None => {}
        }
    }
    Ok(found)
}

/// Returns the module that `path`, a changed file from the repository root, belongs to, unless
/// the file is one that is never installed.
fn changed_module(path: &str) -> Option<(Kind, String)> {
    HOMES.iter().find_map(|home| {
        let (name, file) = path
            .strip_prefix(home.folder)?
            .strip_prefix('/')?
            .split_once('/')?;
        (!NEVER_INSTALLED.contains(&file)).then(|| (home.kind, name.to_owned()))
    })
}

/// Returns the newest version in the `CHANGELOG.md` of the module in `folder`, from the
/// repository root, on [`BASE`], or `None` when [`BASE`] has no such file or it names no version.
fn base_version(root: &Path, folder: &str) -> Result<Option<Version>, Error> {
    let file = format!("{folder}/CHANGELOG.md");
    let mut list = git(root);
    list.args(["ls-tree", "--name-only", BASE, "--", &file]);
    if repo::output("git ls-tree", &mut list)
        .map_err(Error::Changes)?
        .is_empty()
    {
        return Ok(None);
    }
    let mut show = git(root);
    show.arg("show").arg(format!("{BASE}:{file}"));
    let text = repo::output("git show", &mut show).map_err(Error::Changes)?;
    Ok(Version::newest(&text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::register::Status;

    fn line(number: usize, kind: Kind, name: &str) -> Line {
        Line {
            number,
            status: Status::Active,
            kind,
            name: name.to_owned(),
            was: None,
        }
    }

    #[test]
    fn reads_module_names_by_the_agent_skills_rule() {
        let longest = "a".repeat(64);
        for name in ["a", "doctrina", "security-reviewer", "a1-b2", "9", &longest] {
            assert!(is_module_name(name), "{name:?}");
        }
        let too_long = "a".repeat(65);
        for name in [
            "",
            "-a",
            "a-",
            "a--b",
            "A",
            "a_b",
            "a.b",
            "a b",
            "a/b",
            "caf\u{e9}",
            &too_long,
        ] {
            assert!(!is_module_name(name), "{name:?}");
        }
    }

    #[test]
    fn reads_rust_files_with_lowercase_rust_names() {
        for path in [
            "mod.rs",
            "tools.rs",
            "secret_scan.rs",
            "tools/mod.rs",
            "a/b2/c_d.rs",
        ] {
            assert!(is_rust_file(path), "{path:?}");
        }
        for path in [
            ".rs",
            "mod.txt",
            "mod",
            "Mod.rs",
            "secret-scan.rs",
            "_a.rs",
            "1a.rs",
            "a.rs.rs",
            "tools/.rs",
            "Tools/mod.rs",
            "tools-a/mod.rs",
            "/mod.rs",
            "a//mod.rs",
            "notes.md",
        ] {
            assert!(!is_rust_file(path), "{path:?}");
        }
    }

    #[test]
    fn names_each_kind_of_module_with_its_folder() {
        assert_eq!(
            module_kinds().collect::<Vec<_>>(),
            [
                ("agent".to_owned(), "catalog/agents"),
                ("mcp-server".to_owned(), "catalog/mcp-servers"),
            ]
        );
    }

    #[test]
    fn finds_the_home_of_each_module_kind_and_none_for_the_others() {
        let folder = |kind| home_of(kind).map(|home| home.folder);
        assert_eq!(folder(Kind::Agent), Some("catalog/agents"));
        assert_eq!(folder(Kind::McpServer), Some("catalog/mcp-servers"));
        assert_eq!(folder(Kind::Rule), None);
        assert_eq!(folder(Kind::Skill), None);
    }

    #[test]
    fn finds_the_module_of_each_changed_file_that_is_installed() {
        let cases = [
            (
                "catalog/mcp-servers/doctrina/mod.rs",
                Some((Kind::McpServer, "doctrina")),
            ),
            (
                "catalog/agents/reviewer/agent.md",
                Some((Kind::Agent, "reviewer")),
            ),
            (
                "catalog/agents/reviewer/tools/README.md",
                Some((Kind::Agent, "reviewer")),
            ),
            ("catalog/mcp-servers/doctrina/README.md", None),
            ("catalog/mcp-servers/doctrina/CHANGELOG.md", None),
            ("catalog/mcp-servers/doctrina", None),
            ("catalog/mcp-servers-old/doctrina/mod.rs", None),
            ("catalog/doctrina/rules/rust.md", None),
            ("", None),
        ];
        for (path, module) in cases {
            assert_eq!(
                changed_module(path),
                module.map(|(kind, name)| (kind, name.to_owned())),
                "{path:?}"
            );
        }
    }

    #[test]
    fn writes_no_modules_as_an_empty_array() {
        let text = write(&[&line(1, Kind::Rule, "rust")]);
        assert_eq!(
            text,
            format!(
                "{LICENSE_HEADER}{PREAMBLE}\n/// Every module, in the order of their numbers.\n\
                 pub static MODULES: &[Module] = &[];\n"
            )
        );
    }

    #[test]
    fn writes_each_module_after_a_blank_line_and_short_arrays_on_one_line() {
        let lines = [
            line(1, Kind::Rule, "rust"),
            line(39, Kind::McpServer, "doctrina"),
            line(100, Kind::Agent, "security-reviewer"),
        ];
        let text = write(&lines.iter().collect::<Vec<_>>());
        let body = text
            .strip_prefix(&format!("{LICENSE_HEADER}{PREAMBLE}"))
            .unwrap();
        assert_eq!(
            body,
            "
#[path = \"../catalog/mcp-servers/doctrina/mod.rs\"]
pub(crate) mod m39;

#[path = \"../catalog/agents/security-reviewer/mod.rs\"]
pub(crate) mod m100;

/// Every module, in the order of their numbers.
pub static MODULES: &[Module] = &[m39::MODULE, m100::MODULE];
"
        );
    }

    #[test]
    fn writes_one_item_to_a_line_when_the_items_pass_the_array_width() {
        let array = |numbers: &[usize]| {
            let lines: Vec<Line> = numbers
                .iter()
                .map(|number| line(*number, Kind::McpServer, "a"))
                .collect();
            let text = write(&lines.iter().collect::<Vec<_>>());
            text.split_once("pub static MODULES").unwrap().1.to_owned()
        };
        // The items joined by `, ` take 60 columns, rustfmt's `array_width`, and then 61.
        assert_eq!(
            array(&[1000, 1001, 1002, 100_000]),
            ": &[Module] = &[m1000::MODULE, m1001::MODULE, m1002::MODULE, m100000::MODULE];\n"
        );
        assert_eq!(
            array(&[1000, 1001, 1002, 1_000_000]),
            ": &[Module] = &[\n    m1000::MODULE,\n    m1001::MODULE,\n    m1002::MODULE,\n    \
             m1000000::MODULE,\n];\n"
        );
    }

    #[test]
    fn cannot_compare_the_modules_outside_a_repository() {
        let dir = repo::TempDir::new("module-no-git");
        let error = unbumped(&dir.0, &Modules::new()).unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Changes(repo::CommandError::Failed {
                    command: "git diff",
                    ..
                })
            ),
            "{error:?}"
        );
        let error = base_version(&dir.0, "catalog/mcp-servers/doctrina").unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Changes(repo::CommandError::Failed {
                    command: "git ls-tree",
                    ..
                })
            ),
            "{error:?}"
        );
    }

    #[test]
    fn says_which_module_lacks_a_version_bump_and_how_to_give_it_one() {
        let unbumped = Unbumped {
            kind: Kind::McpServer,
            name: "doctrina".to_owned(),
            base: Version {
                major: 0,
                minor: 2,
                patch: 0,
            },
            now: Version {
                major: 0,
                minor: 1,
                patch: 3,
            },
        };
        assert_eq!(
            unbumped.to_string(),
            "mcp-server doctrina changed since origin/main but its version, 0.1.3, isn't above \
             0.2.0 there; raise it in its mod.rs and add a section for it at the head of its \
             CHANGELOG.md"
        );
    }
}
