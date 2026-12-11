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

//! A client's configuration file, such as `.mcp.json` or `.codex/config.toml`, and the edits
//! Agenticforge makes to the entries it owns there, such as one MCP server's.
//!
//! The file holds the user's own servers and settings too, so an edit changes only the entry at
//! its [`ConfigKey`], and only when that entry holds what the edit expects ([`Holds`]): nothing,
//! for an entry Agenticforge adds, or the [hash](Fields::hash) of what Agenticforge wrote, for one
//! it replaces or removes. A JSON file is written again from its parsed tree, which keeps every
//! member but normalizes the whitespace; a TOML file changes only in the bytes of the table it
//! edits ("JSON" and "TOML" in `docs/subsystems/formats.md`).

use std::fmt;
use std::path::Path;

use super::RelPath;
use super::hash::fnv1a;
use crate::formats::json::{self, Number};
use crate::formats::toml::{self, Array, ValueKind};

/// The fewest names a [`ConfigKey`] has: a table or an object, and the entry in it.
const MIN_KEY_PARTS: usize = 2;

/// The format of a client's configuration file, which its extension gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConfigFormat {
    /// JSON, RFC 8259, for a file whose extension is `json`, in any case.
    Json,
    /// TOML 1.1, for a file whose extension is `toml`, in any case.
    Toml,
}

impl ConfigFormat {
    /// The format of the file at `path`, from its extension, or `None` for any other file.
    #[must_use]
    pub fn of(path: &RelPath) -> Option<Self> {
        Self::of_name(path.file_name())
    }

    /// The format of the file whose name, or path, is `name`, from its extension, or `None` for
    /// any other file.
    #[must_use]
    pub fn of_name(name: &str) -> Option<Self> {
        let extension = Path::new(name).extension()?;
        if extension.eq_ignore_ascii_case("json") {
            Some(Self::Json)
        } else if extension.eq_ignore_ascii_case("toml") {
            Some(Self::Toml)
        } else {
            None
        }
    }

    /// The format's name, as an error message gives it.
    const fn name(self) -> &'static str {
        match self {
            Self::Json => "JSON",
            Self::Toml => "TOML",
        }
    }
}

/// Where an entry is in a configuration file: the names of the tables or objects from the top
/// of the file down to the entry, such as `mcpServers.doctrina`.
///
/// It has at least two names, each one or more of the ASCII letters, the digits, `_`, and `-`, so
/// it is written with `.` between them and read back the same way, and it never looks like a
/// hash in the record of installed entries.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConfigKey {
    /// The names of the tables or objects above the entry, from the top of the file down.
    parents: Vec<String>,
    /// The entry's own name.
    last: String,
}

impl ConfigKey {
    /// The key with these names, or `None` when there are fewer than two or a name holds anything
    /// but the ASCII letters, the digits, `_`, and `-`.
    #[must_use]
    pub fn new(names: &[&str]) -> Option<Self> {
        if names.len() < MIN_KEY_PARTS || !names.iter().all(|name| is_name(name)) {
            return None;
        }
        let (last, parents) = names.split_last()?;
        Some(Self {
            parents: parents.iter().map(|&name| name.to_owned()).collect(),
            last: (*last).to_owned(),
        })
    }

    /// Reads a key written with `.` between its names, as [`fmt::Display`] writes it, or returns
    /// `None` when it isn't one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::new(&text.split('.').collect::<Vec<_>>())
    }

    /// The names, from the top of the file down to the entry's own.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.parents
            .iter()
            .map(String::as_str)
            .chain([self.last.as_str()])
    }
}

impl fmt::Display for ConfigKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.names().collect::<Vec<_>>().join("."))
    }
}

/// Whether `name` is one or more of the ASCII letters, the digits, `_`, and `-`.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// The fields of an entry that Agenticforge writes, in the order it writes them: in JSON an
/// object's members, and in TOML a table's keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields(Vec<(&'static str, Field)>);

/// The value of one of an entry's [`Fields`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// A string, such as a server's `command`.
    Text(String),
    /// A list of strings, such as a server's `args`.
    List(Vec<String>),
}

