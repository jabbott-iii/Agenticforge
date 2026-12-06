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

//! A reader for the parts of GitHub Flavored Markdown (GFM) that the link check needs: the links
//! in a file, and the anchors of its headings.
//!
//! It follows GFM 0.29 for what decides whether text is a link: code spans, fenced code blocks,
//! backslash escapes, inline links and images, link reference definitions, autolinks, the
//! extended autolinks that start with `http://` or `https://`, and the `href` and `src`
//! attributes of HTML tags. It reads lines rather than building a document tree, so it
//! approximates the rest. Each approximation reads more text as links, never less, so a mistake
//! shows up as a reported problem instead of a link that goes unchecked:
//!
//! - A code fence opens and closes at any indentation, so fences inside list items work. A fence
//!   that never closes is reported, because a fence that ends with its list item would otherwise
//!   hide the rest of the file.
//! - Text indented four spaces is read as prose, not as an indented code block, because telling
//!   the two apart needs the list structure. Write code in fenced blocks.
//! - Raw HTML blocks, HTML comments that span blank lines, and block quotes aren't recognized, so
//!   link syntax inside them is read as links.
//! - YAML front matter at the start of a file is skipped, as GitHub shows it as a table.
//! - Only ATX headings (`## Title`) get anchors, not setext headings (a line underlined with `=`
//!   or `-`), which neither this repository nor Doctrina uses. A link to one is reported.
//! - Entity references, such as `&amp;`, aren't decoded.

mod heading;

use std::collections::BTreeSet;

/// A link in a Markdown file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Link {
    /// The line the destination starts on, from 1.
    pub(crate) line: usize,
    /// The destination, with backslash escapes decoded.
    pub(crate) destination: String,
}

/// Something in a Markdown file that the reader can't read, and so can't show holds no broken
/// link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Issue {
    /// A code fence that opens on this line and never closes.
    UnclosedFence(usize),
    /// A link reference definition on this line whose destination isn't on the label's line.
    UnreadableDefinition(usize),
}

/// What the link check reads from a Markdown file.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Document {
    /// Every link, in the order it appears.
    pub(crate) links: Vec<Link>,
    /// The anchor of every heading, as GitHub makes them.
    pub(crate) anchors: BTreeSet<String>,
    pub(crate) issues: Vec<Issue>,
}

/// Reads the links, heading anchors, and issues of `text`, the contents of a Markdown file.
pub(crate) fn parse(text: &str) -> Document {
    let mut document = Document::default();
    let mut anchors = heading::Anchors::default();
    let mut paragraph = Block::default();
    let mut lines = text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .skip(front_matter_lines(text));
    while let Some((number, line)) = lines.next() {
        if let Some(fence) = Fence::open(line) {
            paragraph.flush(&mut document);
            if !lines.by_ref().any(|(_, line)| fence.closes(line)) {
                document.issues.push(Issue::UnclosedFence(number));
            }
        } else if line.trim().is_empty() {
            paragraph.flush(&mut document);
        } else if let Some(content) = atx_heading(line) {
            paragraph.flush(&mut document);
            anchors.add(&heading::text(content));
            scan(content, &[(0, number)], &mut document);
        } else if paragraph.is_empty()
            && let Some(definition) = definition(line, number)
        {
            // A definition can't interrupt a paragraph, so one only starts a block.
            match definition {
                Definition::Link(link) => document.links.push(link),
                Definition::Unreadable => {
                    document.issues.push(Issue::UnreadableDefinition(number));
                }
            }
        } else {
            paragraph.push(number, line);
        }
    }
    paragraph.flush(&mut document);
    document.anchors = anchors.into_set();
    document
}

/// Returns the number of lines of YAML front matter at the start of `text`: a `---` line, then
/// the lines up to and including the next `---` line. A file with no closing line has none.
fn front_matter_lines(text: &str) -> usize {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return 0;
    }
    lines
        .position(|line| line.trim_end() == "---")
        .map_or(0, |index| index + 2)
}

/// The lines of one paragraph, or of the run of list items and table rows between blank lines,
/// which the inline scan reads as one text, because a code span or a link can span lines.
#[derive(Default)]
struct Block {
    text: String,
    /// The offset in `text` where each line starts, and the line's number in the file.
    starts: Vec<(usize, usize)>,
}

