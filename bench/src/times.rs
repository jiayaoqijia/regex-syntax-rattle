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

// Every second letter from U+4E00 on, `n` of them, in order, or the last first
fn letters(n: usize, back: bool) -> String {
    let mut out = String::new();
    for i in 0..n {
        let k = if back { n - 1 - i } else { i };
        out.push(char::from_u32(0x4E00 + 2 * k as u32).unwrap_or('a'));
    }
    out
}

// Every third letter from U+4E00 on, `n` of them
fn thirds(n: usize) -> String {
    let mut out = String::new();
    for k in 0..n {
        out.push(char::from_u32(0x4E00 + 3 * k as u32).unwrap_or('a'));
    }
    out
}

// Patterns made of `n` of something, for the growth table
fn case(k: usize, n: usize) -> String {
    match k {
        0 => "a".repeat(n),
        1 => {
            let mut t = String::new();
            for i in 0..n {
                t.push_str(&format!("x{}|", i));
            }
            t.push('y');
            t
        }
        2 => "(a)".repeat(n),
        3 => format!("{}a{}", "(".repeat(n), ")".repeat(n)),
        4 => format!("[{}]", letters(n, false)),
        5 => format!("[{}]", letters(n, true)),
        6 => "[ab]".repeat(n),
        7 => format!("[{}&&[{}]]", letters(n, false), thirds(n)),
        8 => format!("[{}--[{}]]", letters(n, false), thirds(n)),
        9 => format!("[{}~~[{}]]", letters(n, false), thirds(n)),
        10 => format!("[^{}]", letters(n, false)),
        11 => format!("[{}]", "[a]".repeat(n)),
        12 => {
            let mut t = String::from("(?i)");
            for i in 0..n {
                t.push((b'a' + (i % 26) as u8) as char);
            }
            t
        }
        13 => "a{2}".repeat(n),
        14 => "\\p{Greek}".repeat(n),
        15 => format!("[{}]", "\\w".repeat(n)),
        16 => "\\x41".repeat(n),
        _ => format!("[^[^{}]]", letters(n, true)),
    }
}

const CASES: &[(&str, usize)] = &[
    ("literals", 10_000),
    ("alternatives", 2_000),
    ("groups", 10_000),
    ("groups n deep", 25),
    ("a class of n letters", 2_000),
    ("a class of n letters, the last first", 2_000),
    ("classes", 2_000),
    ("intersection of two classes of n letters", 2_000),
    ("difference of two classes of n letters", 2_000),
    ("symmetric difference of two classes of n letters", 2_000),
    ("negation of a class of n letters", 2_000),
    ("a class of n classes", 2_000),
    ("letters folded", 2_000),
    ("counted repetitions", 2_000),
    ("Greek letters", 100),
    ("a class of n word classes", 100),
    ("escapes", 2_000),
    ("negation twice of n letters, the last first", 2_000),
];

/// How the time grows: each pattern at n, 2n and 4n, and the time at 4n over that at n (4 if it grows with the length).
pub fn growth() {
    println!("{:<52} {:>8} {:>12} {:>12} {:>12} {:>6}", "growth", "n", "n", "2n", "4n", "4n/n");
    for (k, &(name, n)) in CASES.iter().enumerate() {
        let mut times = [0u64; 3];
        for (j, m) in [n, 2 * n, 4 * n].iter().enumerate() {
            let p = case(k, *m);
            let mut best = u64::MAX;
            for _ in 0..5 {
                let start = Instant::now();
                black_box(crate::parse(black_box(&p)));
                best = best.min(start.elapsed().as_nanos() as u64);
            }
            times[j] = best;
        }
        let ratio = times[2] as f64 / times[0].max(1) as f64;
        println!("{:<52} {:>8} {:>12} {:>12} {:>12} {:>6.1}", name, n, times[0], times[1], times[2], ratio);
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
