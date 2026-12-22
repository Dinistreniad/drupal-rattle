// SPDX-License-Identifier: GPL-2.0-or-later

//! Reads HTML from its input, and writes the filtered HTML to its output.
//! It exits with 1, and writes nothing, if it can't read all of its input.

use std::io::{self, Read, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut input: Vec<u8> = Vec::new();
    if io::stdin().read_to_end(&mut input).is_err() {
        return ExitCode::from(1);
    }
    let output = rattle_filter::filter(&input);
    let mut stdout = io::stdout();
    if stdout.write_all(&output).is_err() || stdout.flush().is_err() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
