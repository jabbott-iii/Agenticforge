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

//! `TestRng`, the seeded pseudo-random generator for property tests.
//!
//! A property test checks a law, such as `parse(write(x)) == x`, on values the generator makes.
//! The generator is seeded, never read from the clock, so a test that fails names its seed and
//! runs the same way again with it (`docs/04-quality.md`, "First-party test tools"). It is
//! compiled only for the library's tests, and it is no source of randomness for anything else.

/// A generator with 64 bits of state, a fixed increment, and a mixing function.
///
/// The algorithm is Sebastiano Vigna's `splitmix64.c` (2015, dedicated to the public domain),
/// the fixed-increment version of Java 8's `SplittableRandom`, written here in Rust.
#[derive(Clone, Debug)]
pub(crate) struct TestRng {
    state: u64,
}

impl TestRng {
    /// A generator whose sequence depends only on `seed`.
    pub(crate) fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next 64 bits.
    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number from 0 up to, but not including, `bound`, or 0 when `bound` is 0 or 1.
    ///
    /// It takes the remainder, so smaller numbers come up a little more often when `bound`
    /// doesn't divide 2^64: by less than one part in 2^54 for a bound under 1,024, which no test
    /// here can notice.
    pub(crate) fn below(&mut self, bound: usize) -> usize {
        let bound = u64::try_from(bound).unwrap_or(u64::MAX);
        if bound < 2 {
            return 0;
        }
        // The remainder is below `bound`, which came from a `usize`.
        usize::try_from(self.next_u64() % bound).unwrap_or_default()
    }

    /// One of `items`, each as likely as the others.
    ///
    /// # Panics
    ///
    /// Panics when `items` is empty, which is a mistake in the test.
    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let index = self.below(items.len());
        &items[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_the_reference_sequence() {
        // The first outputs of Vigna's `splitmix64.c` for the states 0 and 2^64 - 1, computed
        // by a separate Python transcription of it.
        let mut rng = TestRng::new(0);
        assert_eq!(rng.next_u64(), 0xe220_a839_7b1d_cdaf);
        assert_eq!(rng.next_u64(), 0x6e78_9e6a_a1b9_65f4);
        assert_eq!(rng.next_u64(), 0x06c4_5d18_8009_454f);
        assert_eq!(TestRng::new(u64::MAX).next_u64(), 0xe4d9_7177_1b65_2c20);
    }

    #[test]
    fn repeats_its_sequence_for_the_same_seed() {
        let mut first = TestRng::new(42);
        let mut second = TestRng::new(42);
        let mut other = TestRng::new(43);
        let first: Vec<u64> = (0..8).map(|_| first.next_u64()).collect();
        let second: Vec<u64> = (0..8).map(|_| second.next_u64()).collect();
        let other: Vec<u64> = (0..8).map(|_| other.next_u64()).collect();
        assert_eq!(first, second);
        assert_ne!(first, other);
    }

    #[test]
    fn stays_below_the_bound_and_reaches_every_number_under_it() {
        let mut rng = TestRng::new(7);
        let mut seen = [false; 5];
        for _ in 0..200 {
            let number = rng.below(5);
            assert!(number < 5, "{number}");
            seen[number] = true;
        }
        assert_eq!(seen, [true; 5]);
    }

    #[test]
    fn gives_zero_below_zero_and_one() {
        let mut rng = TestRng::new(7);
        assert_eq!(rng.below(0), 0);
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn picks_every_item() {
        let mut rng = TestRng::new(3);
        let items = ['a', 'b', 'c'];
        let mut seen = Vec::new();
        for _ in 0..100 {
            let item = *rng.pick(&items);
            if !seen.contains(&item) {
                seen.push(item);
            }
        }
        seen.sort_unstable();
        assert_eq!(seen, items);
    }
}