impl Block {
    fn is_empty(&self) -> bool {
        self.starts.is_empty()
    }

    fn push(&mut self, number: usize, line: &str) {
        if !self.is_empty() {
            self.text.push('\n');
        }
        self.starts.push((self.text.len(), number));
        self.text.push_str(line);
    }

    /// Reads the block's links into `document` and empties it.
    fn flush(&mut self, document: &mut Document) {
        if !self.is_empty() {
            scan(&self.text, &self.starts, document);
        }
        self.text.clear();
        self.starts.clear();
    }
}

/// A code fence: a run of at least three backticks or tildes.
struct Fence {
    marker: u8,
    length: usize,
}

impl Fence {
    /// Returns the fence that `line` opens, if it opens one.
    fn open(line: &str) -> Option<Fence> {
        let rest = line.trim_start_matches([' ', '\t']);
        let marker = *rest.as_bytes().first()?;
        if marker != b'`' && marker != b'~' {
            return None;
        }
        let length = run_length(rest.as_bytes(), 0, marker);
        // A backtick in the info string means the line is inline code, not a fence.
        if length < 3 || (marker == b'`' && rest.get(length..)?.contains('`')) {
            return None;
        }
        Some(Fence { marker, length })
    }

    /// Says whether `line` closes this fence: a run of the same character, at least as long, with
    /// nothing after it but spaces and tabs.
    fn closes(&self, line: &str) -> bool {
        let rest = line.trim_start_matches([' ', '\t']);
        let length = run_length(rest.as_bytes(), 0, self.marker);
        length >= self.length
            && rest
                .get(length..)
                .is_some_and(|after| after.trim_matches([' ', '\t']).is_empty())
    }
}

/// Returns the content of `line` if it is an ATX heading: up to three spaces, one to six `#`, then
/// a space, a tab, or the end of the line. The optional closing run of `#` is removed.
fn atx_heading(line: &str) -> Option<&str> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let level = run_length(rest.as_bytes(), 0, b'#');
    let after = rest.get(level..)?;
    if !(1..=6).contains(&level) || !(after.is_empty() || after.starts_with([' ', '\t'])) {
        return None;
    }
    let content = after.trim_matches([' ', '\t']);
    let without_closing = content.trim_end_matches('#');
    Some(if without_closing.is_empty() {
        without_closing
    } else if without_closing.ends_with([' ', '\t']) {
        without_closing.trim_end_matches([' ', '\t'])
    } else {
        content
    })
}

/// What a line that starts like a link reference definition holds.
enum Definition {
    Link(Link),
    /// A label and a colon with nothing after them: the destination is on the next line, which
    /// the reader doesn't read.
    Unreadable,
}

/// Reads `line` as a link reference definition, `[label]: destination "title"`, with up to three
/// spaces before it.
fn definition(line: &str, number: usize) -> Option<Definition> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 || !rest.starts_with('[') {
        return None;
    }
    let bytes = rest.as_bytes();
    let mut index = 1;
    loop {
        match *bytes.get(index)? {
            b'\\' => index += 2,
            b'[' => return None,
            b']' => break,
            _ => index += 1,
        }
    }
    if rest.get(1..index)?.trim().is_empty() || bytes.get(index + 1) != Some(&b':') {
        return None;
    }
    let start = skip_spaces(bytes, index + 2);
    if start == bytes.len() {
        return Some(Definition::Unreadable);
    }
    let (destination, after) = destination(rest, start)?;
    let mut end = skip_spaces(bytes, after);
    if end > after
        && let Some(title_end) = title(bytes, end)
    {
        end = skip_spaces(bytes, title_end);
    }
    (end == bytes.len()).then_some(Definition::Link(Link {
        line: number,
        destination,
    }))
}

