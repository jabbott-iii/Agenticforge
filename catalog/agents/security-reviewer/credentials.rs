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
//! The credentials that `secret-scan` finds, and the search for them in one text.
//!
//! Each format is one that its owner documents, as CREDENTIALS in `docs/specs.md` records with its
//! source. Most credentials start with a prefix that all of their kind share, so [`FORMATS`] gives
//! each kind its prefixes, the characters that may follow one, and how many. Two kinds have no such
//! prefix, and a function each: a private key, whose text form has a first line of its own, and
//! AWS's secret access key, which only the name before it gives away.
//!
//! The prefix is public, and everything after it is the secret. So a [`Credential`] holds where the
//! credential is and its prefix, but nothing after it, and a caller that shows one can't show the
//! secret by mistake.

use std::fmt;
use std::ops::Range;

/// What stands for the secret part of a credential in a text that is shown.
const MASK: &str = "[REDACTED]";

/// A credential found in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Credential {
    /// Where it is in the text, in bytes. For a private key without its last line, that is
    /// everything up to the next line of that form or the end of the text, because any of it may
    /// be the key.
    pub(super) span: Range<usize>,
    /// What it is, such as `GitHub token`.
    kind: &'static str,
    /// The start that every credential of its kind has, which is public, or empty when there is
    /// none.
    prefix: &'static str,
}

impl Credential {
    /// The credential as it may be shown: its public prefix, then `[REDACTED]`.
    fn masked(&self) -> String {
        format!("{}{MASK}", self.prefix)
    }
}

impl fmt::Display for Credential {
    /// Writes what the credential is, then the credential as it may be shown.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.kind, self.masked())
    }
}

/// A kind of credential that starts with a prefix.
struct Format {
    /// What the credential is.
    kind: &'static str,
    /// The prefixes, each one before any other that it starts with.
    prefixes: &'static [&'static str],
    /// Whether a byte may follow the prefix.
    allows: fn(u8) -> bool,
    /// How many of those bytes follow it.
    length: Length,
}

/// How many bytes follow a credential's prefix.
#[derive(Clone, Copy)]
enum Length {
    /// This many, or more.
    AtLeast(usize),
    /// This many and no more, for a prefix too short to tell a credential on its own.
    Exactly(usize),
}

/// The fewest characters after a prefix whose owner documents no length, so a shorter credential
/// isn't found. It is this tool's own choice: more than what follows a prefix in most names and
/// examples, such as `sk_live_key`, and no more than a strong secret needs, because 24 random
/// letters and digits hold about 143 bits.
const UNDOCUMENTED: usize = 24;

/// The kinds of credential that start with a prefix.
const FORMATS: &[Format] = &[
    Format {
        kind: "GitHub token",
        prefixes: &["github_pat_", "ghp_", "gho_", "ghu_", "ghs_", "ghr_"],
        allows: |byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'),
        length: Length::AtLeast(36),
    },
    Format {
        kind: "GitLab token",
        prefixes: &[
            "glpat-", "gloas-", "gldt-", "glrt-", "glrtr-", "glrct-", "glcbt-", "gljsrt-",
            "glptt-", "glft-", "glimt-", "glagent-", "glwt-", "glsoat-", "glffct-", "glhcat-",
            "glsat-", "gliamat-", "gliamrt-", "gliamac-",
        ],
        allows: is_base64url,
        length: Length::AtLeast(20),
    },
    Format {
        kind: "npm access token",
        prefixes: &["npm_"],
        allows: is_letter_or_digit,
        length: Length::AtLeast(36),
    },
    // What follows `pypi-` is the start of every token for pypi.org and for test.pypi.org.
    Format {
        kind: "PyPI API token",
        prefixes: &["pypi-AgEIcHlwaS5vcmc", "pypi-AgENdGVzdC5weXBpLm9yZw"],
        allows: is_base64url,
        length: Length::AtLeast(UNDOCUMENTED),
    },
    Format {
        kind: "crates.io API token",
        prefixes: &["cio"],
        allows: is_letter_or_digit,
        length: Length::Exactly(32),
    },
    Format {
        kind: "AWS access key ID",
        prefixes: &["AKIA", "ASIA"],
        allows: |byte| byte.is_ascii_uppercase() || byte.is_ascii_digit(),
        length: Length::AtLeast(16),
    },
    Format {
        kind: "Anthropic API key",
        prefixes: &[
            "sk-ant-admin01-",
            "sk-ant-api01-",
            "sk-ant-api03-",
            "sk-ant-",
        ],
        allows: is_base64url,
        length: Length::AtLeast(UNDOCUMENTED),
    },
    Format {
        kind: "OpenAI API key",
        prefixes: &["sk-proj-", "sk-svcacct-", "sk-admin-"],
        allows: is_base64url,
        length: Length::AtLeast(32),
    },
    // OpenAI's older keys. Nothing but `sk-` tells them apart, so a key of the same form from
    // another service is reported as one too.
    Format {
        kind: "OpenAI API key",
        prefixes: &["sk-"],
        allows: is_letter_or_digit,
        length: Length::AtLeast(32),
    },
    Format {
        kind: "Stripe live secret key",
        prefixes: &["sk_live_", "rk_live_", "sk_org_live_"],
        allows: |byte| byte.is_ascii_alphanumeric() || byte == b'_',
        length: Length::AtLeast(UNDOCUMENTED),
    },
    Format {
        kind: "webhook signing secret",
        prefixes: &["whsec_"],
        allows: is_base64,
        length: Length::AtLeast(UNDOCUMENTED),
    },
    Format {
        kind: "Slack token",
        prefixes: &[
            "xoxb-",
            "xoxp-",
            "xapp-",
            "xwfp-",
            "xoxe.xoxb-",
            "xoxe.xoxp-",
            "xoxe.xapp-",
            "xoxe-",
        ],
        allows: |byte| byte.is_ascii_alphanumeric() || byte == b'-',
        length: Length::AtLeast(UNDOCUMENTED),
    },
    Format {
        kind: "Slack webhook URL",
        prefixes: &["hooks.slack.com/services/"],
        allows: |byte| byte.is_ascii_alphanumeric() || byte == b'/',
        length: Length::AtLeast(UNDOCUMENTED),
    },
];

