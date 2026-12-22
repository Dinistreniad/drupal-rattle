// SPDX-License-Identifier: GPL-2.0-or-later

//! Decides what happens to a `<`.

use crate::attributes;
use crate::scan;

/// The allowed tags: those of Drupal's `Xss::filter()`, and `p` and `br`.
pub const ALLOWED: [&[u8]; 14] = [
    b"a",
    b"blockquote",
    b"br",
    b"cite",
    b"code",
    b"dd",
    b"dl",
    b"dt",
    b"em",
    b"li",
    b"ol",
    b"p",
    b"strong",
    b"ul",
];

/// Filters what starts with the `<` at `at`, and returns where to go on.
///
/// A tag's name is written from `ALLOWED`, never copied from the input.
pub fn filter_tag(source: &[u8], at: usize, out: &mut Vec<u8>) -> usize {
    let start = at + 1;
    if start >= source.len() || !opens_markup(source[start]) {
        out.extend_from_slice(b"&lt;");
        return start;
    }
    if is_comment(source, start) {
        return after_comment(source, start + 1);
    }

    // As in Drupal's filter, a tag ends at the first `>`, even in quotes.
    let end = scan::find(source, start, b'>');
    let next = if end < source.len() { end + 1 } else { end };
    if source[start] == b'!' {
        return next;
    }

    let closing = source[start] == b'/';
    let name_start = if closing { start + 1 } else { start };
    let name_end = end_of_name(source, name_start, end);
    let index = find_allowed(&source[name_start..name_end]);
    if index == ALLOWED.len() {
        return next;
    }

    let name: &[u8] = ALLOWED[index];
    out.push(b'<');
    if closing {
        out.push(b'/');
    }
    out.extend_from_slice(name);
    if !closing && scan::equals_lowercase(name, b"a") {
        attributes::write_href(&source[name_end..end], out);
    }
    out.push(b'>');
    next
}

/// Browsers show a `<` as text unless one of these follows it, or a `?`, which
/// starts a comment. We show that as text too.
fn opens_markup(byte: u8) -> bool {
    scan::is_letter(byte) || byte == b'/' || byte == b'!'
}

fn is_comment(source: &[u8], start: usize) -> bool {
    start + 2 < source.len()
        && source[start] == b'!'
        && source[start + 1] == b'-'
        && source[start + 2] == b'-'
}

/// The position after `-->`. As in a browser, a comment may be only `<!-->`,
/// and one that isn't closed takes the rest of the input.
fn after_comment(source: &[u8], start: usize) -> usize {
    let mut at = start;
    while at + 2 < source.len() {
        if source[at] == b'-' && source[at + 1] == b'-' && source[at + 2] == b'>' {
            return at + 3;
        }
        at += 1;
    }
    source.len()
}

/// A name runs up to whitespace, a `/` or the tag's end, as in a browser. So
/// `<a:b>` and `<em<script>` have names that aren't allowed.
fn end_of_name(source: &[u8], start: usize, end: usize) -> usize {
    let mut at = start;
    while at < end && !scan::is_space(source[at]) && source[at] != b'/' {
        at += 1;
    }
    at
}

/// The index in `ALLOWED`, or its length if the name isn't there.
fn find_allowed(name: &[u8]) -> usize {
    let mut index = 0;
    while index < ALLOWED.len() {
        if scan::equals_lowercase(name, ALLOWED[index]) {
            return index;
        }
        index += 1;
    }
    index
}