/// Reads the links in `text`, one block or one heading, into `document`. `starts` maps each
/// offset in `text` to its line in the file.
fn scan(text: &str, starts: &[(usize, usize)], document: &mut Document) {
    let bytes = text.as_bytes();
    let mut push = |offset: usize, destination: String| {
        document.links.push(Link {
            line: line_at(starts, offset),
            destination,
        });
    };
    // The `[` and `![` that a later `]` may close, innermost last.
    let mut openers: Vec<Opener> = Vec::new();
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        index = match byte {
            b'\\' => index + escape_length(bytes, index),
            b'`' => code_span(bytes, index)
                .map_or_else(|| index + run_length(bytes, index, b'`'), |span| span.end),
            b'<' => {
                if let Some((uri, end)) = autolink(text, index) {
                    push(index + 1, uri);
                    end
                } else if let Some(end) = html_comment(text, index) {
                    end
                } else if let Some((values, end)) = html_tag(text, index) {
                    for (offset, value) in values {
                        push(offset, value);
                    }
                    end
                } else {
                    index + 1
                }
            }
            b'!' if bytes.get(index + 1) == Some(&b'[') => {
                openers.push(Opener::Image);
                index + 2
            }
            b'[' => {
                openers.push(Opener::Link);
                index + 1
            }
            b']' => match openers.pop() {
                Some(opener) if bytes.get(index + 1) == Some(&b'(') => {
                    match inline_destination(text, index + 1) {
                        Some(found) => {
                            push(found.start, found.destination);
                            // A link can't hold another link, though it can hold an image.
                            if opener == Opener::Link {
                                openers.clear();
                            }
                            found.end
                        }
                        None => index + 1,
                    }
                }
                _ => index + 1,
            },
            b'h' | b'H' if openers.is_empty() && starts_bare_url(text, index) => {
                let url = bare_url(text, index);
                push(index, url.to_owned());
                index + url.len()
            }
            _ => index + 1,
        };
    }
}

/// What a `[` opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opener {
    Link,
    Image,
}

/// Returns the line of the text at `offset`, given where each line starts.
fn line_at(starts: &[(usize, usize)], offset: usize) -> usize {
    let index = starts.partition_point(|&(start, _)| start <= offset);
    index
        .checked_sub(1)
        .and_then(|index| starts.get(index))
        .map_or(0, |&(_, line)| line)
}

/// Returns the length of the run of `byte` that starts at `start`.
fn run_length(bytes: &[u8], start: usize, byte: u8) -> usize {
    bytes
        .get(start..)
        .map_or(0, |rest| rest.iter().take_while(|&&b| b == byte).count())
}

/// Returns 2 when the backslash at `index` escapes the ASCII punctuation after it, and 1 when it
/// is a literal backslash.
fn escape_length(bytes: &[u8], index: usize) -> usize {
    if bytes.get(index + 1).is_some_and(u8::is_ascii_punctuation) {
        2
    } else {
        1
    }
}

/// Returns the first index at or after `index` that isn't a space or a tab.
fn skip_spaces(bytes: &[u8], index: usize) -> usize {
    let skipped = bytes.get(index..).map_or(0, |rest| {
        rest.iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count()
    });
    index + skipped
}

/// Returns the first index at or after `index` that isn't a space, a tab, or a line ending.
fn skip_whitespace(bytes: &[u8], index: usize) -> usize {
    let skipped = bytes.get(index..).map_or(0, |rest| {
        rest.iter()
            .take_while(|&&b| matches!(b, b' ' | b'\t' | b'\n'))
            .count()
    });
    index + skipped
}

/// Where a code span's content is, and where the span ends.
struct CodeSpan {
    content: std::ops::Range<usize>,
    end: usize,
}

/// Reads the code span whose opening run of backticks starts at `start`. It closes at the next
/// run of the same length; with none, the run is literal backticks and there is no span.
fn code_span(bytes: &[u8], start: usize) -> Option<CodeSpan> {
    let open = run_length(bytes, start, b'`');
    let mut index = start + open;
    while let Some(offset) = bytes
        .get(index..)
        .and_then(|rest| rest.iter().position(|&b| b == b'`'))
    {
        let run_start = index + offset;
        let run = run_length(bytes, run_start, b'`');
        if run == open {
            return Some(CodeSpan {
                content: start + open..run_start,
                end: run_start + run,
            });
        }
        index = run_start + run;
    }
    None
}

