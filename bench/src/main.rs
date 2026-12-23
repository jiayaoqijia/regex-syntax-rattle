// Copyright 2026 The regex-syntax-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) fn parse(p: &str) -> usize {
    match regex_syntax::parse(p) {
        Ok(h) => h.nodes.len(),
        Err(_) => 0,
    }
}

pub(crate) fn print(p: &str) -> usize {
    match regex_syntax::parse(p) {
        Ok(h) => h.print().len(),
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
