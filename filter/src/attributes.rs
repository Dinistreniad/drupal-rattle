// SPDX-License-Identifier: GPL-2.0-or-later

//! Finds a link's `href`. Every other attribute is dropped.

use crate::scan;
use crate::text;
use crate::url;

/// Writes ` href=".."` if the tag's first `href` is safe. As in a browser, a
/// later `href` doesn't count.
pub fn write_href(source: &[u8], out: &mut Vec<u8>) {
    let mut at = 0;
    loop {
        while at < source.len() && (scan::is_space(source[at]) || source[at] == b'/') {
            at += 1;
        }
        if at >= source.len() {
            return;
        }

        let name_start = at;
        at += 1; // A name may start with any byte, even `=`.
        while at < source.len() && !ends_name(source[at]) {
            at += 1;
        }
        let is_href = scan::equals_lowercase(&source[name_start..at], b"href");

        let equals = scan::skip_spaces(source, at);
        if equals >= source.len() || source[equals] != b'=' {
            if is_href {
                return;
            }
            continue;
        }

        let mut start = scan::skip_spaces(source, equals + 1);
        if start >= source.len() {
            return;
        }
        let quote = source[start];
        let end;
        if quote == b'"' || quote == b'\'' {
            start += 1;
            end = scan::find(source, start, quote);
            if end >= source.len() {
                return; // The quote isn't closed.
            }
            at = end + 1;
        } else {
            end = end_of_unquoted(source, start);
            at = end;
        }
        if is_href {
            write_if_safe(&source[start..end], out);
            return;
        }
    }
}

fn ends_name(byte: u8) -> bool {
    scan::is_space(byte) || byte == b'/' || byte == b'='
}

fn end_of_unquoted(source: &[u8], start: usize) -> usize {
    let mut at = start;
    while at < source.len() && !scan::is_space(source[at]) {
        at += 1;
    }
    at
}

fn write_if_safe(value: &[u8], out: &mut Vec<u8>) {
    if !url::is_safe(value) {
        return;
    }
    out.extend_from_slice(b" href=\"");
    let mut at = 0;
    while at < value.len() {
        at = text::escape_one(value, at, out);
    }
    out.push(b'"');
}
