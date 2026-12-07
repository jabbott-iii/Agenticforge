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

//! The number syntax that `agenticforge add` and the prompt read: entry numbers and ranges, such
//! as `3 7 12-14` or `3,7,12-14`.
//!
//! The text comes from whoever runs the command, so it is untrusted: a range is measured before it
//! is expanded, and no more than [`MAX_NUMBERS`] numbers come from one input, so a typo such as
//! `1-100000` is refused instead of planned.

use std::collections::BTreeSet;

/// The most numbers that one input expands to, counting each number in each range, and a number
/// typed twice twice.
pub(crate) const MAX_NUMBERS: u64 = 1000;

/// Why a text isn't entry numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NumbersError {
    /// This item is neither a number nor a range of two numbers.
    Invalid(String),
    /// This range ends before it starts.
    Backward(String),
    /// The items expand to more than [`MAX_NUMBERS`] numbers.
    TooMany,
}

/// Reads entry numbers from `texts`, and returns each number once.
///
/// Each text holds items separated by commas, spaces, or tabs, and a run of them counts as one.
/// An item is a number, one or more of the digits 0 to 9 up to `u32::MAX`, or a range `a-b` of
/// two numbers with `a <= b`, which stands for every number from `a` to `b`. Texts with no items
/// give no numbers. Whether an entry has each number is for the caller to check.
pub(crate) fn parse<'a>(
    texts: impl IntoIterator<Item = &'a str>,
) -> Result<BTreeSet<u32>, NumbersError> {
    let mut numbers = Numbers::default();
    for text in texts {
        numbers.read(text)?;
    }
    Ok(numbers.into_set())
}

/// Entry numbers read from one input so far, one text at a time, as [`parse`] reads them.
#[derive(Debug, Default)]
pub(crate) struct Numbers {
    /// Each number read so far, once.
    numbers: BTreeSet<u32>,
    /// How many numbers the items read so far expand to, counting repeats.
    count: u64,
}

impl Numbers {
    /// Reads the items in `text`, and adds their numbers.
    pub(crate) fn read(&mut self, text: &str) -> Result<(), NumbersError> {
        let items = text.split([',', ' ', '\t']).filter(|item| !item.is_empty());
        for item in items {
            let (first, last) = range(item)?;
            self.count += u64::from(last - first) + 1;
            if self.count > MAX_NUMBERS {
                return Err(NumbersError::TooMany);
            }
            self.numbers.extend(first..=last);
        }
        Ok(())
    }

    /// Every number read, each once, in order.
    pub(crate) fn into_set(self) -> BTreeSet<u32> {
        self.numbers
    }
}

/// Reads one item: a number, as a range of one, or a range.
fn range(item: &str) -> Result<(u32, u32), NumbersError> {
    let invalid = || NumbersError::Invalid(item.to_owned());
    let (first, last) = if let Some((first, last)) = item.split_once('-') {
        (
            number(first).ok_or_else(invalid)?,
            number(last).ok_or_else(invalid)?,
        )
    } else {
        let only = number(item).ok_or_else(invalid)?;
        (only, only)
    };
    if first > last {
        return Err(NumbersError::Backward(item.to_owned()));
    }
    Ok((first, last))
}

/// Reads an entry number: one or more of the digits 0 to 9, for a number up to `u32::MAX`. A
/// sign, a space, or another script's digits make it no number.
pub(crate) fn number(text: &str) -> Option<u32> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(texts: &[&str]) -> Result<Vec<u32>, NumbersError> {
        parse(texts.iter().copied()).map(|numbers| numbers.into_iter().collect())
    }

    fn invalid(item: &str) -> Result<Vec<u32>, NumbersError> {
        Err(NumbersError::Invalid(item.to_owned()))
    }

    #[test]
    fn reads_one_number() {
        assert_eq!(numbers(&["7"]), Ok(vec![7]));
        assert_eq!(numbers(&["007"]), Ok(vec![7]));
        assert_eq!(numbers(&["0"]), Ok(vec![0]));
        assert_eq!(numbers(&["4294967295"]), Ok(vec![u32::MAX]));
    }

    #[test]
    fn reads_numbers_separated_by_spaces_commas_or_tabs() {
        let expected = Ok(vec![3, 7, 12, 13, 14]);
        assert_eq!(numbers(&["3 7 12-14"]), expected);
        assert_eq!(numbers(&["3,7,12-14"]), expected);
        assert_eq!(numbers(&["3, 7,\t12-14"]), expected);
        assert_eq!(numbers(&["3", "7,12-14"]), expected);
        assert_eq!(numbers(&[",3,,7 ,", "", " 12-14 "]), expected);
    }

    #[test]
    fn gives_each_number_once_in_order() {
        assert_eq!(numbers(&["9 1-3 2 9"]), Ok(vec![1, 2, 3, 9]));
    }

    #[test]
    fn reads_a_range_of_one_and_the_largest_range_end() {
        assert_eq!(numbers(&["5-5"]), Ok(vec![5]));
        assert_eq!(
            numbers(&["4294967294-4294967295"]),
            Ok(vec![u32::MAX - 1, u32::MAX])
        );
    }

    #[test]
    fn gives_no_numbers_for_no_items() {
        assert_eq!(numbers(&[]), Ok(vec![]));
        assert_eq!(numbers(&["", " ", ",", " ,\t"]), Ok(vec![]));
    }

    #[test]
    fn rejects_an_item_that_is_not_a_number_or_a_range() {
        // A sign, a fraction, a word, one past `u32::MAX`, an Arabic-Indic digit one, a range
        // with a missing end, a range of three, a range with a word, and a line break.
        for item in [
            "+5",
            "1.5",
            "one",
            "4294967296",
            "\u{661}",
            "3-",
            "-3",
            "-",
            "1-2-3",
            "1-x",
            "x-1",
            "4\n",
        ] {
            assert_eq!(numbers(&[item]), invalid(item), "{item:?}");
        }
    }

    #[test]
    fn rejects_the_first_bad_item() {
        assert_eq!(numbers(&["1 x y"]), invalid("x"));
        assert_eq!(
            numbers(&["5-3", "x"]),
            Err(NumbersError::Backward("5-3".to_owned()))
        );
    }

    #[test]
    fn rejects_a_range_that_ends_before_it_starts() {
        assert_eq!(
            numbers(&["14-12"]),
            Err(NumbersError::Backward("14-12".to_owned()))
        );
    }

    #[test]
    fn reads_up_to_1000_numbers_and_rejects_one_more() {
        assert_eq!(numbers(&["1-1000"]).map(|numbers| numbers.len()), Ok(1000));
        assert_eq!(numbers(&["1-1001"]), Err(NumbersError::TooMany));
        assert_eq!(
            numbers(&["1-999", "5", "6"]),
            Err(NumbersError::TooMany),
            "a number typed twice counts twice"
        );
        assert_eq!(
            numbers(&["0-4294967295"]),
            Err(NumbersError::TooMany),
            "the largest range is measured, not expanded"
        );
    }

    #[test]
    fn number_reads_only_ascii_digits() {
        assert_eq!(number("12"), Some(12));
        assert_eq!(number(""), None);
        assert_eq!(number(" 12"), None);
        assert_eq!(number("12a"), None);
    }
}
