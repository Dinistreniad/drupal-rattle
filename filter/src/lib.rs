// SPDX-License-Identifier: GPL-2.0-or-later

//! A small, strict HTML filter for untrusted text.
//!
//! The rule that we want to prove: every `<` in the output starts one of the
//! tags in `tags::ALLOWED`, and the only attribute is a checked `href` on `a`.
//!
//! This is written in the part of Rust that Rattle's Rust dialect accepts, and
//! sticks to slices, `Vec` and plain loops to keep the proofs simple.

pub mod attributes;
pub mod scan;
pub mod tags;
pub mod text;
pub mod url;

/// Filters HTML. Input that isn't valid UTF-8 gives an empty result.
///
/// It takes one pass, and time that is linear in the input's length.
pub fn filter(input: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    if std::str::from_utf8(input).is_err() {
        return out;
    }
    let clean = without_nul(input);
    let source: &[u8] = &clean;
    let mut at = 0;
    while at < source.len() {
        if source[at] == b'<' {
            at = tags::filter_tag(source, at, &mut out);
        } else {
            at = text::escape_one(source, at, &mut out);
        }
    }
    out
}

/// Some browsers skip NUL, so it could hide a tag's name.
fn without_nul(input: &[u8]) -> Vec<u8> {
    let mut clean: Vec<u8> = Vec::new();
    let mut at = 0;
    while at < input.len() {
        if input[at] != 0 {
            clean.push(input[at]);
        }
        at += 1;
    }
    clean
}
