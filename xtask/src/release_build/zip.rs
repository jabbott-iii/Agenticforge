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

//! The ZIP archives of the Windows targets, written stored: each file's bytes kept as they are,
//! without compression, because `cargobay-codec` 0.1.0 has no DEFLATE (ADR-0016,
//! `cargobay-codec` reads and writes JSON and TOML).
//!
//! The format is PKWARE's APPNOTE 6.3.11 (ZIP in `docs/specs.md`). The writer uses only what
//! version 1.0 of it defines: no compression, no encryption, no data descriptors, and no ZIP64. So
//! an archive holds at most 65,535 files, and every size and offset in it fits in four bytes,
//! under 4 GiB.

use std::fmt;

/// The signature of a local file header (APPNOTE 4.3.7).
const LOCAL_HEADER: u32 = 0x0403_4b50;

/// The signature of a central directory file header (APPNOTE 4.3.12).
const CENTRAL_HEADER: u32 = 0x0201_4b50;

/// The signature of the end of central directory record (APPNOTE 4.3.16).
const END_OF_DIRECTORY: u32 = 0x0605_4b50;

/// Version 1.0 of the format, for "version made by" and "version needed to extract". The lower
/// byte is the version times 10. The upper byte of "version made by", 0, says that the file
/// attributes are MS-DOS's, the system of the archives' Windows users (APPNOTE 4.4.2, 4.4.3).
const VERSION: u16 = 10;

/// Compression method 0, "stored (no compression)" (APPNOTE 4.4.5).
const STORED: u16 = 0;

/// The time of every entry, in MS-DOS format (APPNOTE 4.4.6): midnight.
const DOS_TIME: u16 = 0;

/// The date of every entry, in MS-DOS format: January 1, 1980, the earliest date the format
/// holds, as the year from 1980 in bits 9 to 15, the month in bits 5 to 8, and the day in bits 0
/// to 4. One date for every file means the same files always give the same archive.
const DOS_DATE: u16 = (1 << 5) | 1;

/// The reflected form of CRC-32's polynomial, which RFC 1952's sample code uses (CRC32 in
/// `docs/specs.md`).
const POLYNOMIAL: u32 = 0xEDB8_8320;

/// The CRC-32 of each byte value, so [`crc32`] handles a byte at a time.
const TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let (mut index, mut value) = (0, 0_u32);
    while index < table.len() {
        let mut crc = value;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                POLYNOMIAL ^ (crc >> 1)
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[index] = crc;
        index += 1;
        value += 1;
    }
    table
};

/// A file to put in an archive.
#[derive(Debug, Clone, Copy)]
pub(super) struct Entry<'a> {
    /// Its path in the archive, with `/` between folders.
    pub(super) name: &'a str,
    pub(super) data: &'a [u8],
}

/// Why [`write()`] couldn't write an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Error {
    /// A name that the writer doesn't write: an empty one, one longer than the two bytes of its
    /// length hold, one outside printable ASCII, or one with a `\`, a `:`, or a leading `/`.
    /// APPNOTE 4.4.17.1 allows no drive letter and no leading slash, and only `/` between
    /// folders; printable ASCII needs no encoding flag.
    Name(String),
    /// More entries than the two bytes of the end record's count hold, 65,535.
    TooMany(usize),
    /// An entry, or the archive, larger than four bytes of size or offset hold, which only ZIP64
    /// could store.
    TooLarge,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Name(name) => write!(
                f,
                "a ZIP archive can't hold the name {name:?}: a name is a relative path in \
                 printable ASCII, with `/` between folders and no `\\` or `:`"
            ),
            Error::TooMany(_) => {
                write!(f, "a ZIP archive without ZIP64 holds at most 65,535 files")
            }
            Error::TooLarge => write!(f, "a ZIP archive without ZIP64 holds less than 4 GiB"),
        }
    }
}

impl std::error::Error for Error {}

