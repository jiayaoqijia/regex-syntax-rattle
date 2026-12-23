// Copyright 2026 The regex-syntax-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and checks each case: that this library
// refuses the patterns that the crate refuses, and for the others that its `Hir` dumps as the crate's and prints as
// the crate's printer does. For each accepted pattern it also parses what the printer wrote, and checks that this
// parses back as what the crate writes does. A pattern that the crate takes and this library refuses, as a class it
// doesn't know, is counted apart if it has a Unicode property that this library leaves out (the oracle marks those);
// any other difference fails. The first lines of tests/oracle say how to read the file.

fn nibble(b: u8) -> u8 {
    if b >= b'a' { b - b'a' + 10 } else { b.wrapping_sub(b'0') }
}

/// The hex field that starts at `from`, after its letter, and where the next one starts.
fn field(data: &[u8], from: usize) -> (u8, Vec<u8>, usize) {
    let mut end = from;
    while end < data.len() && data[end] != b' ' && data[end] != b'\n' {
        end += 1;
    }
    let letter = if from < data.len() { data[from] } else { 0 };
    let mut out = Vec::new();
    let mut i = from + 1;
    while i + 1 < end + 1 && i < end {
        out.push(nibble(data[i]) * 16 + nibble(data[i + 1]));
        i += 2;
    }
    (letter, out, end + 1)
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let kinds = [b's', b't', b'u', b'r'];
    let mut passed = [0u64; 4];
    let mut failed = [0u64; 4];
    let mut round_ok = 0u64;
    let mut round_bad = 0u64;
    // Patterns whose printout parses back as the crate's printout does, to a Hir of its own.
    let mut round_crate = 0u64;
    let mut bad_offsets = 0u64;
    // Patterns that the crate takes and that are refused here, since they have a property that is left out.
    let mut left_out = 0u64;
    let mut shown = 0;
    let show: usize = std::env::args().nth(2).and_then(|x| x.parse().ok()).unwrap_or(20);
    let mut from = 0;
    while from < data.len() {
        let (kind, pattern, next) = field(&data, from);
        let (status, _, next) = field(&data, next);
        let (_, want_dump, next) = field(&data, next);
        let (_, want_print, next) = field(&data, next);
        let (_, want_again, next) = field(&data, next);
        let (mark, _, next) = field(&data, next);
        from = next;
        let k = kinds.iter().position(|&x| x == kind).unwrap_or(3);
        let got = regex_syntax::parse_bytes(&pattern, 250);
        let (ok, why) = match &got {
            Err(e) => {
                if e.at > pattern.len() {
                    bad_offsets += 1;
                }
                if status != b'E' && mark == b'L' && e.kind == regex_syntax::parse::UNKNOWN_CLASS {
                    left_out += 1;
                    continue;
                }
                (status == b'E', "refused")
            }
            Ok(h) => {
                if status == b'E' {
                    (false, "accepted")
                } else if h.dump() != want_dump {
                    (false, "Hir")
                } else if h.print() != want_print {
                    (false, "printed")
                } else {
                    (true, "")
                }
            }
        };
        if let Ok(h) = &got {
            let printed = h.print();
            match regex_syntax::parse_bytes(&printed, 250) {
                Ok(again) if again.dump() == h.dump() => round_ok += 1,
                Ok(again) if again.dump() == want_again && h.dump() == want_dump => round_crate += 1,
                Err(_) if want_again == b"!" && h.dump() == want_dump => round_crate += 1,
                _ => {
                    round_bad += 1;
                    if shown < show {
                        shown += 1;
                        println!("round trip: {:?} printed {:?}", String::from_utf8_lossy(&pattern),
                            String::from_utf8_lossy(&printed));
                    }
                }
            }
        }
        if ok {
            passed[k] += 1;
        } else {
            failed[k] += 1;
            if shown < show {
                shown += 1;
                println!("wrong {} ({}): {:?}", why, kind as char, String::from_utf8_lossy(&pattern));
                if let (Ok(h), true) = (&got, show <= 20) {
                    println!("  want {}", String::from_utf8_lossy(&want_dump));
                    println!("  got  {}", String::from_utf8_lossy(&h.dump()));
                    println!("  want {:?}", String::from_utf8_lossy(&want_print));
                    println!("  got  {:?}", String::from_utf8_lossy(&h.print()));
                }
            }
        }
    }
    let names = ["crate tests", "testdata", "Unicode names", "random"];
    for k in 0..4 {
        println!("{}: {} the same, {} different", names[k], passed[k], failed[k]);
    }
    let p: u64 = passed.iter().sum();
    let f: u64 = failed.iter().sum();
    println!("vector_test: {} the same, {} refused here that the crate takes (left-out properties), {} different; \
        printouts: {} parse back as the crate's do, {} otherwise; {} offsets past the end", p, left_out, f,
        round_ok + round_crate, round_bad, bad_offsets);
    if f > 0 || round_bad > 0 || bad_offsets > 0 {
        std::process::exit(1);
    }
}