/// Reads the autolink `<scheme:…>` that starts at `start`, and returns its URI and the index after
/// it. A scheme is 2 to 32 characters: an ASCII letter, then letters, digits, `+`, `.`, or `-`.
fn autolink(text: &str, start: usize) -> Option<(String, usize)> {
    let rest = text.get(start + 1..)?;
    let end = rest.find('>')?;
    let uri = rest.get(..end)?;
    let (scheme, _) = uri.split_once(':')?;
    let valid_scheme = (2..=32).contains(&scheme.len())
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'.' | b'-'));
    if !valid_scheme
        || uri
            .bytes()
            .any(|b| b.is_ascii_control() || b == b' ' || b == b'<')
    {
        return None;
    }
    Some((uri.to_owned(), start + 1 + end + 1))
}

/// Returns the index after the HTML comment `<!-- … -->` that starts at `start`, if it closes in
/// the same block.
///
/// GFM counts `<!-->` and `<!--->` as whole comments, so the search for `-->` starts at the
/// opening's own `--`.
fn html_comment(text: &str, start: usize) -> Option<usize> {
    let rest = text.get(start..)?;
    if !rest.starts_with("<!--") {
        return None;
    }
    rest.get(2..)?.find("-->").map(|end| start + 2 + end + 3)
}

/// Reads the HTML open tag that starts at `start`, and returns the value of each `href` and `src`
/// attribute with its offset, and the index after the tag. Entity references in a value aren't
/// decoded.
fn html_tag(text: &str, start: usize) -> Option<(Vec<(usize, String)>, usize)> {
    let bytes = text.as_bytes();
    if !bytes.get(start + 1)?.is_ascii_alphabetic() {
        return None;
    }
    let name_length = bytes
        .get(start + 1..)?
        .iter()
        .take_while(|&&b| b.is_ascii_alphanumeric() || b == b'-')
        .count();
    let mut index = start + 1 + name_length;
    let mut links = Vec::new();
    loop {
        let after_space = skip_whitespace(bytes, index);
        match *bytes.get(after_space)? {
            b'>' => return Some((links, after_space + 1)),
            b'/' if bytes.get(after_space + 1) == Some(&b'>') => {
                return Some((links, after_space + 2));
            }
            _ if after_space == index => return None,
            _ => {}
        }
        let attribute = attribute(text, after_space)?;
        if let Some((offset, value)) = attribute.value
            && (attribute.name.eq_ignore_ascii_case("href")
                || attribute.name.eq_ignore_ascii_case("src"))
        {
            links.push((offset, value.to_owned()));
        }
        index = attribute.end;
    }
}

/// An attribute of an HTML tag.
struct Attribute<'a> {
    name: &'a str,
    /// The value, if the attribute has one, with the offset where it starts.
    value: Option<(usize, &'a str)>,
    /// The index after the attribute.
    end: usize,
}

/// Reads the HTML attribute that starts at `start`.
fn attribute(text: &str, start: usize) -> Option<Attribute<'_>> {
    let bytes = text.as_bytes();
    let first = *bytes.get(start)?;
    if !(first.is_ascii_alphabetic() || first == b'_' || first == b':') {
        return None;
    }
    let name_length = bytes
        .get(start..)?
        .iter()
        .take_while(|&&b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'-'))
        .count();
    let name = text.get(start..start + name_length)?;
    let equals = skip_whitespace(bytes, start + name_length);
    if bytes.get(equals) != Some(&b'=') {
        return Some(Attribute {
            name,
            value: None,
            end: start + name_length,
        });
    }
    let value_start = skip_whitespace(bytes, equals + 1);
    let (value_start, value_end, end) = if let quote @ (b'"' | b'\'') = *bytes.get(value_start)? {
        let length = text.get(value_start + 1..)?.find(char::from(quote))?;
        let value_end = value_start + 1 + length;
        (value_start + 1, value_end, value_end + 1)
    } else {
        let length = bytes
            .get(value_start..)?
            .iter()
            .take_while(|&&b| !b.is_ascii_whitespace() && !b"\"'=<>`".contains(&b))
            .count();
        if length == 0 {
            return None;
        }
        (value_start, value_start + length, value_start + length)
    };
    Some(Attribute {
        name,
        value: Some((value_start, text.get(value_start..value_end)?)),
        end,
    })
}

/// An inline link's destination, read from the text after its link text.
struct InlineDestination {
    /// The offset where the destination starts.
    start: usize,
    destination: String,
    /// The index after the closing parenthesis.
    end: usize,
}

