// SPDX-License-Identifier: GPL-2.0-or-later

//! Helpers for reading bytes.

/// HTML's whitespace.
pub fn is_space(byte: u8) -> bool {
    byte == b' ' || byte == b'\t' || byte == b'\n' || byte == b'\r' || byte == 0x0C
}

pub fn is_letter(byte: u8) -> bool {
    (byte >= b'a' && byte <= b'z') || (byte >= b'A' && byte <= b'Z')
}

pub fn is_digit(byte: u8) -> bool {
    byte >= b'0' && byte <= b'9'
}

pub fn lower(byte: u8) -> u8 {
    if byte >= b'A' && byte <= b'Z' { byte + 32 } else { byte }
}

/// Compares ASCII text without regard to case. `name` must be lowercase.
pub fn equals_lowercase(bytes: &[u8], name: &[u8]) -> bool {
    if bytes.len() != name.len() {
        return false;
    }
    let mut at = 0;
    while at < bytes.len() {
        if lower(bytes[at]) != name[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// The first position from `at` on that isn't whitespace, or the end.
pub fn skip_spaces(source: &[u8], at: usize) -> usize {
    let mut end = at;
    while end < source.len() && is_space(source[end]) {
        end += 1;
    }
    end
}

/// The first position of `byte` from `at` on, or the end.
pub fn find(source: &[u8], at: usize, byte: u8) -> usize {
    let mut end = at;
    while end < source.len() && source[end] != byte {
        end += 1;
    }
    end
}