impl Fields {
    /// The fields `fields`, in their order.
    #[must_use]
    pub const fn new(fields: Vec<(&'static str, Field)>) -> Self {
        Self(fields)
    }

    /// Each field's name and value, in order.
    #[must_use]
    pub fn fields(&self) -> &[(&'static str, Field)] {
        &self.0
    }

    /// The text of the field `name`, if it is a string.
    #[must_use]
    pub fn text(&self, name: &str) -> Option<&str> {
        self.0.iter().find_map(|(field, value)| match value {
            Field::Text(text) if *field == name => Some(text.as_str()),
            Field::Text(_) | Field::List(_) => None,
        })
    }

    /// The items of the field `name`, if it is a list.
    #[must_use]
    pub fn list(&self, name: &str) -> Option<&[String]> {
        self.0.iter().find_map(|(field, value)| match value {
            Field::List(items) if *field == name => Some(items.as_slice()),
            Field::Text(_) | Field::List(_) => None,
        })
    }

    /// The hash the record of installed entries keeps of the entry: the 64-bit FNV-1a hash of its
    /// value written as compact JSON. An entry read back from a configuration file has the same
    /// hash, in either format, while it holds these fields in this order.
    #[must_use]
    pub fn hash(&self) -> u64 {
        hash_json(&self.to_json())
    }

    /// The fields as a JSON object.
    fn to_json(&self) -> json::Value {
        let member = |(name, field): &(&str, Field)| {
            let value = match field {
                Field::Text(text) => json::Value::String(text.clone()),
                Field::List(items) => {
                    json::Value::Array(items.iter().cloned().map(json::Value::String).collect())
                }
            };
            ((*name).to_owned(), value)
        };
        json::Value::Object(self.0.iter().map(member).collect())
    }

    /// The fields as the entries of a TOML table.
    fn to_toml(&self) -> Vec<(&'static str, ValueKind)> {
        let entry = |(name, field): &(&'static str, Field)| {
            let value = match field {
                Field::Text(text) => ValueKind::String(text.clone()),
                Field::List(items) => ValueKind::Array(Array::new(
                    items
                        .iter()
                        .map(|item| ValueKind::String(item.clone()).into())
                        .collect(),
                )),
            };
            (*name, value)
        };
        self.0.iter().map(entry).collect()
    }
}

/// What the entry at an edit's key must hold before the edit changes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Holds {
    /// Nothing: the edit adds the entry.
    Nothing,
    /// The entry whose [hash](Fields::hash) is this value: what Agenticforge wrote. Anything else
    /// means someone changed the entry since.
    Hash(u64),
    /// Anything, or nothing: the user agreed to replace or remove the entry, at the prompt or
    /// with `--force`.
    Anything,
}

/// One edit to an entry in a configuration file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigEdit {
    /// Puts `fields` at `key`, as a JSON object or a TOML table, if the entry there holds what
    /// `holds` says. The objects or tables above it are made when they are missing.
    Set {
        /// Where the entry goes.
        key: ConfigKey,
        /// What it holds afterward.
        fields: Fields,
        /// What it must hold now.
        holds: Holds,
    },
    /// Removes the entry at `key`, if it holds what `holds` says. The objects or tables above it
    /// stay in a JSON file, even when it leaves them empty; in a TOML file, a table that only
    /// held it goes with it, as [`toml::Document::remove_table`] does.
    Remove {
        /// The entry to remove.
        key: ConfigKey,
        /// What it must hold now: [`Holds::Hash`] or [`Holds::Anything`]. With [`Holds::Nothing`],
        /// the edit is always refused.
        holds: Holds,
    },
    /// Adds `item` to the list of strings at `key` in a JSON file, unless it is there already.
    /// When nothing is at `key`, the list becomes `missing`, and a string there becomes a list of
    /// that string and `item`. Only JSON files have such an edit.
    AddItem {
        /// Where the list is.
        key: ConfigKey,
        /// The string to add.
        item: &'static str,
        /// The list to write when there is none, which holds `item`.
        missing: &'static [&'static str],
    },
}

impl ConfigEdit {
    /// The key of the entry the edit changes.
    #[must_use]
    pub const fn key(&self) -> &ConfigKey {
        match self {
            Self::Set { key, .. } | Self::Remove { key, .. } | Self::AddItem { key, .. } => key,
        }
    }
}

/// A client's configuration file, read, which edits change in memory.
#[derive(Clone, Debug)]
pub struct Config(Document);

/// A configuration file's tree, in its format.
#[derive(Clone, Debug)]
enum Document {
    /// A JSON file, whose top level is an object.
    Json(json::Value),
    /// A TOML file.
    Toml(toml::Document),
}

impl Config {
    /// Reads `text`, a file in `format`, or starts an empty one when `text` is `None`: a JSON
    /// object with no members, or a TOML file with no tables.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::Json`] or [`ConfigError::Toml`] when `text` isn't in `format`, and
    /// [`ConfigError::NotAnObject`] for a JSON file whose top level isn't an object.
    pub fn parse(format: ConfigFormat, text: Option<&str>) -> Result<Self, ConfigError> {
        let text = text.unwrap_or_default();
        match format {
            ConfigFormat::Json if text.is_empty() => {
                Ok(Self(Document::Json(json::Value::Object(Vec::new()))))
            }
            ConfigFormat::Json => match json::parse(text.as_bytes()).map_err(ConfigError::Json)? {
                value @ json::Value::Object(_) => Ok(Self(Document::Json(value))),
                _ => Err(ConfigError::NotAnObject),
            },
            ConfigFormat::Toml => toml::Document::parse(text.as_bytes())
                .map(|document| Self(Document::Toml(document)))
                .map_err(ConfigError::Toml),
        }
    }

    /// The [hash](Fields::hash) of the entry at `key`, or `None` when there is none, or when
    /// something on the way to it isn't a JSON object or a TOML table.
    #[must_use]
    pub fn hash_at(&self, key: &ConfigKey) -> Option<u64> {
        match &self.0 {
            Document::Json(root) => json_get(root, key).map(hash_json),
            Document::Toml(document) => document
                .get(&key.names().collect::<Vec<_>>())
                .map(|value| hash_json(&toml_to_json(value))),
        }
    }

