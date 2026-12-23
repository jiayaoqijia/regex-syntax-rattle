// Copyright 2026 The regex-syntax-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub(crate) fn parse(p: &str) -> usize {
    match regex_syntax::parse(p) {
        Ok(h) => h.properties().minimum_len().unwrap_or(0) + 1,
        Err(_) => 0,
    }
}

pub(crate) fn print(p: &str) -> usize {
    match regex_syntax::parse(p) {
        Ok(h) => h.to_string().len(),
        Err(_) => 0,
    }
}

fn main() {
    if std::env::args().any(|a| a == "growth") {
        times::growth();
    } else {
        times::all();
    }
}
