// Copyright 2026 The regex-syntax-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `regex-syntax`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 15;

fn timed<F: FnMut() -> usize>(name: &str, mut f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(f());
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{:<44} {:>12} ns", name, best);
}

// `piece` again and again, `n` times
fn repeated(piece: &str, n: usize) -> String {
    let mut out = String::new();
    for _ in 0..n {
        out.push_str(piece);
    }
    out
}

pub fn all() {
    let patterns = [
        ("an e-mail address", r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}"),
        ("a date", r"(?P<y>\d{4})-(?P<m>\d{2})-(?P<d>\d{2})"),
        ("words, folded", r"(?i)\b(?:hello|world|regex|syntax)\b"),
        ("Greek letters", r"\p{Greek}+\s*\p{Lu}"),
        ("a class with set operations", r"[\w&&[^\d]--[_]]+"),
        ("alternation with a prefix", r"foobar|foobaz|foobuz|fooqux"),
        ("no word characters", r"\W+"),
    ];
    for (name, p) in patterns {
        timed(name, || {
            let mut n = 0;
            for _ in 0..100 {
                n += crate::parse(black_box(p));
            }
            n
        });
    }
    timed("print an e-mail address, 100 times", || {
        let mut n = 0;
        for _ in 0..100 {
            n += crate::print(black_box(patterns[0].1));
        }
        n
    });
    // Long patterns, at two sizes: the time should grow with the size.
    for (name, piece) in [("literals", "abcdefgh"), ("groups", "(a|b)"), ("classes", "[a-z]")] {
        for n in [100, 1000] {
            let p = repeated(piece, n);
            timed(&format!("{} x {}", name, n), || crate::parse(black_box(&p)));
        }
    }
    // One class of `n` letters apart, written from the last to the first: they have to be sorted.
    for n in [100, 1000] {
        let p = backwards(n);
        timed(&format!("a class backwards x {}", n), || crate::parse(black_box(&p)));
    }
}

// `[` and every second letter from U+4E00 on, `n` of them, the last first, then `]`
fn backwards(n: u32) -> String {
    let mut out = String::from("[");
    for k in (0..n).rev() {
        out.push(char::from_u32(0x4E00 + 2 * k).unwrap_or('a'));
    }
    out.push(']');
    out
}