    /// Whether making `edit` would change the file. Only an [`ConfigEdit::AddItem`] whose item is
    /// there already, in the list or as the string at its key, changes nothing.
    #[must_use]
    pub fn changes(&self, edit: &ConfigEdit) -> bool {
        match edit {
            ConfigEdit::AddItem { key, item, .. } => !self.lists(key, item),
            ConfigEdit::Set { .. } | ConfigEdit::Remove { .. } => true,
        }
    }

    /// Whether `item` is at `key` in a JSON file: in the list of strings there, or as the string
    /// there.
    fn lists(&self, key: &ConfigKey, item: &str) -> bool {
        let Document::Json(root) = &self.0 else {
            return false;
        };
        match json_get(root, key) {
            Some(json::Value::String(text)) => text == item,
            Some(json::Value::Array(items)) => items
                .iter()
                .any(|value| matches!(value, json::Value::String(text) if text == item)),
            _ => false,
        }
    }

    /// Makes `edit`, if the entry at its key holds what the edit expects. The file is unchanged
    /// after an error.
    ///
    /// # Errors
    ///
    /// - [`EntryProblem::Exists`] when an entry is where [`Holds::Nothing`] expects none.
    /// - [`EntryProblem::Missing`] when no entry is where [`Holds::Hash`] expects one, or where
    ///   [`ConfigEdit::Remove`] removes one.
    /// - [`EntryProblem::Changed`] when the entry's hash isn't the one [`Holds::Hash`] expects.
    /// - [`EntryProblem::WrongType`] when something on the way to the key isn't a JSON object, or
    ///   what is at the key of [`ConfigEdit::AddItem`] isn't a string or a list of strings.
    /// - [`EntryProblem::Unsupported`] for [`ConfigEdit::AddItem`] in a TOML file.
    /// - [`EntryProblem::Toml`] when the TOML edit is refused, for example for a table with no
    ///   header of its own.
    pub fn edit(&mut self, edit: &ConfigEdit) -> Result<(), EntryProblem> {
        match edit {
            ConfigEdit::Set { key, holds, .. } | ConfigEdit::Remove { key, holds } => {
                check_holds(
                    self.hash_at(key),
                    *holds,
                    matches!(edit, ConfigEdit::Remove { .. }),
                )?;
            }
            ConfigEdit::AddItem { .. } => {}
        }
        match &mut self.0 {
            Document::Json(root) => edit_json(root, edit),
            Document::Toml(document) => edit_toml(document, edit),
        }
    }

    /// The file's text: JSON written with two spaces of indentation and a line break at the end,
    /// or TOML with only the edited tables changed.
    #[must_use]
    pub fn into_text(self) -> String {
        match self.0 {
            Document::Json(root) => json::to_string_pretty(&root),
            Document::Toml(document) => document.into_string(),
        }
    }
}

/// Checks that `found`, the hash of the entry at an edit's key or `None` for no entry, is what
/// `holds` expects. A removal needs an entry to remove.
fn check_holds(found: Option<u64>, holds: Holds, removes: bool) -> Result<(), EntryProblem> {
    match (found, holds) {
        (None, Holds::Nothing | Holds::Anything) if !removes => Ok(()),
        (None, _) => Err(EntryProblem::Missing),
        (Some(_), Holds::Nothing) => Err(EntryProblem::Exists),
        (Some(_), Holds::Anything) => Ok(()),
        (Some(found), Holds::Hash(hash)) if found == hash => Ok(()),
        (Some(_), Holds::Hash(_)) => Err(EntryProblem::Changed),
    }
}

/// The hash of a JSON value, written as compact JSON.
fn hash_json(value: &json::Value) -> u64 {
    fnv1a(json::to_string_compact(value).as_bytes())
}

/// The value at `key` under `root`, or `None` when a step is missing or isn't an object.
fn json_get<'a>(root: &'a json::Value, key: &ConfigKey) -> Option<&'a json::Value> {
    key.names().try_fold(root, |value, name| match value {
        json::Value::Object(_) => value.get(name),
        _ => None,
    })
}

/// A TOML value as the JSON value its hash is taken from: a string as a string, a number as a
/// number, a date or time as the string TOML writes for it, a float that JSON can't hold, such as
/// `nan`, as the string Rust writes for it, and arrays and tables as arrays and objects, in their
/// order. It recurses once for each level, which the parser's depth limit bounds.
fn toml_to_json(value: &toml::Value) -> json::Value {
    match &value.kind {
        ValueKind::String(text) => json::Value::String(text.clone()),
        ValueKind::Integer(number) => json::Value::from(*number),
        ValueKind::Float(number) => Number::from_f64(*number).map_or_else(
            || json::Value::String(number.to_string()),
            json::Value::Number,
        ),
        ValueKind::Boolean(value) => json::Value::Bool(*value),
        ValueKind::Datetime(datetime) => json::Value::String(datetime.to_string()),
        ValueKind::Array(array) => {
            json::Value::Array(array.items().iter().map(toml_to_json).collect())
        }
        ValueKind::Table(table) => json::Value::Object(
            table
                .entries()
                .iter()
                .map(|(key, value)| (key.name.clone(), toml_to_json(value)))
                .collect(),
        ),
    }
}

