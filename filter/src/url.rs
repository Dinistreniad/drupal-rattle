// SPDX-License-Identifier: GPL-2.0-or-later

//! Decides which links are kept.

use crate::scan;

const SCHEMES: [&[u8]; 4] = [b"http", b"https", b"mailto", b"tel"];

/// Whether a raw attribute value is a link that can't run a script.
///
/// What comes before the first `:`, `/`, `?` or `#` has to be plain ASCII with
/// no `&`, so no entity can spell a scheme. Drupal decodes the entities
/// instead. Being stricter saves us a table of over 2,000 names.
pub fn is_safe(value: &[u8]) -> bool {
    if value.len() == 0 || has_control(value) {
        return false;
    }
    let mut at = 0;
    while at < value.len() {
        let byte = value[at];
        if byte == b':' {
            return is_allowed_scheme(&value[..at]);
        }
        if byte == b'/' || byte == b'?' || byte == b'#' {
            return true;
        }
        if !is_plain(byte) {
            return false;
        }
        at += 1;
    }
    true
}

/// Browsers drop tabs and newlines from a link, so they could hide a scheme.
fn has_control(value: &[u8]) -> bool {
    let mut at = 0;
    while at < value.len() {
        if value[at] < 0x20 || value[at] == 0x7F {
            return true;
        }
        at += 1;
    }
    false
}

fn is_plain(byte: u8) -> bool {
    scan::is_letter(byte)
        || scan::is_digit(byte)
        || byte == b'+'
        || byte == b'-'
        || byte == b'.'
        || byte == b'_'
        || byte == b'~'
        || byte == b'%'
}

fn is_allowed_scheme(scheme: &[u8]) -> bool {
    let mut index = 0;
    while index < SCHEMES.len() {
        if scan::equals_lowercase(scheme, SCHEMES[index]) {
            return true;
        }
        index += 1;
    }
    false
}