/// For each byte, the forms that can start with it.
const FIRST: [Forms; 256] = with_byte(0);

/// For each byte, the forms that can have it after their first one.
const SECOND: [Forms; 256] = with_byte(1);

/// Some of the forms the search knows: the bit `1 << n` is for `FORMATS[n]`, and [`OTHERS`] for
/// the two that have a function each. The search looks up two bytes at every place of a text, and
/// goes on only with the forms that have both, which is what makes it fast.
type Forms = u32;

/// A private key's first line, which starts with `--`, and the name of AWS's secret access key,
/// which starts with `se` in any case.
const OTHERS: Forms = 1 << 31;

/// For each byte, the forms that can have it at `place`.
const fn with_byte(place: usize) -> [Forms; 256] {
    let mut table = [0; 256];
    table[b'-' as usize] = OTHERS;
    table[b"se"[place] as usize] = OTHERS;
    table[b"SE"[place] as usize] = OTHERS;
    let mut format = 0;
    while format < FORMATS.len() {
        let prefixes = FORMATS[format].prefixes;
        let mut prefix = 0;
        while prefix < prefixes.len() {
            table[prefixes[prefix].as_bytes()[place] as usize] |= 1 << format;
            prefix += 1;
        }
        format += 1;
    }
    table
}

/// The first line of each private key in text form, for the labels that RFC 7468, RFC 5915, RFC
/// 9580, OpenSSL, and OpenSSH give them.
const PRIVATE_KEYS: &[&str] = &[
    "-----BEGIN PRIVATE KEY-----",
    "-----BEGIN ENCRYPTED PRIVATE KEY-----",
    "-----BEGIN RSA PRIVATE KEY-----",
    "-----BEGIN EC PRIVATE KEY-----",
    "-----BEGIN DSA PRIVATE KEY-----",
    "-----BEGIN SM2 PRIVATE KEY-----",
    "-----BEGIN OPENSSH PRIVATE KEY-----",
    "-----BEGIN PGP PRIVATE KEY BLOCK-----",
];

/// How many characters of base64 in a row are a line of a private key. Generators write 64 (RFC
/// 7468), but for a PGP key only the most is set, 76 (RFC 9580). So this is this tool's own
/// choice: fewer than either, and more than an example that gives only the start of a key.
const KEY_LINE: usize = 40;

/// How far after a private key's first line its first line of base64 has to start and end, in
/// bytes: room for the headers of an encrypted key or a PGP key between the two.
const KEY_WINDOW: usize = 512;

/// How many characters AWS's secret access key has.
const AWS_SECRET: usize = 40;

/// How many characters may come between the name of AWS's secret access key and its value: spaces,
/// quotes, brackets, and an equals sign or a colon.
const AWS_SECRET_GAP: usize = 16;

/// How many bytes from the start of its name show whether AWS's secret access key follows: the
/// name at its longest, the gap at its longest, the key, and one byte more, which shows that a run
/// is longer than a key. Reading a longer run to its end for each name in it would take time that
/// grows with the square of its length.
const AWS_SECRET_WINDOW: usize = "secret_access_key".len() + AWS_SECRET_GAP + AWS_SECRET + 1;

/// How many times a character has to come in a row for the credential to be an example, such as
/// one that ends in `xxxxxxxx`.
const REPEATS: usize = 8;

/// What is at one place in a text.
#[derive(Debug, PartialEq, Eq)]
enum Look {
    /// A credential, and the byte that the search goes on from.
    Credential(Credential, usize),
    /// An example of one, which ends at this byte. The search goes on from there, so it reads a
    /// long one only once.
    Example(usize),
    /// Neither.
    Nothing,
}

/// Every credential in `text`, in order. The text need not be UTF-8. Only a private key without
/// its last line can have others in its span.
pub(super) fn find(text: &[u8]) -> impl Iterator<Item = Credential> + '_ {
    let mut at = 0;
    std::iter::from_fn(move || {
        loop {
            let (skipped, forms) = text
                .get(at..)?
                .array_windows()
                .map(|[first, second]| forms(*first, *second))
                .enumerate()
                .find(|(_, forms)| *forms != 0)?;
            at += skipped;
            match look(text, at, forms) {
                Look::Credential(credential, end) => {
                    at = end;
                    return Some(credential);
                }
                Look::Example(end) => at = end,
                Look::Nothing => at += 1,
            }
        }
    })
    .fuse()
}