/// Makes `edit` in the JSON file whose top level is `root`. The entry's hash was checked.
fn edit_json(root: &mut json::Value, edit: &ConfigEdit) -> Result<(), EntryProblem> {
    let key = edit.key();
    let last = key.last.as_str();
    // The edit is made on a copy, so the file is unchanged after an error.
    let mut edited = root.clone();
    let members = json_members(&mut edited, &key.parents)?;
    match edit {
        ConfigEdit::Set { fields, .. } => put(members, last, fields.to_json()),
        ConfigEdit::Remove { .. } => members.retain(|(name, _)| name != last),
        ConfigEdit::AddItem { item, missing, .. } => {
            let listed = match members.iter().find(|(name, _)| name == last) {
                None => missing.iter().map(|&text| text.to_owned()).collect(),
                Some((_, json::Value::String(text))) if text == item => return Ok(()),
                Some((_, json::Value::String(text))) => vec![text.clone(), (*item).to_owned()],
                Some((_, json::Value::Array(items))) => {
                    let mut listed = Vec::with_capacity(items.len().saturating_add(1));
                    for value in items {
                        let json::Value::String(text) = value else {
                            return Err(EntryProblem::WrongType);
                        };
                        listed.push(text.clone());
                    }
                    if listed.iter().any(|text| text == item) {
                        return Ok(());
                    }
                    listed.push((*item).to_owned());
                    listed
                }
                Some(_) => return Err(EntryProblem::WrongType),
            };
            put(
                members,
                last,
                json::Value::Array(listed.into_iter().map(json::Value::String).collect()),
            );
        }
    }
    *root = edited;
    Ok(())
}

/// The members of the object at `parents` under `root`, making each object on the way that is
/// missing. A removal finds every one there, since it found the entry.
fn json_members<'a>(
    root: &'a mut json::Value,
    parents: &[String],
) -> Result<&'a mut Vec<(String, json::Value)>, EntryProblem> {
    let json::Value::Object(top) = root else {
        return Err(EntryProblem::WrongType);
    };
    let mut members = top;
    for name in parents {
        let current = members;
        let index = if let Some(index) = current.iter().position(|(member, _)| member == name) {
            index
        } else {
            current.push((name.clone(), json::Value::Object(Vec::new())));
            current.len().saturating_sub(1)
        };
        match current.get_mut(index) {
            Some((_, json::Value::Object(inner))) => members = inner,
            _ => return Err(EntryProblem::WrongType),
        }
    }
    Ok(members)
}

/// Puts `value` under `name` in `members`: in the place of the member of that name, or last.
fn put(members: &mut Vec<(String, json::Value)>, name: &str, value: json::Value) {
    match members.iter_mut().find(|(member, _)| member == name) {
        Some((_, old)) => *old = value,
        None => members.push((name.to_owned(), value)),
    }
}

/// Makes `edit` in a TOML file. The entry's hash was checked.
fn edit_toml(document: &mut toml::Document, edit: &ConfigEdit) -> Result<(), EntryProblem> {
    let path: Vec<&str> = edit.key().names().collect();
    match edit {
        ConfigEdit::Set { fields, .. } if document.get(&path).is_some() => {
            document.replace_table(&path, &fields.to_toml())
        }
        ConfigEdit::Set { fields, .. } => document.add_table(&path, &fields.to_toml()),
        ConfigEdit::Remove { .. } => document.remove_table(&path),
        ConfigEdit::AddItem { .. } => return Err(EntryProblem::Unsupported),
    }
    .map_err(EntryProblem::Toml)
}

/// Why a client's configuration file couldn't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigError {
    /// The path names neither a `.json` nor a `.toml` file.
    UnknownFormat,
    /// The file isn't JSON that Agenticforge can rewrite, for example because it has comments.
    Json(json::Error),
    /// The file isn't TOML.
    Toml(toml::Error),
    /// The file is JSON, but its top level isn't an object.
    NotAnObject,
}

impl ConfigError {
    /// The format the file was read as, if one was.
    const fn format(&self) -> Option<ConfigFormat> {
        match self {
            Self::UnknownFormat => None,
            Self::Json(_) | Self::NotAnObject => Some(ConfigFormat::Json),
            Self::Toml(_) => Some(ConfigFormat::Toml),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self, self.format()) {
            (Self::NotAnObject, _) => f.write_str("its top level isn't a JSON object"),
            (_, Some(format)) => write!(f, "it isn't {} that Agenticforge can edit", format.name()),
            (_, None) => f.write_str("its name ends with neither `.json` nor `.toml`"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Toml(error) => Some(error),
            Self::UnknownFormat | Self::NotAnObject => None,
        }
    }
}

/// Why an edit to an entry in a configuration file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EntryProblem {
    /// An entry is where the edit adds one.
    Exists,
    /// No entry is where the edit replaces or removes one.
    Missing,
    /// The entry doesn't hold what Agenticforge wrote anymore.
    Changed,
    /// Something on the way to the key isn't a JSON object, or what is at the key of an
    /// [`ConfigEdit::AddItem`] isn't a string or a list of strings.
    WrongType,
    /// The edit is [`ConfigEdit::AddItem`], which a TOML file doesn't have.
    Unsupported,
    /// The TOML edit was refused.
    Toml(toml::Error),
}

