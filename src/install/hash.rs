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

//! The 64-bit FNV-1a hash, which tells whether a file changed since Agenticforge wrote it.
//!
//! FNV-1a is defined in RFC 9923, "The FNV Non-Cryptographic Hash Algorithm" (FNV in
//! `docs/specs.md`). It is fast and short, but anyone can make two inputs with the same hash, so
//! it detects edits and is never a security check (`docs/02-dependency-policy.md`).

use std::io;

/// The 64-bit offset basis, `0xCBF29CE484222325`, from RFC 9923, Table 2.
const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// The 64-bit FNV prime, 2^40 + 2^8 + `0xB3`, from RFC 9923, Table 1.
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// Returns the 64-bit FNV-1a hash of `bytes`.
///
/// # Examples
///
/// ```
/// use agenticforge::install::fnv1a;
///
/// assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
/// ```
#[must_use]
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hasher = Fnv1a::new();
    hasher.update(bytes);
    hasher.finish()
}

/// An FNV-1a hash fed in pieces, so a file can be hashed without reading it into memory whole.
/// As an [`io::Write`], it takes what [`io::copy`] reads from a file.
pub(crate) struct Fnv1a(u64);

impl Fnv1a {
    /// Starts a hash of no bytes.
    pub(crate) const fn new() -> Self {
        Self(OFFSET_BASIS)
    }

    /// Feeds `bytes` into the hash: for each byte, XOR it in, then multiply by the prime, modulo
    /// 2^64.
    pub(crate) fn update(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(PRIME);
        }
    }

    /// The hash of every byte fed in so far.
    pub(crate) const fn finish(&self) -> u64 {
        self.0
    }
}

impl io::Write for Fnv1a {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    /// The 64-bit values of `FNV64svalues` in RFC 9923, Section 8.3, which hash each string
    /// without its terminating zero byte.
    #[test]
    fn matches_the_test_values_of_rfc_9923() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(b"foobar"), 0x8594_4171_f739_67e8);
    }

    /// The 64-bit values of `FNV64bvalues` in RFC 9923, Section 8.3, which hash each string with
    /// its terminating zero byte.
    #[test]
    fn matches_the_test_values_of_rfc_9923_with_a_zero_byte() {
        assert_eq!(fnv1a(b"\0"), 0xaf63_bd4c_8601_b7df);
        assert_eq!(fnv1a(b"a\0"), 0x089b_e207_b544_f1e4);
        assert_eq!(fnv1a(b"foobar\0"), 0x3453_1ca7_168b_8f38);
    }

    #[test]
    fn hashing_in_pieces_gives_the_same_hash() {
        let mut hasher = Fnv1a::new();
        hasher.update(b"foo");
        assert_eq!(hasher.write(b"ba").unwrap(), 2);
        hasher.flush().unwrap();
        hasher.write_all(b"r").unwrap();
        assert_eq!(hasher.finish(), fnv1a(b"foobar"));
    }
}