/// Reads `(destination "title")` from the `(` at `paren`. An empty destination, `()`, is allowed.
fn inline_destination(text: &str, paren: usize) -> Option<InlineDestination> {
    let bytes = text.as_bytes();
    let start = skip_whitespace(bytes, paren + 1);
    if bytes.get(start) == Some(&b')') {
        return Some(InlineDestination {
            start,
            destination: String::new(),
            end: start + 1,
        });
    }
    let (destination, after) = destination(text, start)?;
    let mut end = skip_whitespace(bytes, after);
    if end > after
        && let Some(title_end) = title(bytes, end)
    {
        end = skip_whitespace(bytes, title_end);
    }
    (bytes.get(end) == Some(&b')')).then_some(InlineDestination {
        start,
        destination,
        end: end + 1,
    })
}

/// Reads the link destination that starts at `start`, and returns it with backslash escapes
/// decoded, and the index after it. It is either `<…>`, which may hold spaces but no line ending
/// or unescaped `<`, or a nonempty run with no spaces or control characters, whose parentheses are
/// balanced unless escaped.
fn destination(text: &str, start: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::new();
    if bytes.get(start) == Some(&b'<') {
        let mut index = start + 1;
        loop {
            match *bytes.get(index)? {
                b'>' => return Some((String::from_utf8(decoded).ok()?, index + 1)),
                b'\n' | b'<' => return None,
                b'\\' if escape_length(bytes, index) == 2 => {
                    decoded.push(*bytes.get(index + 1)?);
                    index += 2;
                }
                byte => {
                    decoded.push(byte);
                    index += 1;
                }
            }
        }
    }
    let mut depth = 0_usize;
    let mut index = start;
    while let Some(&byte) = bytes.get(index) {
        match byte {
            b'\\' if escape_length(bytes, index) == 2 => {
                decoded.push(*bytes.get(index + 1)?);
                index += 2;
                continue;
            }
            b')' if depth == 0 => break,
            b')' => depth -= 1,
            b'(' => depth += 1,
            byte if byte == b' ' || byte.is_ascii_control() => break,
            _ => {}
        }
        decoded.push(byte);
        index += 1;
    }
    if index == start || depth != 0 {
        return None;
    }
    Some((String::from_utf8(decoded).ok()?, index))
}

/// Reads the link title that starts at `start`, `"…"`, `'…'`, or `(…)`, and returns the index
/// after it.
fn title(bytes: &[u8], start: usize) -> Option<usize> {
    let close = match *bytes.get(start)? {
        b'"' => b'"',
        b'\'' => b'\'',
        b'(' => b')',
        _ => return None,
    };
    let mut index = start + 1;
    loop {
        match *bytes.get(index)? {
            b'\\' => index += escape_length(bytes, index),
            byte if byte == close => return Some(index + 1),
            b'(' if close == b')' => return None,
            _ => index += 1,
        }
    }
}