/// The forms that can start with these two bytes.
fn forms(first: u8, second: u8) -> Forms {
    FIRST[usize::from(first)] & SECOND[usize::from(second)]
}

/// `text` with each credential in it cut down to its public prefix, then `[REDACTED]`.
pub(super) fn mask(text: &str) -> String {
    let mut masked = String::new();
    let mut from = 0;
    for credential in find(text.as_bytes()) {
        if credential.span.start < from {
            // It is in the span of a private key, which is cut already.
            continue;
        }
        // Each end of a credential is next to an ASCII character of it or at the end of the text,
        // so both are on the boundary of a character, and `get` never misses.
        masked.push_str(text.get(from..credential.span.start).unwrap_or_default());
        masked.push_str(&credential.masked());
        from = credential.span.end;
    }
    masked.push_str(text.get(from..).unwrap_or_default());
    masked
}

/// Looks for a credential that starts at `at`, or, for AWS's secret access key, whose name does.
/// `forms` are the ones that can start with the two bytes there.
fn look(text: &[u8], at: usize, forms: Forms) -> Look {
    let rest = text.get(at..).unwrap_or_default();
    let other = match rest.first() {
        Some(b'-') => private_key(rest, at),
        Some(b's' | b'S') => aws_secret_access_key(rest, at),
        _ => None,
    };
    if let Some(look) = other {
        return look;
    }
    if !starts_word(text, at) {
        return Look::Nothing;
    }
    (0..)
        .zip(FORMATS)
        .filter(|(index, _)| forms & (1 << index) != 0)
        .find_map(|(_, format)| format.look(rest, at))
        .unwrap_or(Look::Nothing)
}

/// Whether the byte at `at` can start a credential: the one before it is neither a letter nor a
/// digit, or it is the end of an escape, such as `\n` or `\u003d` in a JSON string or `%3D` in a
/// URL. So `sk-` isn't found in `task-`.
fn starts_word(text: &[u8], at: usize) -> bool {
    let hex = |digits: &[u8]| digits.iter().all(u8::is_ascii_hexdigit);
    match text.get(..at).unwrap_or_default() {
        [] | [.., b'\\', b'n' | b'r' | b't'] => true,
        [.., b'%', a, b] | [.., b'\\', b'x', a, b] if hex(&[*a, *b]) => true,
        [.., b'\\', b'u', a, b, c, d] if hex(&[*a, *b, *c, *d]) => true,
        [.., before] => !before.is_ascii_alphanumeric(),
    }
}

impl Format {
    /// Looks for a credential of this kind at the start of `rest`, which starts at `at` in its
    /// text. Returns `None` when there is no such prefix, or too little or too much after it.
    fn look(&self, rest: &[u8], at: usize) -> Option<Look> {
        let (prefix, after) = self
            .prefixes
            .iter()
            .find_map(|prefix| Some((*prefix, rest.strip_prefix(prefix.as_bytes())?)))?;
        let secret = leading(after, self.allows);
        let least = match self.length {
            Length::AtLeast(least) if secret.len() >= least => least,
            Length::Exactly(length) if secret.len() == length => length,
            Length::AtLeast(_) | Length::Exactly(_) => return None,
        };
        let end = at + prefix.len() + secret.len();
        Some(if is_example(secret, least) {
            Look::Example(end)
        } else {
            let credential = Credential {
                span: at..end,
                kind: self.kind,
                prefix,
            };
            Look::Credential(credential, end)
        })
    }
}

/// The bytes at the start of `text` that `allows` accepts.
fn leading(text: &[u8], allows: fn(u8) -> bool) -> &[u8] {
    let length = text.iter().take_while(|byte| allows(**byte)).count();
    text.get(..length).unwrap_or(text)
}

/// Whether `secret` stands for a credential in an example instead of being one. It does when it
/// ends as AWS's own examples do, or when its first `least` characters, the ones a credential
/// needs, repeat one character or are words, such as `your-token-goes-here`: letters of one case,
/// with something other than a letter or a digit between them.
///
/// Only the start counts, so a line of dashes after a credential doesn't make it an example.
fn is_example(secret: &[u8], least: usize) -> bool {
    let start = secret.get(..least).unwrap_or(secret);
    let any = |is: fn(&u8) -> bool| start.iter().any(is);
    let words = any(|byte| !byte.is_ascii_alphanumeric())
        && !any(u8::is_ascii_digit)
        && !(any(u8::is_ascii_lowercase) && any(u8::is_ascii_uppercase));
    words
        || start
            .chunk_by(|a, b| a == b)
            .any(|run| run.len() >= REPEATS)
        || secret.ends_with(b"EXAMPLE")
        || secret.ends_with(b"EXAMPLEKEY")
}