/// Writes a stored ZIP archive that holds `entries`, in their order.
///
/// # Errors
///
/// - [`Error::TooMany`] for more than 65,535 entries, checked first.
/// - [`Error::Name`] for the first name the writer doesn't write.
/// - [`Error::TooLarge`] when a size or an offset doesn't fit in four bytes.
pub(super) fn write(entries: &[Entry<'_>]) -> Result<Vec<u8>, Error> {
    let count = u16::try_from(entries.len()).map_err(|_| Error::TooMany(entries.len()))?;
    let (mut archive, mut directory) = (Vec::new(), Vec::new());
    for entry in entries {
        let name_length = check_name(entry.name)?;
        let size = fit(entry.data.len())?;
        let offset = fit(archive.len())?;
        let crc = crc32(entry.data);

        put32(&mut archive, LOCAL_HEADER);
        put16(&mut archive, VERSION);
        // No flags: no encryption, no data descriptor, and a name in printable ASCII.
        put16(&mut archive, 0);
        put16(&mut archive, STORED);
        put16(&mut archive, DOS_TIME);
        put16(&mut archive, DOS_DATE);
        put32(&mut archive, crc);
        // Stored, so the compressed size is the size.
        put32(&mut archive, size);
        put32(&mut archive, size);
        put16(&mut archive, name_length);
        // No extra field.
        put16(&mut archive, 0);
        archive.extend_from_slice(entry.name.as_bytes());
        archive.extend_from_slice(entry.data);

        put32(&mut directory, CENTRAL_HEADER);
        put16(&mut directory, VERSION);
        put16(&mut directory, VERSION);
        put16(&mut directory, 0);
        put16(&mut directory, STORED);
        put16(&mut directory, DOS_TIME);
        put16(&mut directory, DOS_DATE);
        put32(&mut directory, crc);
        put32(&mut directory, size);
        put32(&mut directory, size);
        put16(&mut directory, name_length);
        // No extra field, no comment, the first disk, and no internal or external attributes.
        put16(&mut directory, 0);
        put16(&mut directory, 0);
        put16(&mut directory, 0);
        put16(&mut directory, 0);
        put32(&mut directory, 0);
        put32(&mut directory, offset);
        directory.extend_from_slice(entry.name.as_bytes());
    }
    let directory_offset = fit(archive.len())?;
    let directory_size = fit(directory.len())?;
    archive.append(&mut directory);
    fit(archive.len())?;

    put32(&mut archive, END_OF_DIRECTORY);
    // One disk, numbered 0, which holds the whole central directory.
    put16(&mut archive, 0);
    put16(&mut archive, 0);
    put16(&mut archive, count);
    put16(&mut archive, count);
    put32(&mut archive, directory_size);
    put32(&mut archive, directory_offset);
    // No archive comment.
    put16(&mut archive, 0);
    Ok(archive)
}

/// The CRC-32 of `data`, as ZIP (APPNOTE 4.4.7) and gzip (RFC 1952) compute it: the register
/// starts at all ones, takes each byte through [`TABLE`], and is complemented at the end.
pub(super) fn crc32(data: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in data {
        let [low, ..] = crc.to_le_bytes();
        crc = TABLE[usize::from(low ^ byte)] ^ (crc >> 8);
    }
    !crc
}

/// Checks that the writer writes `name`, and returns its length.
fn check_name(name: &str) -> Result<u16, Error> {
    let printable = |byte: u8| (b' '..=b'~').contains(&byte) && byte != b'\\' && byte != b':';
    match u16::try_from(name.len()) {
        Ok(length) if length > 0 && !name.starts_with('/') && name.bytes().all(printable) => {
            Ok(length)
        }
        _ => Err(Error::Name(name.to_owned())),
    }
}

/// `value` as a four-byte size or offset.
fn fit(value: usize) -> Result<u32, Error> {
    u32::try_from(value).map_err(|_| Error::TooLarge)
}

/// Appends `value` in two bytes, least significant first, as every field is (APPNOTE 4.4.1.1).
fn put16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

/// Appends `value` in four bytes, least significant first.
fn put32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

/// Reads `archive`, as [`write()`] writes it, and returns each entry's name and bytes, in the order
/// of the central directory. It checks every field that [`write()`] sets against the local header
/// and the data, so the tests can list an archive's contents and know they are what a reader of
/// the format would find.
#[cfg(test)]
pub(super) fn read(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
    fn u16_at(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
    }
    fn u32_at(bytes: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
    }
    fn usize_at(bytes: &[u8], at: usize) -> usize {
        usize::try_from(u32_at(bytes, at)).unwrap()
    }

    let end = archive.len() - 22;
    assert_eq!(u32_at(archive, end), END_OF_DIRECTORY);
    assert_eq!(&archive[end + 4..end + 8], &[0, 0, 0, 0]);
    let count = u16_at(archive, end + 8);
    assert_eq!(u16_at(archive, end + 10), count);
    let (size, start) = (usize_at(archive, end + 12), usize_at(archive, end + 16));
    assert_eq!(
        start + size,
        end,
        "the central directory ends where the end record starts"
    );
    assert_eq!(u16_at(archive, end + 20), 0);

    let mut entries = Vec::new();
    let mut at = start;
    for _ in 0..count {
        assert_eq!(u32_at(archive, at), CENTRAL_HEADER);
        assert_eq!(u16_at(archive, at + 4), VERSION);
        let fields = &archive[at + 6..at + 28];
        let name_length = usize::from(u16_at(archive, at + 28));
        assert_eq!(&archive[at + 30..at + 42], &[0; 12]);
        let offset = usize_at(archive, at + 42);
        let name = &archive[at + 46..at + 46 + name_length];

        assert_eq!(u32_at(archive, offset), LOCAL_HEADER);
        assert_eq!(&archive[offset + 4..offset + 26], fields);
        assert_eq!(u16_at(archive, offset + 28), 0);
        assert_eq!(&archive[offset + 30..offset + 30 + name_length], name);
        assert_eq!(u16_at(archive, offset + 4), VERSION);
        assert_eq!(u16_at(archive, offset + 6), 0);
        assert_eq!(u16_at(archive, offset + 8), STORED);
        assert_eq!(u16_at(archive, offset + 10), DOS_TIME);
        assert_eq!(u16_at(archive, offset + 12), DOS_DATE);
        let data_size = usize_at(archive, offset + 18);
        assert_eq!(usize_at(archive, offset + 22), data_size);
        assert_eq!(usize::from(u16_at(archive, offset + 26)), name_length);
        let data_start = offset + 30 + name_length;
        let data = &archive[data_start..data_start + data_size];
        assert_eq!(u32_at(archive, offset + 14), crc32(data));

        entries.push((String::from_utf8(name.to_vec()).unwrap(), data.to_vec()));
        at += 46 + name_length;
    }
    assert_eq!(at, end);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_the_check_values_of_crc_32() {
        // The values that Python's `zlib.crc32` gives, and 0xCBF43926 is the value that the CRC
        // catalogs list as the check of CRC-32 (CRC32 in `docs/specs.md`).
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"a"), 0xE8B7_BE43);
        assert_eq!(crc32(b"hi"), 0xD893_2AAC);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn writes_the_exact_bytes_of_an_archive_with_one_file() {
        let archive = write(&[Entry {
            name: "a/b",
            data: b"hi",
        }])
        .unwrap();
        let expected: Vec<u8> = [
            // The local file header: signature, version 1.0, no flags, stored, the time and the
            // date, the CRC-32 of "hi", both sizes, the name's length, and no extra field.
            &[0x50, 0x4b, 0x03, 0x04, 10, 0, 0, 0, 0, 0, 0, 0, 0x21, 0][..],
            &[0xac, 0x2a, 0x93, 0xd8, 2, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0],
            b"a/b",
            b"hi",
            // The central directory header: signature, both versions, the same fields, then no
            // comment, disk 0, no attributes, and the local header at offset 0.
            &[
                0x50, 0x4b, 0x01, 0x02, 10, 0, 10, 0, 0, 0, 0, 0, 0, 0, 0x21, 0,
            ],
            &[0xac, 0x2a, 0x93, 0xd8, 2, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0],
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            b"a/b",
            // The end record: signature, disk 0 twice, one entry twice, the directory's size,
            // 49, and its offset, 35, and no comment.
            &[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 1, 0, 1, 0],
            &[49, 0, 0, 0, 35, 0, 0, 0, 0, 0],
        ]
        .concat();
        assert_eq!(archive, expected);
    }

    #[test]
    fn writes_an_empty_archive_as_the_end_record_alone() {
        assert_eq!(
            write(&[]).unwrap(),
            [
                0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
            ]
        );
    }

    #[test]
    fn keeps_each_file_byte_for_byte_and_in_order() {
        let binary: Vec<u8> = (0..=255).cycle().take(70_000).collect();
        let entries = [
            Entry {
                name: "agenticforge-0.1.0-x86_64-pc-windows-msvc/agenticforge.exe",
                data: &binary,
            },
            Entry {
                name: "agenticforge-0.1.0-x86_64-pc-windows-msvc/LICENSE",
                data: b"Apache License\r\n",
            },
            Entry {
                name: "agenticforge-0.1.0-x86_64-pc-windows-msvc/empty",
                data: b"",
            },
        ];
        let archive = write(&entries).unwrap();
        assert_eq!(
            read(&archive),
            entries
                .iter()
                .map(|entry| (entry.name.to_owned(), entry.data.to_vec()))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn refuses_a_name_it_does_not_write() {
        let long = "a".repeat(usize::from(u16::MAX) + 1);
        for name in [
            "",
            "/LICENSE",
            "a\\b",
            "C:LICENSE",
            "a\tb",
            "é",
            "a\u{7f}",
            &long,
        ] {
            assert_eq!(
                write(&[Entry { name, data: b"" }]),
                Err(Error::Name(name.to_owned())),
                "{name:?}"
            );
        }
    }

    #[test]
    fn writes_a_name_of_the_longest_length_and_every_printable_character() {
        let longest = "a".repeat(usize::from(u16::MAX));
        let printable: String = (b' '..=b'~')
            .filter(|&byte| byte != b'\\' && byte != b':')
            .map(char::from)
            .collect();
        for name in [longest, printable] {
            let entries = [Entry {
                name: &name,
                data: b"x",
            }];
            assert_eq!(
                read(&write(&entries).unwrap()),
                [(name.clone(), b"x".to_vec())]
            );
        }
    }

    #[test]
    fn writes_65535_entries_and_refuses_one_more() {
        let entry = Entry {
            name: "a",
            data: b"",
        };
        assert_eq!(read(&write(&vec![entry; 65_535]).unwrap()).len(), 65_535);
        assert_eq!(write(&vec![entry; 65_536]), Err(Error::TooMany(65_536)));
    }

    #[test]
    fn refuses_a_size_or_offset_past_four_bytes() {
        assert_eq!(fit(0), Ok(0));
        assert_eq!(fit(0xFFFF_FFFF), Ok(u32::MAX));
        assert_eq!(fit(0x1_0000_0000), Err(Error::TooLarge));
    }

    #[test]
    fn says_what_each_error_means() {
        assert_eq!(
            Error::Name("a\\b".to_owned()).to_string(),
            "a ZIP archive can't hold the name \"a\\\\b\": a name is a relative path in printable \
             ASCII, with `/` between folders and no `\\` or `:`"
        );
        assert_eq!(
            Error::TooMany(65_536).to_string(),
            "a ZIP archive without ZIP64 holds at most 65,535 files"
        );
        assert_eq!(
            Error::TooLarge.to_string(),
            "a ZIP archive without ZIP64 holds less than 4 GiB"
        );
    }
}