/// Says whether an extended autolink starts at `index`: `http://` or `https://`, in any case, at
/// the start of the text, or after whitespace or one of `*`, `_`, `~`, and `(`.
fn starts_bare_url(text: &str, index: usize) -> bool {
    let after_delimiter = index
        .checked_sub(1)
        .and_then(|before| text.as_bytes().get(before))
        .is_none_or(|&b| b.is_ascii_whitespace() || matches!(b, b'*' | b'_' | b'~' | b'('));
    let starts_with = |prefix: &str| {
        text.get(index..index + prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    };
    after_delimiter && (starts_with("http://") || starts_with("https://"))
}

/// Returns the extended autolink that starts at `start`: the text up to whitespace or `<`, less
/// trailing `?`, `!`, `.`, `,`, `:`, `*`, `_`, and `~`, an unmatched `)`, and an entity reference.
fn bare_url(text: &str, start: usize) -> &str {
    let rest = text.get(start..).unwrap_or_default();
    let mut url = rest
        .find(|c: char| c.is_ascii_whitespace() || c == '<')
        .map_or(rest, |end| rest.get(..end).unwrap_or(rest));
    loop {
        url = if let Some(shorter) = url.strip_suffix(['?', '!', '.', ',', ':', '*', '_', '~']) {
            shorter
        } else if url.ends_with(')') && url.matches(')').count() > url.matches('(').count() {
            url.strip_suffix(')').unwrap_or(url)
        } else if let Some(shorter) = url.strip_suffix(';').and_then(without_entity_name) {
            shorter
        } else {
            return url;
        };
    }
}

/// Returns `text` less the `&name` it ends with, the start of an entity reference, if it ends
/// with one.
fn without_entity_name(text: &str) -> Option<&str> {
    let (before, name) = text.rsplit_once('&')?;
    (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(before)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(line: usize, destination: &str) -> Link {
        Link {
            line,
            destination: destination.to_owned(),
        }
    }

    fn links(text: &str) -> Vec<Link> {
        let document = parse(text);
        assert_eq!(document.issues, vec![]);
        document.links
    }

    fn anchors(text: &str) -> Vec<String> {
        parse(text).anchors.into_iter().collect()
    }

    #[test]
    fn reads_inline_links_and_images() {
        let text = "See [the guide](docs/guide.md) and ![a chart](img/chart.png \"Chart\").\n\
                    Also [spaces](<my file.md>), [parens](a_(b).md 'title'), and [none]().\n\
                    [escaped](a\\)b.md) and [titled](x.md (title))\n";
        assert_eq!(
            links(text),
            vec![
                link(1, "docs/guide.md"),
                link(1, "img/chart.png"),
                link(2, "my file.md"),
                link(2, "a_(b).md"),
                link(2, ""),
                link(3, "a)b.md"),
                link(3, "x.md"),
            ]
        );
    }

    #[test]
    fn reads_an_image_inside_a_link() {
        assert_eq!(
            links("[![badge](badge.svg)](https://example.com/ci)\n"),
            vec![link(1, "badge.svg"), link(1, "https://example.com/ci")]
        );
    }

    #[test]
    fn reads_a_link_that_spans_lines_at_the_line_of_its_destination() {
        assert_eq!(
            links("Some text with [a link\nthat wraps](\n  docs/a.md) here.\n"),
            vec![link(3, "docs/a.md")]
        );
    }

    #[test]
    fn reads_no_link_from_text_that_only_looks_like_one() {
        let text = "- [ ] a task\n- [x] (done)\n[spaced] (a.md)\n[bad](a b.md)\nbad](a.md)\n\
                    [open](a.md\n[unbalanced](a(b.md)\n\\[escaped](a.md)\n";
        assert_eq!(links(text), vec![]);
    }

    #[test]
    fn skips_code_spans() {
        let text = "`[a](a.md)` and ``[b](b.md) ` x`` and [c](c.md)\n\
                    `unclosed [d](d.md)\n\n\\`[e](e.md)`\n";
        assert_eq!(
            links(text),
            vec![link(1, "c.md"), link(2, "d.md"), link(4, "e.md")]
        );
    }

    #[test]
    fn skips_a_code_span_that_spans_lines() {
        assert_eq!(links("`one\n[a](a.md) two`\n"), vec![]);
    }

    #[test]
    fn skips_fenced_code_blocks() {
        let text = "```markdown\n[a](a.md)\n```\n\
                    ~~~~\n[b](b.md)\n~~~\n[c](c.md)\n~~~~~\n\
                    - item\n\n   ```bash\n   [d](d.md)\n   ```\n\
                    ```not`a fence``` [e](e.md)\n";
        assert_eq!(links(text), vec![link(14, "e.md")]);
    }

    #[test]
    fn reports_a_fence_that_never_closes() {
        let document = parse("[a](a.md)\n\n```rust\n[b](b.md)\n``` rust\n");
        assert_eq!(document.links, vec![link(1, "a.md")]);
        assert_eq!(document.issues, vec![Issue::UnclosedFence(3)]);
    }

    #[test]
    fn reads_autolinks_and_extended_autolinks() {
        let text = "<https://example.com/a> <mailto:me@example.com> <a.md> <x:y>\n\
                    See https://example.com/b. Or (https://example.com/c_(d)).\n\
                    *https://example.com/e* and HTTPS://example.com/f&amp; and \
                    x https://example.com/g?, and no-https://example.com/h\n\
                    \"https://example.com/i\"\n";
        assert_eq!(
            links(text),
            vec![
                link(1, "https://example.com/a"),
                link(1, "mailto:me@example.com"),
                link(2, "https://example.com/b"),
                link(2, "https://example.com/c_(d)"),
                link(3, "https://example.com/e"),
                link(3, "HTTPS://example.com/f"),
                link(3, "https://example.com/g"),
            ]
        );
    }

    #[test]
    fn reads_no_extended_autolink_inside_link_text() {
        assert_eq!(
            links("[https://example.com](https://example.com)\n"),
            vec![link(1, "https://example.com")]
        );
    }

    #[test]
    fn reads_href_and_src_attributes_of_html_tags() {
        let text = "<p align=\"center\"><a href=\"https://example.com/\"><img src='site/banner.png'\n\
                    alt=\"Banner\" width=600 /></a></p>\n\
                    <A HREF=docs/a.md>a</A> <span title=\"x\" hidden> <!-- [b](b.md) -->\n\
                    <A criterion, not a tag> [c](c.md) <br/>\n";
        assert_eq!(
            links(text),
            vec![
                link(1, "https://example.com/"),
                link(1, "site/banner.png"),
                link(3, "docs/a.md"),
                link(4, "c.md"),
            ]
        );
    }

    /// GFM counts `<!-->` and `<!--->` as whole comments, so a later `-->` doesn't hide the text
    /// between them.
    #[test]
    fn ends_the_shortest_html_comments_where_gfm_does() {
        let text = "<!--> [a](a.md) <!---> [b](b.md) <!----> [c](c.md) -->\n";
        assert_eq!(
            links(text),
            vec![link(1, "a.md"), link(1, "b.md"), link(1, "c.md")]
        );
    }

    #[test]
    fn reads_link_reference_definitions() {
        let text = "[guide]: docs/guide.md\n   [Other Label]: <my file.md> \"Title\"\n\n\
                    text\n[inside]: a.md\n\n[bad]: a.md extra\n";
        assert_eq!(
            links(text),
            vec![link(1, "docs/guide.md"), link(2, "my file.md")]
        );
    }

    #[test]
    fn reports_a_definition_whose_destination_is_on_the_next_line() {
        let document = parse("[label]:\n  docs/a.md\n");
        assert_eq!(document.issues, vec![Issue::UnreadableDefinition(1)]);
    }

    #[test]
    fn skips_front_matter() {
        let text = "---\nname: x\ndescription: \"[a](a.md)\"\n---\n# Title\n[b](b.md)\n";
        assert_eq!(links(text), vec![link(6, "b.md")]);
        assert_eq!(anchors(text), vec!["title"]);
    }

    #[test]
    fn reads_a_file_whose_front_matter_never_closes() {
        assert_eq!(links("---\n[a](a.md)\n"), vec![link(2, "a.md")]);
    }

    #[test]
    fn makes_an_anchor_for_each_atx_heading() {
        let text = "# One\n   ### Two ###\n## Three \\#\n####### Seven\n#NoSpace\n    # Indented\n\
                    ## Five #not-closing\n#\n";
        assert_eq!(
            anchors(text),
            vec!["", "five-not-closing", "one", "three-", "two"]
        );
    }

    #[test]
    fn numbers_repeated_headings() {
        assert_eq!(
            anchors("## Structure\n## Structure\n### Structure\n## Structure-1\n"),
            vec!["structure", "structure-1", "structure-1-1", "structure-2"]
        );
    }

    #[test]
    fn makes_no_heading_from_a_fenced_heading() {
        assert_eq!(
            anchors("```markdown\n# Not a heading\n```\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn reads_a_link_in_a_heading() {
        let document = parse("## See [the guide](docs/guide.md)\n");
        assert_eq!(document.links, vec![link(1, "docs/guide.md")]);
        assert_eq!(
            document.anchors.into_iter().collect::<Vec<_>>(),
            vec!["see-the-guide"]
        );
    }

    #[test]
    fn reads_a_heading_that_interrupts_a_paragraph() {
        let document = parse("text [a](a.md)\n## Heading\nmore [b](b.md)\n");
        assert_eq!(document.links, vec![link(1, "a.md"), link(3, "b.md")]);
        assert_eq!(
            document.anchors.into_iter().collect::<Vec<_>>(),
            vec!["heading"]
        );
    }

    #[test]
    fn reads_links_beside_multibyte_characters() {
        assert_eq!(
            links("Café — [é](é.md) ★ https://example.com/é\n"),
            vec![link(1, "é.md"), link(1, "https://example.com/é")]
        );
    }
}
