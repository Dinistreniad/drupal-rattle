// SPDX-License-Identifier: GPL-2.0-or-later

//! Escapes text and attribute values.

use crate::scan;

/// Writes the byte or the entity at `at`, and returns the position after it.
///
/// It never writes a `<`, a `>`, a quote or a stray `&`.
pub fn escape_one(source: &[u8], at: usize, out: &mut Vec<u8>) -> usize {
    let byte = source[at];
    if byte == b'&' {
        let end = end_of_entity(source, at);
        if end > at {
            out.extend_from_slice(&source[at..end]);
            return end;
        }
        out.extend_from_slice(b"&amp;");
    } else if byte == b'<' {
        out.extend_from_slice(b"&lt;");
    } else if byte == b'>' {
        out.extend_from_slice(b"&gt;");
    } else if byte == b'"' {
        out.extend_from_slice(b"&quot;");
    } else if byte == b'\'' {
        out.extend_from_slice(b"&#039;");
    } else {
        out.push(byte);
    }
    at + 1
}

/// The position after a well-formed entity's `;`, or `at` if there is none:
/// `&name;`, `&#10;` or `&#xA;`.
fn end_of_entity(source: &[u8], at: usize) -> usize {
    let mut start = at + 1;
    let mut kind = Kind::Name;
    if start < source.len() && source[start] == b'#' {
        start += 1;
        kind = Kind::Decimal;
        if start < source.len() && scan::lower(source[start]) == b'x' {
            start += 1;
            kind = Kind::Hexadecimal;
        }
    }
    let mut end = start;
    while end < source.len() && continues(&kind, source[end], end == start) {
        end += 1;
    }
    if end > start && end < source.len() && source[end] == b';' { end + 1 } else { at }
}

enum Kind {
    Name,
    Decimal,
    Hexadecimal,
}

fn continues(kind: &Kind, byte: u8, first: bool) -> bool {
    match kind {
        Kind::Name => scan::is_letter(byte) || (!first && scan::is_digit(byte)),
        Kind::Decimal => scan::is_digit(byte),
        Kind::Hexadecimal => {
            let low = scan::lower(byte);
            scan::is_digit(byte) || (low >= b'a' && low <= b'f')
        }
    }
}