/// Looks for a private key at the start of `rest`, which starts at `at` in its text: its first
/// line, and a line of base64 soon after it, so a text that only names the first line has none.
///
/// The key goes on until the next line that starts with `-----`. When that isn't its own last
/// line, or there is none, the search goes on after the first line of base64, so it finds what a
/// key that was cut short has after it.
fn private_key(rest: &[u8], at: usize) -> Option<Look> {
    let first_line = PRIVATE_KEYS
        .iter()
        .find(|line| rest.starts_with(line.as_bytes()))?;
    let after = rest.get(first_line.len()..).unwrap_or_default();
    let next_line = after
        .windows(5)
        .position(|five| five == b"-----")
        .unwrap_or(after.len());
    let (key, next) = after.split_at_checked(next_line)?;
    let mut line_end = 0;
    key.get(..KEY_WINDOW)
        .unwrap_or(key)
        .chunk_by(|a, b| is_base64(*a) == is_base64(*b))
        .find(|run| {
            line_end += run.len();
            is_key_line(run)
        })?;
    let start = at + first_line.len();
    let credential = Credential {
        span: at..start + next_line,
        kind: "private key",
        prefix: first_line,
    };
    let whole = next.starts_with(b"-----END");
    let end = start + if whole { next_line } else { line_end };
    Some(Look::Credential(credential, end))
}

/// Whether `run` is a line of a private key: at least [`KEY_LINE`] characters of base64, with a
/// digit and letters of both cases among them, as so many random ones have, but the path of a URL
/// or a line of one character doesn't.
fn is_key_line(run: &[u8]) -> bool {
    let has = |is: fn(&u8) -> bool| run.iter().any(is);
    run.len() >= KEY_LINE
        && run.first().is_some_and(|byte| is_base64(*byte))
        && has(u8::is_ascii_digit)
        && has(u8::is_ascii_lowercase)
        && has(u8::is_ascii_uppercase)
}