impl fmt::Display for EntryProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Exists => "is there already, and Agenticforge didn't write it",
            Self::Missing => "isn't there anymore",
            Self::Changed => "changed since Agenticforge wrote it",
            Self::WrongType => {
                "holds a value of another type than Agenticforge needs, or a key above it does"
            }
            Self::Unsupported => "can't be edited that way in a TOML file",
            Self::Toml(_) => "can't be edited without changing the file around it",
        })
    }
}

impl std::error::Error for EntryProblem {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Toml(error) => Some(error),
            Self::Exists | Self::Missing | Self::Changed | Self::WrongType | Self::Unsupported => {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key of the server `name` in `.mcp.json`.
    fn server_key(name: &str) -> ConfigKey {
        ConfigKey::new(&["mcpServers", name]).unwrap()
    }

    /// The fields of an entry that runs `agenticforge mcp <name>`.
    fn server(name: &str) -> Fields {
        Fields::new(vec![
            ("command", Field::Text("agenticforge".to_owned())),
            ("args", Field::List(vec!["mcp".to_owned(), name.to_owned()])),
        ])
    }

    fn set(name: &str, holds: Holds) -> ConfigEdit {
        ConfigEdit::Set {
            key: server_key(name),
            fields: server(name),
            holds,
        }
    }

    fn remove(name: &str, holds: Holds) -> ConfigEdit {
        ConfigEdit::Remove {
            key: server_key(name),
            holds,
        }
    }

    /// The edit that adds `AGENTS.md` to Gemini CLI's `context.fileName`.
    fn add_item() -> ConfigEdit {
        ConfigEdit::AddItem {
            key: ConfigKey::new(&["context", "fileName"]).unwrap(),
            item: "AGENTS.md",
            missing: &["AGENTS.md", "GEMINI.md"],
        }
    }

    fn json(text: &str) -> Config {
        Config::parse(ConfigFormat::Json, Some(text)).unwrap()
    }

    fn toml(text: &str) -> Config {
        Config::parse(ConfigFormat::Toml, Some(text)).unwrap()
    }

    /// The text of `config` after `edit`, which must succeed.
    fn edited(mut config: Config, edit: &ConfigEdit) -> String {
        config.edit(edit).unwrap();
        config.into_text()
    }

    /// The problem `edit` meets in `config`, and the text of `config` after it.
    fn refused(mut config: Config, edit: &ConfigEdit) -> (EntryProblem, String) {
        let problem = config.edit(edit).unwrap_err();
        (problem, config.into_text())
    }

    const DOCTRINA_JSON: &str = "{\n  \"mcpServers\": {\n    \"doctrina\": {\n      \
                                 \"command\": \"agenticforge\",\n      \"args\": [\n        \
                                 \"mcp\",\n        \"doctrina\"\n      ]\n    }\n  }\n}\n";

    #[test]
    fn the_format_comes_from_the_extension_in_any_case() {
        for (name, format) in [
            (".mcp.json", Some(ConfigFormat::Json)),
            (".gemini/settings.Json", Some(ConfigFormat::Json)),
            (".codex/config.toml", Some(ConfigFormat::Toml)),
            ("config.TOML", Some(ConfigFormat::Toml)),
            ("config.yaml", None),
            ("json", None),
            (".json", None),
            ("a.json/b", None),
            ("", None),
        ] {
            assert_eq!(ConfigFormat::of_name(name), format, "{name:?}");
        }
        let path = RelPath::fixed(".codex/config.toml").unwrap();
        assert_eq!(ConfigFormat::of(&path), Some(ConfigFormat::Toml));
    }

    #[test]
    fn a_key_has_two_or_more_names_of_letters_digits_underscores_and_hyphens() {
        let key = ConfigKey::new(&["mcp_servers", "Doc-trina_2"]).unwrap();
        assert_eq!(key.to_string(), "mcp_servers.Doc-trina_2");
        assert_eq!(ConfigKey::parse("mcp_servers.Doc-trina_2"), Some(key));
        let key = ConfigKey::parse("a.b.c").unwrap();
        assert_eq!(key.names().collect::<Vec<_>>(), ["a", "b", "c"]);
        for names in [
            &[][..],
            &["a"],
            &["a", ""],
            &["a", "b c"],
            &["a", "é"],
            &["a.b", "c"],
        ] {
            assert_eq!(ConfigKey::new(names), None, "{names:?}");
        }
        for text in ["", "a", "a.", ".a", "a..b", "a.b.", "a.b$", "a.\"b\""] {
            assert_eq!(ConfigKey::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn fields_give_a_text_or_a_list_by_its_name() {
        let fields = server("doctrina");
        assert_eq!(fields.fields().len(), 2);
        assert_eq!(fields.text("command"), Some("agenticforge"));
        assert_eq!(
            fields.list("args"),
            Some(&["mcp".to_owned(), "doctrina".to_owned()][..])
        );
        assert_eq!(fields.text("args"), None);
        assert_eq!(fields.list("command"), None);
        assert_eq!(fields.text("env"), None);
        assert_eq!(fields.list("env"), None);
    }

    #[test]
    fn the_hash_is_that_of_the_compact_json_and_the_same_read_back_in_either_format() {
        let hash = server("doctrina").hash();
        assert_eq!(
            hash,
            fnv1a(br#"{"command":"agenticforge","args":["mcp","doctrina"]}"#)
        );
        let edit = set("doctrina", Holds::Nothing);
        let written = json(&edited(
            Config::parse(ConfigFormat::Json, None).unwrap(),
            &edit,
        ));
        assert_eq!(written.hash_at(&server_key("doctrina")), Some(hash));
        let key = ConfigKey::parse("mcp_servers.doctrina").unwrap();
        let edit = ConfigEdit::Set {
            key: key.clone(),
            fields: server("doctrina"),
            holds: Holds::Nothing,
        };
        let written = toml(&edited(
            Config::parse(ConfigFormat::Toml, None).unwrap(),
            &edit,
        ));
        assert_eq!(written.hash_at(&key), Some(hash));
    }

    #[test]
    fn a_toml_value_of_each_kind_hashes_as_its_json() {
        let config = toml(
            "[a.b]\ns = \"x\"\ni = -3\nf = 2.5\nn = nan\np = inf\nt = true\n\
             d = 1979-05-27T07:32:00Z\nl = [1, \"x\"]\no = { k = \"v\" }\n",
        );
        let json = r#"{"s":"x","i":-3,"f":2.5,"n":"NaN","p":"inf","t":true,"d":"1979-05-27T07:32:00Z","l":[1,"x"],"o":{"k":"v"}}"#;
        assert_eq!(
            config.hash_at(&ConfigKey::parse("a.b").unwrap()),
            Some(fnv1a(json.as_bytes()))
        );
    }

    #[test]
    fn no_hash_where_a_name_is_missing_or_on_the_way_through_something_else() {
        let config = json(r#"{"mcpServers": {"a": 1}, "list": [{"b": 2}]}"#);
        assert_eq!(config.hash_at(&server_key("b")), None);
        assert_eq!(
            config.hash_at(&ConfigKey::parse("mcpServers.a.b").unwrap()),
            None
        );
        assert_eq!(config.hash_at(&ConfigKey::parse("list.b").unwrap()), None);
        assert_eq!(config.hash_at(&server_key("a")), Some(fnv1a(b"1")));
        let config = toml("x = 1\n[t]\ny = 2\n");
        assert_eq!(config.hash_at(&ConfigKey::parse("x.y").unwrap()), None);
        assert_eq!(config.hash_at(&ConfigKey::parse("t.z").unwrap()), None);
        assert_eq!(
            config.hash_at(&ConfigKey::parse("t.y").unwrap()),
            Some(fnv1a(b"2"))
        );
    }

    #[test]
    fn reads_an_empty_or_missing_json_file_as_an_empty_object() {
        for text in [None, Some("")] {
            let config = Config::parse(ConfigFormat::Json, text).unwrap();
            assert_eq!(config.into_text(), "{}\n");
        }
        assert_eq!(
            Config::parse(ConfigFormat::Toml, None).unwrap().into_text(),
            ""
        );
    }

    #[test]
    fn refuses_json_with_comments_or_whose_top_level_is_not_an_object() {
        let error = Config::parse(ConfigFormat::Json, Some("{ // note\n}")).unwrap_err();
        assert!(matches!(error, ConfigError::Json(_)), "{error:?}");
        assert_eq!(
            error.to_string(),
            "it isn't JSON that Agenticforge can edit"
        );
        assert!(std::error::Error::source(&error).is_some());
        for text in ["[]", "1", "\"x\"", "null"] {
            assert_eq!(
                Config::parse(ConfigFormat::Json, Some(text)).unwrap_err(),
                ConfigError::NotAnObject,
                "{text}"
            );
        }
        assert_eq!(
            ConfigError::NotAnObject.to_string(),
            "its top level isn't a JSON object"
        );
        assert!(std::error::Error::source(&ConfigError::NotAnObject).is_none());
    }

    #[test]
    fn refuses_toml_that_does_not_parse() {
        let error = Config::parse(ConfigFormat::Toml, Some("[a]\n[a]\n")).unwrap_err();
        assert!(matches!(error, ConfigError::Toml(_)), "{error:?}");
        assert_eq!(
            error.to_string(),
            "it isn't TOML that Agenticforge can edit"
        );
        assert!(std::error::Error::source(&error).is_some());
    }

    #[test]
    fn an_unknown_format_says_which_extensions_it_reads() {
        let error = ConfigError::UnknownFormat;
        assert_eq!(
            error.to_string(),
            "its name ends with neither `.json` nor `.toml`"
        );
        assert!(std::error::Error::source(&error).is_none());
    }

    #[test]
    fn set_adds_an_entry_and_the_objects_above_it_to_json() {
        let config = Config::parse(ConfigFormat::Json, None).unwrap();
        assert_eq!(
            edited(config, &set("doctrina", Holds::Nothing)),
            DOCTRINA_JSON
        );
    }

    #[test]
    fn set_replaces_a_json_entry_in_its_place_and_keeps_the_other_members() {
        let config = json(
            r#"{"before": 1.5e3, "mcpServers": {"a": {"command": "a"}, "doctrina": {"command": "old"}, "b": [true, null]}}"#,
        );
        let old = fnv1a(br#"{"command":"old"}"#);
        let text = edited(config, &set("doctrina", Holds::Hash(old)));
        let expected = json(
            r#"{"before": 1.5e3, "mcpServers": {"a": {"command": "a"}, "doctrina": {"command": "agenticforge", "args": ["mcp", "doctrina"]}, "b": [true, null]}}"#,
        );
        assert_eq!(text, expected.into_text());
    }

    #[test]
    fn remove_leaves_the_json_objects_above_the_entry() {
        let config = json(DOCTRINA_JSON);
        let hash = server("doctrina").hash();
        assert_eq!(
            edited(config, &remove("doctrina", Holds::Hash(hash))),
            "{\n  \"mcpServers\": {}\n}\n"
        );
    }

    #[test]
    fn each_edit_checks_what_the_entry_holds_and_leaves_the_file_as_it_was_on_a_refusal() {
        let hash = server("doctrina").hash();
        let other = hash.wrapping_add(1);
        let cases = [
            (set("doctrina", Holds::Nothing), EntryProblem::Exists),
            (set("doctrina", Holds::Hash(other)), EntryProblem::Changed),
            (remove("doctrina", Holds::Nothing), EntryProblem::Exists),
            (
                remove("doctrina", Holds::Hash(other)),
                EntryProblem::Changed,
            ),
            (set("roadmap", Holds::Hash(hash)), EntryProblem::Missing),
            (remove("roadmap", Holds::Hash(hash)), EntryProblem::Missing),
            (remove("roadmap", Holds::Nothing), EntryProblem::Missing),
            (remove("roadmap", Holds::Anything), EntryProblem::Missing),
        ];
        for (edit, problem) in cases {
            assert_eq!(
                refused(json(DOCTRINA_JSON), &edit),
                (problem, DOCTRINA_JSON.to_owned()),
                "{edit:?}"
            );
        }
        // An entry the user agreed to replace or remove goes whatever it holds.
        for edit in [
            set("doctrina", Holds::Anything),
            set("roadmap", Holds::Anything),
            remove("doctrina", Holds::Anything),
            set("doctrina", Holds::Hash(hash)),
        ] {
            assert!(json(DOCTRINA_JSON).edit(&edit).is_ok(), "{edit:?}");
        }
    }

    #[test]
    fn set_refuses_a_json_key_through_something_other_than_an_object() {
        let text = "{\n  \"mcpServers\": []\n}\n";
        assert_eq!(
            refused(json(text), &set("doctrina", Holds::Nothing)),
            (EntryProblem::WrongType, text.to_owned())
        );
    }

    #[test]
    fn an_edit_to_json_whose_top_level_is_not_an_object_is_a_wrong_type() {
        // `Config::parse` refuses such a file, so only `edit_json` itself can meet one.
        let mut root = json::Value::Array(Vec::new());
        let before = root.clone();
        assert_eq!(
            edit_json(&mut root, &set("doctrina", Holds::Nothing)),
            Err(EntryProblem::WrongType)
        );
        assert_eq!(root, before);
    }

    #[test]
    fn add_item_writes_the_missing_list_or_adds_the_item_to_what_is_there() {
        let cases = [
            (
                "{}",
                r#"{"context": {"fileName": ["AGENTS.md", "GEMINI.md"]}}"#,
            ),
            (
                r#"{"context": {"fileName": "GEMINI.md"}}"#,
                r#"{"context": {"fileName": ["GEMINI.md", "AGENTS.md"]}}"#,
            ),
            (
                r#"{"context": {"other": 1, "fileName": ["CONTEXT.md"]}, "x": 2}"#,
                r#"{"context": {"other": 1, "fileName": ["CONTEXT.md", "AGENTS.md"]}, "x": 2}"#,
            ),
            (
                r#"{"context": {"fileName": []}}"#,
                r#"{"context": {"fileName": ["AGENTS.md"]}}"#,
            ),
        ];
        for (before, after) in cases {
            let config = json(before);
            assert!(config.changes(&add_item()), "{before}");
            assert_eq!(
                edited(config, &add_item()),
                json(after).into_text(),
                "{before}"
            );
        }
    }

    #[test]
    fn add_item_changes_nothing_when_the_item_is_there() {
        for text in [
            r#"{"context": {"fileName": "AGENTS.md"}}"#,
            r#"{"context": {"fileName": ["GEMINI.md", "AGENTS.md"]}}"#,
        ] {
            let config = json(text);
            assert!(!config.changes(&add_item()), "{text}");
            assert_eq!(
                edited(config, &add_item()),
                json(text).into_text(),
                "{text}"
            );
        }
    }

    #[test]
    fn add_item_refuses_a_value_that_is_not_a_string_or_a_list_of_strings() {
        for text in [
            r#"{"context": {"fileName": 1}}"#,
            r#"{"context": {"fileName": ["GEMINI.md", 2]}}"#,
            r#"{"context": "GEMINI.md"}"#,
        ] {
            let config = json(text);
            assert!(config.changes(&add_item()), "{text}");
            assert_eq!(
                refused(config, &add_item()),
                (EntryProblem::WrongType, json(text).into_text()),
                "{text}"
            );
        }
    }

    const CODEX: &str = "model = \"x\" # a comment\n\n[mcp_servers.issues]\ncommand = \"issues\"\n\n\
                         [profiles.fast]\nmodel = \"y\"\n";

    fn codex_key(name: &str) -> ConfigKey {
        ConfigKey::new(&["mcp_servers", name]).unwrap()
    }

    fn codex_set(name: &str, holds: Holds) -> ConfigEdit {
        ConfigEdit::Set {
            key: codex_key(name),
            fields: server(name),
            holds,
        }
    }

    #[test]
    fn set_adds_a_toml_table_after_the_others_under_its_parent() {
        assert_eq!(
            edited(toml(CODEX), &codex_set("doctrina", Holds::Nothing)),
            "model = \"x\" # a comment\n\n[mcp_servers.issues]\ncommand = \"issues\"\n\n\
             [mcp_servers.doctrina]\ncommand = \"agenticforge\"\nargs = [\"mcp\", \"doctrina\"]\n\n\
             [profiles.fast]\nmodel = \"y\"\n"
        );
    }

    #[test]
    fn set_replaces_a_toml_table_and_remove_takes_it_out() {
        let added = edited(toml(CODEX), &codex_set("doctrina", Holds::Nothing));
        let hash = server("doctrina").hash();
        let edit = ConfigEdit::Set {
            key: codex_key("doctrina"),
            fields: Fields::new(vec![("command", Field::Text("new".to_owned()))]),
            holds: Holds::Hash(hash),
        };
        let replaced = edited(toml(&added), &edit);
        assert_eq!(
            replaced,
            added.replace(
                "command = \"agenticforge\"\nargs = [\"mcp\", \"doctrina\"]\n",
                "command = \"new\"\n"
            )
        );
        let edit = ConfigEdit::Remove {
            key: codex_key("doctrina"),
            holds: Holds::Hash(hash),
        };
        assert_eq!(edited(toml(&added), &edit), CODEX);
    }

    #[test]
    fn a_toml_edit_checks_what_the_entry_holds() {
        let added = edited(toml(CODEX), &codex_set("doctrina", Holds::Nothing));
        assert_eq!(
            refused(toml(&added), &codex_set("doctrina", Holds::Nothing)),
            (EntryProblem::Exists, added.clone())
        );
        assert_eq!(
            refused(toml(CODEX), &codex_set("doctrina", Holds::Hash(1))),
            (EntryProblem::Missing, CODEX.to_owned())
        );
    }

    #[test]
    fn add_item_is_unsupported_in_toml() {
        let config = toml(CODEX);
        assert!(config.changes(&add_item()));
        assert_eq!(
            refused(config, &add_item()),
            (EntryProblem::Unsupported, CODEX.to_owned())
        );
    }

    #[test]
    fn a_toml_edit_the_document_refuses_is_a_toml_problem() {
        let text = "mcp_servers = { issues = { command = \"issues\" } }\n";
        let (problem, after) = refused(toml(text), &codex_set("doctrina", Holds::Nothing));
        assert!(matches!(problem, EntryProblem::Toml(_)), "{problem:?}");
        assert_eq!(after, text);
        assert!(std::error::Error::source(&problem).is_some());
    }

    #[test]
    fn each_edit_gives_its_key() {
        assert_eq!(set("a", Holds::Nothing).key(), &server_key("a"));
        assert_eq!(remove("a", Holds::Nothing).key(), &server_key("a"));
        assert_eq!(add_item().key().to_string(), "context.fileName");
    }

    #[test]
    fn each_entry_problem_says_what_is_wrong() {
        let cases = [
            (
                EntryProblem::Exists,
                "is there already, and Agenticforge didn't write it",
            ),
            (EntryProblem::Missing, "isn't there anymore"),
            (EntryProblem::Changed, "changed since Agenticforge wrote it"),
            (
                EntryProblem::WrongType,
                "holds a value of another type than Agenticforge needs, or a key above it does",
            ),
            (
                EntryProblem::Unsupported,
                "can't be edited that way in a TOML file",
            ),
        ];
        for (problem, message) in cases {
            assert_eq!(problem.to_string(), message);
            assert!(std::error::Error::source(&problem).is_none());
        }
        let (problem, _) = refused(
            toml("mcp_servers = { a = 1 }\n"),
            &codex_set("doctrina", Holds::Nothing),
        );
        assert_eq!(
            problem.to_string(),
            "can't be edited without changing the file around it"
        );
    }
}