/// Whether `byte` is a letter or a digit.
fn is_letter_or_digit(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

/// Whether `byte` is in base64's alphabet, `=` left out, which only pads its end.
fn is_base64(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/')
}

/// Whether `byte` is in the alphabet of base64 for URLs, which has `-` and `_` for `+` and `/`.
fn is_base64url(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')
}

/// Looks for AWS's secret access key after its name at the start of `rest`, which starts at `at`
/// in its text: `secret`, `access`, and `key` in any case, with or without `_` or `-` between
/// them, as `aws_secret_access_key` and `SecretAccessKey` end. The key is the next 40 characters
/// of base64, and nothing says more about it, so a text without the name isn't searched for one.
fn aws_secret_access_key(rest: &[u8], at: usize) -> Option<Look> {
    let rest = rest.get(..AWS_SECRET_WINDOW).unwrap_or(rest);
    let mut after = rest;
    for word in ["secret", "access", "key"] {
        if word != "secret"
            && let [b'_' | b'-', next @ ..] = after
        {
            after = next;
        }
        let (start, next) = after.split_at_checked(word.len())?;
        if !start.eq_ignore_ascii_case(word.as_bytes()) {
            return None;
        }
        after = next;
    }
    let gap = leading(after, |byte| !is_base64(byte) && byte != b'\n');
    let secret = leading(after.get(gap.len()..)?, is_base64);
    if gap.len() > AWS_SECRET_GAP
        || gap.is_empty()
        || secret.len() != AWS_SECRET
        || is_example(secret, AWS_SECRET)
    {
        return None;
    }
    let start = at + (rest.len() - after.len()) + gap.len();
    let end = start + AWS_SECRET;
    let credential = Credential {
        span: start..end,
        kind: "AWS secret access key",
        prefix: "",
    };
    Some(Look::Credential(credential, end))
}

/// Credentials made up while the tests run, so that no text in the repository looks like one.
#[cfg(test)]
pub(super) mod samples {
    use crate::test_rng::TestRng;

    /// The letters and digits.
    pub(crate) const BASE62: &str =
        "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

    /// `length` characters of `alphabet`, the same ones for the same `seed`.
    pub(crate) fn random(seed: u64, alphabet: &str, length: usize) -> String {
        let alphabet: Vec<char> = alphabet.chars().collect();
        let mut rng = TestRng::new(seed);
        (0..length).map(|_| *rng.pick(&alphabet)).collect()
    }

    /// A GitHub personal access token.
    pub(crate) fn github(seed: u64) -> String {
        format!("ghp_{}", random(seed, BASE62, 36))
    }

    /// A private key of three lines with `label` in its first and last ones, and `line_break`
    /// after each but the last.
    pub(crate) fn private_key(seed: u64, label: &str, line_break: &str) -> String {
        let base64 = format!("{BASE62}+/");
        let (full, rest) = (random(seed, &base64, 128), random(seed + 1, &base64, 20));
        let (first, second) = full.split_at(64);
        ["BEGIN", first, second, &rest, "END"]
            .map(|line| match line {
                "BEGIN" | "END" => format!("-----{line} {label}-----"),
                line => line.to_owned(),
            })
            .join(line_break)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use super::samples::{BASE62, github, private_key, random};
    use super::*;
    use crate::test_rng::TestRng;

    /// Each credential in `text`: where it is, what it is, and how it is shown.
    fn found(text: &str) -> Vec<(Range<usize>, &'static str, String)> {
        find(text.as_bytes())
            .map(|credential| {
                let masked = credential.masked();
                (credential.span, credential.kind, masked)
            })
            .collect()
    }

    /// Checks that `credential`, which `before` and `after` surround, is the only one found there.
    fn check(before: &str, credential: &str, after: &str, kind: &str, masked: &str) {
        let text = format!("{before}{credential}{after}");
        let span = before.len()..before.len() + credential.len();
        assert_eq!(
            found(&text),
            [(span, found(&text)[0].1, masked.to_owned())],
            "{text:?}"
        );
        assert_eq!(found(&text)[0].1, kind, "{text:?}");
    }

    /// The bytes that `format` lets follow a prefix, as text.
    fn alphabet(format: &Format) -> String {
        (0..=u8::MAX)
            .filter(|byte| (format.allows)(*byte))
            .map(char::from)
            .collect()
    }

    #[test]
    fn finds_each_kind_of_credential_in_the_shape_its_owner_gives_it() {
        let digits = "0123456789";
        let upper = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let hex = "0123456789abcdef";
        let url = format!("{BASE62}-_");
        let jwt = [
            random(1, &url, 36),
            random(2, &url, 200),
            random(3, &url, 342),
        ]
        .join(".");
        let cases = [
            ("GitHub token", "ghp_", random(4, BASE62, 36)),
            ("GitHub token", "gho_", random(5, BASE62, 36)),
            ("GitHub token", "ghs_", format!("123456_{jwt}")),
            (
                "GitHub token",
                "github_pat_",
                format!("{}_{}", random(6, BASE62, 22), random(7, BASE62, 59)),
            ),
            ("GitLab token", "glpat-", random(8, &url, 20)),
            (
                "GitLab token",
                "glrt-",
                format!("t1_{}", random(9, &url, 20)),
            ),
            ("npm access token", "npm_", random(10, BASE62, 36)),
            (
                "PyPI API token",
                "pypi-AgEIcHlwaS5vcmc",
                random(11, &url, 157),
            ),
            ("crates.io API token", "cio", random(12, BASE62, 32)),
            ("AWS access key ID", "AKIA", random(13, upper, 16)),
            ("Anthropic API key", "sk-ant-api03-", random(14, &url, 95)),
            ("Anthropic API key", "sk-ant-admin01-", random(15, &url, 95)),
            ("OpenAI API key", "sk-proj-", random(16, &url, 156)),
            ("OpenAI API key", "sk-", random(17, BASE62, 48)),
            ("Stripe live secret key", "sk_live_", random(18, BASE62, 99)),
            ("webhook signing secret", "whsec_", random(19, BASE62, 32)),
            (
                "Slack token",
                "xoxb-",
                format!(
                    "{}-{}-{}",
                    random(20, digits, 12),
                    random(21, digits, 13),
                    random(22, BASE62, 24)
                ),
            ),
            (
                "Slack token",
                "xoxe.xoxp-",
                format!("1-{}", random(23, BASE62, 160)),
            ),
            (
                "Slack token",
                "xapp-",
                format!(
                    "1-A{}-{}-{}",
                    random(24, upper, 10),
                    random(25, digits, 13),
                    random(26, hex, 64)
                ),
            ),
            (
                "Slack webhook URL",
                "hooks.slack.com/services/",
                format!(
                    "T{}/B{}/{}",
                    random(27, upper, 9),
                    random(28, upper, 10),
                    random(29, BASE62, 24)
                ),
            ),
        ];
        for (kind, prefix, secret) in cases {
            check(
                "url = \"https://",
                &format!("{prefix}{secret}"),
                "\"\n",
                kind,
                &format!("{prefix}[REDACTED]"),
            );
        }
    }

    #[test]
    fn finds_every_prefix_with_enough_after_it_and_not_with_one_character_less() {
        for (seed, format) in (0..).zip(FORMATS) {
            let (Length::AtLeast(least) | Length::Exactly(least)) = format.length;
            for prefix in format.prefixes {
                let credential = format!("{prefix}{}", random(seed, &alphabet(format), least));
                check(
                    "=",
                    &credential,
                    " ",
                    format.kind,
                    &format!("{prefix}[REDACTED]"),
                );
                let short = &credential[..credential.len() - 1];
                assert_eq!(found(short), [], "{}: {short}", format.kind);
            }
        }
    }

    #[test]
    fn finds_a_prefix_before_any_shorter_one_that_it_starts_with() {
        for format in FORMATS {
            for (index, prefix) in format.prefixes.iter().enumerate() {
                let earlier = &format.prefixes[..index];
                assert!(
                    !earlier.iter().any(|earlier| prefix.starts_with(earlier)),
                    "{prefix} comes after a prefix it starts with"
                );
            }
        }
    }

    #[test]
    fn looks_up_the_first_two_bytes_of_each_form_and_no_others() {
        for (place, table) in [(0, FIRST), (1, SECOND)] {
            // The compiler made both tables, so no other test runs this function.
            assert_eq!(with_byte(place), table);
            for byte in u8::MIN..=u8::MAX {
                let has_it = |start: &&str| start.as_bytes()[place] == byte;
                let others = ["--", "se", "SE"].iter().any(has_it);
                let mut expected = if others { OTHERS } else { 0 };
                for (index, format) in FORMATS.iter().enumerate() {
                    if format.prefixes.iter().any(has_it) {
                        expected |= 1 << index;
                    }
                }
                assert_eq!(table[usize::from(byte)], expected, "{place}: {byte}");
            }
        }
    }

    #[test]
    fn finds_a_crates_io_token_only_with_exactly_32_characters() {
        let token = format!("cio{}", random(1, BASE62, 32));
        check("", &token, "", "crates.io API token", "cio[REDACTED]");
        assert_eq!(found(&format!("{token}x")), []);
    }

    #[test]
    fn finds_a_credential_only_where_a_word_starts() {
        let token = github(1);
        for before in [
            "", " ", "=", "\"", "_", "-", "/", "é", "\\n", "\\r", "\\t", "%3D", "%0a", "\\x22",
            "\\u003d", "\\u003D",
        ] {
            check(before, &token, "", "GitHub token", "ghp_[REDACTED]");
        }
        for before in [
            "a", "Z", "0", "\\x", "%3G", "%ZD", "3D", "\\x2g", "\\u003g", "\\u03d", "u003d",
        ] {
            assert_eq!(found(&format!("{before}{token}")), [], "{before:?}");
        }
        // Such a name is common: a word that ends in `sk`, a hyphen, and a hash.
        let hash = random(2, "0123456789abcdef", 32);
        assert_eq!(found(&format!("task-{hash} disk-{hash}")), []);
        check(
            "",
            &format!("sk-{hash}"),
            "",
            "OpenAI API key",
            "sk-[REDACTED]",
        );
    }

    #[test]
    fn finds_nothing_in_examples_and_near_misses() {
        let texts = [
            // Names, and prefixes on their own.
            "ghp_ github_pat_ glpat- npm_ sk- sk-ant- sk_live_ xoxb- AKIA cio pypi-AgEIcHlwaS5vcmc"
                .to_owned(),
            "npm_config_registry npm_lifecycle_event sk_live_key xoxb-token".to_owned(),
            "-----BEGIN PRIVATE KEY----- and -----BEGIN OPENSSH PRIVATE KEY-----".to_owned(),
            // Words where the secret goes.
            "GITLAB_TOKEN=glpat-your-gitlab-token-goes-here".to_owned(),
            "GITLAB_TOKEN=glpat-YOUR_GITLAB_TOKEN_GOES_HERE".to_owned(),
            "sk_live_your_stripe_secret_key_goes_here".to_owned(),
            "sk-ant-your-anthropic-api-key-goes-here".to_owned(),
            "github_pat_your_fine_grained_personal_access_token_goes_here".to_owned(),
            "https://hooks.slack.com/services/your/webhook/url/goes/here/please".to_owned(),
            // One character over and over, and Slack's own examples.
            format!("ghp_{}", "x".repeat(36)),
            format!("glpat-{}", "X".repeat(20)),
            format!("AKIA{}", "X".repeat(16)),
            format!("sk-proj-{}", "0".repeat(48)),
            format!(
                "xoxb-{}-{}-{}",
                "0".repeat(12),
                "0".repeat(12),
                "X".repeat(24)
            ),
            format!(
                "https://hooks.slack.com/services/T{}/B{}/{}",
                "0".repeat(8),
                "0".repeat(8),
                "X".repeat(24)
            ),
            "xoxe-1-Your-Refresh-Token".to_owned(),
            // AWS's own examples end so.
            format!(
                "AKIA{}EXAMPLE",
                random(1, "ABCDEFGHJKLMNPQRSTUVWXYZ234567", 9)
            ),
            format!(
                "aws_secret_access_key = {}EXAMPLEKEY",
                random(2, BASE62, 30)
            ),
            // Other things that look random: a hash, and a UUID.
            random(3, "0123456789abcdef", 40),
            "550e8400-e29b-41d4-a716-446655440000".to_owned(),
            // Keys that may be public.
            format!("pk_live_{}", random(4, BASE62, 99)),
            format!(
                "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----",
                random(5, BASE62, 64)
            ),
            String::new(),
        ];
        for text in texts {
            assert_eq!(found(&text), [], "{text}");
        }
    }

    #[test]
    fn tells_an_example_only_by_the_start_of_the_secret() {
        // The same line of dashes that ends a comment, right after a token.
        let token = format!("glpat-{}", random(1, BASE62, 20));
        check(
            "",
            &format!("{token}----------"),
            " */",
            "GitLab token",
            "glpat-[REDACTED]",
        );
        // Seven of a kind in a row can still be a token; eight are an example.
        let rest = random(2, BASE62, 29);
        assert_eq!(found(&format!("ghp_{}{rest}", "x".repeat(7))).len(), 1);
        assert_eq!(found(&format!("ghp_{}{rest}", "x".repeat(8))), []);
    }

    #[test]
    fn reads_a_long_example_only_once() {
        // Each `sk_live_` here could start a key, so searching each one to the end of the text
        // would take time that grows with the square of its length.
        let text = "sk_live_".repeat(1000);
        let looked = look(text.as_bytes(), 0, forms(b's', b'k'));
        assert_eq!(looked, Look::Example(text.len()));
        assert_eq!(found(&text), []);
        let token = github(1);
        check(
            &format!("{text} "),
            &token,
            "",
            "GitHub token",
            "ghp_[REDACTED]",
        );
    }

    #[test]
    fn searches_a_long_run_of_starts_in_time_that_grows_only_with_its_length() {
        // Any of these could start a credential. Reading on from each one to the end of the run
        // would take time that grows with the square of the text's length: minutes for a text
        // this long, instead of milliseconds. The clock only turns that wait into a failure.
        let prefixes = FORMATS.iter().flat_map(|format| format.prefixes).copied();
        let others = ["secretaccesskey", "secret_access_key", PRIVATE_KEYS[0]];
        for start in prefixes.chain(others) {
            let text = start.repeat((1 << 19) / start.len());
            let (done, search) = mpsc::channel();
            thread::spawn(move || done.send(find(text.as_bytes()).count()));
            let found = search.recv_timeout(Duration::from_secs(10));
            // The whole run is one credential, or none when it is an example or too short.
            assert!(matches!(found, Ok(0 | 1)), "{start}: {found:?}");
        }
    }

    #[test]
    fn finds_a_private_key_with_each_label() {
        for label in [
            "PRIVATE KEY",
            "ENCRYPTED PRIVATE KEY",
            "RSA PRIVATE KEY",
            "EC PRIVATE KEY",
            "DSA PRIVATE KEY",
            "SM2 PRIVATE KEY",
            "OPENSSH PRIVATE KEY",
            "PGP PRIVATE KEY BLOCK",
        ] {
            for line_break in ["\n", "\r\n", "\\n", "\n    ", "\\n\" +\n  \""] {
                let key = private_key(1, label, line_break);
                let (whole, last_line) = key.split_at(key.rfind("-----END").unwrap());
                check(
                    "key: \"",
                    whole,
                    &format!("{last_line}\"\n"),
                    "private key",
                    &format!("-----BEGIN {label}-----[REDACTED]"),
                );
            }
        }
        assert_eq!(PRIVATE_KEYS.len(), 8);
    }

    #[test]
    fn finds_a_private_key_whose_lines_follow_headers() {
        let line = random(1, BASE62, 64);
        for headers in [
            "Proc-Type: 4,ENCRYPTED\nDEK-Info: AES-256-CBC,0011223344556677\n\n",
            "Version: GnuPG v2\nComment: made for a test\n\n",
        ] {
            let text = format!("-----BEGIN RSA PRIVATE KEY-----\n{headers}{line}\n");
            assert_eq!(found(&text).len(), 1, "{headers:?}");
        }
        let far = " ".repeat(KEY_WINDOW - KEY_LINE);
        let key = format!("-----BEGIN PRIVATE KEY-----{far}{line}");
        assert_eq!(found(&key).len(), 1);
        let too_far = format!("-----BEGIN PRIVATE KEY----- {far}{line}");
        assert_eq!(found(&too_far), []);
    }

    #[test]
    fn finds_a_private_key_without_its_last_line_and_what_follows_it() {
        let (first, second, token) = (random(1, BASE62, 64), random(2, BASE62, 64), github(3));
        let key = format!("-----BEGIN PRIVATE KEY-----\n{first}\n{second}\n\nTOKEN={token}\n");
        let start = key.len() - token.len() - 1;
        for after in ["", "-----BEGIN CERTIFICATE-----\n"] {
            let text = format!("{key}{after}");
            assert_eq!(
                found(&text),
                [
                    (
                        0..key.len(),
                        "private key",
                        "-----BEGIN PRIVATE KEY-----[REDACTED]".to_owned()
                    ),
                    (
                        start..start + token.len(),
                        "GitHub token",
                        "ghp_[REDACTED]".to_owned()
                    ),
                ]
            );
            // Any of the text after the first line may be the key, so all of it is cut.
            assert_eq!(
                mask(&text),
                format!("-----BEGIN PRIVATE KEY-----[REDACTED]{after}")
            );
        }
    }

    #[test]
    fn finds_no_private_key_without_a_line_of_base64() {
        let short = random(1, BASE62, KEY_LINE - 1);
        for text in [
            format!("-----BEGIN PRIVATE KEY-----\n{short}\n-----END PRIVATE KEY-----"),
            "-----BEGIN PRIVATE KEY-----\n...\n-----END PRIVATE KEY-----".to_owned(),
            format!(
                "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----",
                "x".repeat(64)
            ),
            // A path has only characters of base64 too.
            "-----BEGIN PRIVATE KEY----- https://example.com/docs/keys/how/to/make/one/for/a/server"
                .to_owned(),
            // The full line comes after another first line, not this one's.
            format!("-----BEGIN PRIVATE KEY-----\n-----BEGIN CERTIFICATE-----\n{short}x\n"),
            "-----BEGIN PRIVATE KEY-----".to_owned(),
        ] {
            assert_eq!(found(&text), [], "{text}");
        }
    }

    #[test]
    fn finds_aws_s_secret_access_key_after_its_name() {
        let secret = random(1, &format!("{BASE62}+/"), 40);
        for (before, after) in [
            ("aws_secret_access_key = ", "\n"),
            ("export AWS_SECRET_ACCESS_KEY=", ""),
            ("AWS_SECRET_ACCESS_KEY='", "'"),
            ("\"SecretAccessKey\": \"", "\","),
            ("\\\"SecretAccessKey\\\": \\\"", "\\\""),
            ("awsSecretAccessKey: \"", "\""),
            ("<SecretAccessKey>", "</SecretAccessKey>"),
            ("--secret-access-key ", " "),
            ("os.environ[\"AWS_SECRET_ACCESS_KEY\"] = \"", "\""),
            ("secretaccesskey:               ", "\n"),
            // The longest name and the longest gap.
            ("secret_access_key=               ", "\n"),
        ] {
            check(
                before,
                &secret,
                after,
                "AWS secret access key",
                "[REDACTED]",
            );
        }
    }

    #[test]
    fn finds_no_aws_secret_access_key_without_its_name_and_its_length() {
        let secret = random(1, BASE62, 40);
        for text in [
            secret.clone(),
            format!("aws_access_key = {secret}"),
            format!("aws_secret_key = {secret}"),
            format!("secret_access_token = {secret}"),
            format!("aws_secret_access_key{secret}"),
            format!("aws_secret_access_key = {}", &secret[1..]),
            format!("aws_secret_access_key = {secret}x"),
            format!("aws_secret_access_key =\n{secret}"),
            format!(
                "aws_secret_access_key{}{secret}",
                " ".repeat(AWS_SECRET_GAP + 1)
            ),
            // One character too many, after the longest name and the longest gap.
            format!("secret_access_key{}{secret}x", " ".repeat(AWS_SECRET_GAP)),
            format!("aws_secret_access_key = {}", "x".repeat(40)),
            "aws_secret_access_key = ${{ secrets.AWS_SECRET_ACCESS_KEY }}".to_owned(),
            "aws_secret_access_key".to_owned(),
            "secret".to_owned(),
            "s".to_owned(),
        ] {
            assert_eq!(found(&text), [], "{text}");
        }
    }

    #[test]
    fn gives_each_credential_of_a_text_once_and_in_order() {
        let id = format!("AKIA{}", random(1, "ABCDEFGHJKLMNPQRSTUVWXYZ234567", 16));
        let secret = random(2, BASE62, 40);
        let rotating = format!("xoxe.xoxb-1-{}", random(3, BASE62, 60));
        let text = format!(
            "aws_access_key_id = {id}\naws_secret_access_key = {secret}\nslack = {rotating}\n"
        );
        let kinds: Vec<_> = found(&text)
            .into_iter()
            .map(|(span, kind, masked)| (text[span].to_owned(), kind, masked))
            .collect();
        assert_eq!(
            kinds,
            [
                (id, "AWS access key ID", "AKIA[REDACTED]".to_owned()),
                (secret, "AWS secret access key", "[REDACTED]".to_owned()),
                (rotating, "Slack token", "xoxe.xoxb-[REDACTED]".to_owned()),
            ]
        );
    }

    #[test]
    fn mask_cuts_each_credential_down_to_its_prefix() {
        let (first, second) = (github(1), github(2));
        assert_eq!(
            mask(&format!("é {first}, {second}.txt")),
            "é ghp_[REDACTED], ghp_[REDACTED]"
        );
        assert_eq!(mask("no token here"), "no token here");
        assert_eq!(mask(""), "");
    }

    #[test]
    fn finds_generated_credentials_among_generated_text_and_masks_them_all() {
        let noise = [
            "let key = ",
            "\"",
            "\n",
            " ",
            "é",
            "::",
            "=",
            "(",
            ")",
            "https://",
            "-----",
            "s",
            "S",
            "secret_",
            "\\",
            "%",
            "ghp_",
            "sk-",
            "0",
            "// ",
        ];
        for seed in 0..512 {
            let mut rng = TestRng::new(seed);
            let mut text = String::new();
            let mut expected = Vec::new();
            for _ in 0..rng.below(8) {
                for _ in 0..rng.below(6) {
                    text.push_str(rng.pick(&noise));
                }
                // A space, so that the credential starts a word whatever comes before it.
                text.push(' ');
                let format = rng.pick(FORMATS);
                let prefix = *rng.pick(format.prefixes);
                let (Length::AtLeast(length) | Length::Exactly(length)) = format.length;
                // None of these seeds gives a secret that looks like an example.
                let secret = random(rng.next_u64(), &alphabet(format), length);
                let start = text.len();
                text.push_str(prefix);
                text.push_str(&secret);
                expected.push((
                    start..text.len(),
                    format.kind,
                    format!("{prefix}[REDACTED]"),
                ));
                text.push(' ');
            }
            assert_eq!(found(&text), expected, "seed {seed}: {text:?}");
            let masked = mask(&text);
            for (span, ..) in expected {
                assert!(!masked.contains(&text[span]), "seed {seed}: {masked:?}");
            }
            assert_eq!(found(&masked), [], "seed {seed}: {masked:?}");
            assert_eq!(mask(&masked), masked, "seed {seed}");
        }
    }

    #[test]
    fn reads_any_bytes_without_a_panic() {
        for seed in 0..256 {
            let mut rng = TestRng::new(seed);
            let mut bytes = Vec::new();
            for _ in 0..rng.below(64) {
                match rng.below(3) {
                    0 => bytes.push(rng.next_u64().to_le_bytes()[0]),
                    1 => bytes.extend_from_slice(rng.pick(PRIVATE_KEYS).as_bytes()),
                    _ => {
                        let format = rng.pick(FORMATS);
                        bytes.extend_from_slice(rng.pick(format.prefixes).as_bytes());
                        let length = rng.below(80);
                        bytes.extend(random(rng.next_u64(), &alphabet(format), length).bytes());
                    }
                }
            }
            let found: Vec<_> = find(&bytes).collect();
            for (index, credential) in found.iter().enumerate() {
                let Range { start, end } = credential.span;
                assert!(start < end && end <= bytes.len(), "seed {seed}");
                for earlier in &found[..index] {
                    assert!(earlier.span.start < start, "seed {seed}");
                    // Only a private key without its last line can have another in its span.
                    if earlier.span.end > start {
                        assert_eq!(earlier.kind, "private key", "seed {seed}");
                    }
                }
            }
        }
    }
}
