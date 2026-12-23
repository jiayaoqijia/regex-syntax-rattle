// Copyright 2026 The regex-syntax-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the cases of the vector test with what the Rust crate `regex-syntax` 0.8.12 gives for each pattern: its
//! `Hir` in the dump that `print.rt` writes too, and what its printer writes, or that it refuses the pattern.
//!
//! The patterns: those of the crate's own tests (string literals in its parser, translator and printer tests),
//! those of the `testdata` folder of `regex` 1.13.2, every name of a general category and a script in the crate's
//! tables, in four forms, and random patterns from three alphabets. Each line has five fields in hexadecimal, each
//! after a letter: the pattern after its kind (`s` crate tests, `t` testdata, `u` Unicode names, `r` random), `O`
//! or `E` for accepted or refused, then the dump, the printed pattern, and the dump of what the crate parses from
//! the printed pattern (`!` if it refuses it); the last three are empty if the pattern is refused. A sixth field,
//! `L` or `K`, says whether the pattern has a Unicode property that this port leaves out (see `left_out`).
//!
//! Run: oracle OUT [COUNT]; the folder of OUT is made if it is missing. Cargo puts the sources that are read where
//! it puts those of every crate it downloads.

use regex_syntax::ast::{Ast, ClassSet, ClassSetItem, ClassUnicode, ClassUnicodeKind};
use regex_syntax::hir::{Class, Hir, HirKind};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn hex(out: &mut String, bytes: &[u8]) {
    for b in bytes {
        write!(out, "{:02x}", b).unwrap();
    }
}

fn dump(h: &Hir, out: &mut String) {
    match h.kind() {
        HirKind::Empty => out.push('E'),
        HirKind::Literal(l) => {
            out.push('L');
            for b in l.0.iter() {
                write!(out, "{:02X}", b).unwrap();
            }
        }
        HirKind::Class(Class::Unicode(c)) => {
            out.push_str("U{");
            let v: Vec<String> =
                c.ranges().iter().map(|r| format!("{:X}-{:X}", r.start() as u32, r.end() as u32)).collect();
            out.push_str(&v.join(","));
            out.push('}');
        }
        HirKind::Class(Class::Bytes(c)) => {
            out.push_str("B{");
            let v: Vec<String> = c.ranges().iter().map(|r| format!("{:X}-{:X}", r.start(), r.end())).collect();
            out.push_str(&v.join(","));
            out.push('}');
        }
        HirKind::Look(l) => write!(out, "K{}", l.as_repr().trailing_zeros()).unwrap(),
        HirKind::Repetition(r) => {
            write!(out, "R{},", r.min).unwrap();
            match r.max {
                Some(n) => write!(out, "{}", n).unwrap(),
                None => out.push('*'),
            }
            out.push_str(if r.greedy { ",g(" } else { ",l(" });
            dump(&r.sub, out);
            out.push(')');
        }
        HirKind::Capture(c) => {
            write!(out, "C{},", c.index).unwrap();
            match &c.name {
                Some(n) => {
                    for b in n.as_bytes() {
                        write!(out, "{:02X}", b).unwrap();
                    }
                }
                None => out.push('-'),
            }
            out.push('(');
            dump(&c.sub, out);
            out.push(')');
        }
        HirKind::Concat(xs) => {
            out.push_str("S(");
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                dump(x, out);
            }
            out.push(')');
        }
        HirKind::Alternation(xs) => {
            out.push_str("A(");
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    out.push('|');
                }
                dump(x, out);
            }
            out.push(')');
        }
    }
}

/// The folder of a crate's source in cargo's registry.
fn source(name: &str) -> PathBuf {
    let home = std::env::var("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join(".cargo"));
    let reg = home.join("registry").join("src");
    for e in std::fs::read_dir(&reg).expect("cargo's registry") {
        let p = e.unwrap().path().join(name);
        if p.is_dir() {
            return p;
        }
    }
    panic!("no source of {} in {}", name, reg.display());
}

/// A string literal of Rust at `s`, plain or raw: its text, and where it ends.
fn literal(s: &[u8], at: usize) -> Option<(String, usize)> {
    let mut i = at;
    if s.get(i) == Some(&b'r') {
        i += 1;
        let mut hashes = 0;
        while s.get(i) == Some(&b'#') {
            hashes += 1;
            i += 1;
        }
        if s.get(i) != Some(&b'"') {
            return None;
        }
        let start = i + 1;
        let mut j = start;
        while j < s.len() {
            if s[j] == b'"' && (0..hashes).all(|k| s.get(j + 1 + k) == Some(&b'#')) {
                return Some((String::from_utf8(s[start..j].to_vec()).ok()?, j + 1 + hashes));
            }
            j += 1;
        }
        return None;
    }
    if s.get(i) != Some(&b'"') {
        return None;
    }
    let mut out = String::new();
    let j = i + 1;
    let text = std::str::from_utf8(&s[j..]).ok()?;
    let mut it = text.char_indices();
    while let Some((k, c)) = it.next() {
        match c {
            '"' => return Some((out, j + k + 1)),
            '\\' => {
                let (_, e) = it.next()?;
                match e {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    '0' => out.push('\0'),
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    '\'' => out.push('\''),
                    'u' => {
                        let rest = &text[k + 2..];
                        let close = rest.find('}')?;
                        let v = u32::from_str_radix(&rest[1..close], 16).ok()?;
                        out.push(char::from_u32(v)?);
                        for _ in 0..close {
                            it.next();
                        }
                    }
                    'x' => {
                        let v = u8::from_str_radix(text.get(k + 2..k + 4)?, 16).ok()?;
                        out.push(v as char);
                        it.next();
                        it.next();
                    }
                    _ => return None,
                }
            }
            c => out.push(c),
        }
    }
    None
}

/// The string literals given to the test helpers of the crate's parser, translator and printer.
fn crate_tests(dir: &Path, out: &mut Vec<String>) {
    let calls = ["t(", "t_bytes(", "t_err(", "parser(", "roundtrip(", "roundtrip_bytes(", "parse(", "p("];
    for file in ["src/ast/parse.rs", "src/hir/translate.rs", "src/hir/print.rs", "src/hir/mod.rs", "src/lib.rs"] {
        let text = std::fs::read(dir.join(file)).unwrap();
        for i in 0..text.len() {
            for c in calls.iter() {
                let c = c.as_bytes();
                let starts = i == 0 || !(text[i - 1].is_ascii_alphanumeric() || text[i - 1] == b'_');
                if text[i..].starts_with(c) && starts {
                    if let Some((lit, _)) = literal(&text, i + c.len()) {
                        out.push(lit);
                    }
                }
            }
        }
    }
}

/// The patterns of the `testdata` folder: `regex = '...'`, `regex = "..."` and the lists of them.
fn testdata(dir: &Path, out: &mut Vec<String>) {
    let mut paths: Vec<PathBuf> = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().map_or(false, |e| e == "toml") {
            paths.push(p);
        }
    }
    paths.sort();
    for p in paths {
        let text = std::fs::read_to_string(&p).unwrap();
        for line in text.lines() {
            let line = line.trim();
            let rest = match line.strip_prefix("regex = ") {
                Some(r) => r,
                None => continue,
            };
            let b = rest.as_bytes();
            let mut i = 0;
            while i < b.len() {
                if b[i] == b'\'' {
                    let end = match rest[i + 1..].find('\'') {
                        Some(e) => i + 1 + e,
                        None => break,
                    };
                    out.push(rest[i + 1..end].to_string());
                    i = end + 1;
                } else if b[i] == b'"' {
                    match literal(b, i) {
                        Some((lit, end)) => {
                            out.push(lit);
                            i = end;
                        }
                        None => break,
                    }
                } else {
                    i += 1;
                }
            }
        }
    }
}

/// The names of the crate's tables of general categories and scripts.
fn names(dir: &Path, file: &str) -> Vec<String> {
    let text = std::fs::read_to_string(dir.join("src/unicode_tables").join(file)).unwrap();
    let start = text.find("BY_NAME").unwrap();
    let mut out = Vec::new();
    for line in text[start..].lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("(\"") {
            if let Some(end) = rest.find('"') {
                out.push(rest[..end].to_string());
            }
        }
    }
    out
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

const PIECES: [&[&str]; 3] = [
    &["a", "b", "c", "|", "(", ")", "*", "+", "?", "{2}", "{1,3}", "{2,}", ".", "^", "$", "ab", "(?:", "(?i)",
      "x", "é", "[ab]", "[^a]", "\\d", "\\w", "\\s", "\\b", "*?", "+?", "??", "a|b", "()"],
    &["[", "]", "^", "-", "a", "z", "0", "9", "&&", "--", "~~", "[:alpha:]", "[:^digit:]", "\\d", "\\W", "\\p{L}",
      "\\pN", "\\x41", "\\u{3b1}", "β", "(?i)", "(?-u)", "(?x)", " ", "#", "\n", "\\]", "\\-", "\\[", "k", "K"],
    &["(?P<n>", "(?<m>", "(", ")", "(?i:", "(?s:", "(?m)", "(?R)", "(?U)", "(?-u:", "^", "$", "\\A", "\\z",
      "\\b{start}", "\\b{end}", "\\<", "\\>", "\\B", ".", "a", "A", "k", "S", "ſ", "K", "*", "{0}", "{0,1}", "|",
      "\\x{7F}", "\\t", "\\n", "\\\\", "\\.", "\\p{Greek}", "\\P{Lu}", "\\p{sc=Latin}", "\\p{gc!=L}", "[a-c]"],
];

fn random_pattern(r: &mut Random, alphabet: &[&str]) -> String {
    let n = 1 + (r.next() % 10) as usize;
    let mut s = String::new();
    for _ in 0..n {
        s.push_str(alphabet[(r.next() % alphabet.len() as u64) as usize]);
    }
    s
}

/// A name of a property as the crate compares names: without case, spaces, `_` and `-`.
fn norm(name: &str) -> String {
    name.chars().filter(|c| !matches!(c, ' ' | '_' | '-')).flat_map(|c| c.to_lowercase()).collect()
}

/// Whether `\p{..}` names what this port leaves out: a property that is neither a general category nor a script,
/// such as `Emoji`, `age`, `scx` or the break properties. A name counts as kept if the crate takes it as `gc=` or
/// `sc=`, or it is `any`, `assigned` or `ascii`.
fn left_out(c: &ClassUnicode) -> bool {
    match &c.kind {
        ClassUnicodeKind::OneLetter(_) => false,
        ClassUnicodeKind::Named(n) => {
            let kept = ["any", "assigned", "ascii"].contains(&norm(n).as_str())
                || regex_syntax::parse(&format!("\\p{{gc={}}}", n)).is_ok()
                || regex_syntax::parse(&format!("\\p{{sc={}}}", n)).is_ok();
            !kept
        }
        ClassUnicodeKind::NamedValue { name, .. } => {
            !["gc", "generalcategory", "sc", "script"].contains(&norm(name).as_str())
        }
    }
}

fn set_left_out(s: &ClassSet) -> bool {
    match s {
        ClassSet::Item(i) => item_left_out(i),
        ClassSet::BinaryOp(op) => set_left_out(&op.lhs) || set_left_out(&op.rhs),
    }
}

fn item_left_out(i: &ClassSetItem) -> bool {
    match i {
        ClassSetItem::Unicode(c) => left_out(c),
        ClassSetItem::Bracketed(b) => set_left_out(&b.kind),
        ClassSetItem::Union(u) => u.items.iter().any(item_left_out),
        _ => false,
    }
}

/// Whether the pattern has a property that this port leaves out, by the crate's own syntax tree.
fn ast_left_out(a: &Ast) -> bool {
    match a {
        Ast::ClassUnicode(c) => left_out(c),
        Ast::ClassBracketed(b) => set_left_out(&b.kind),
        Ast::Repetition(r) => ast_left_out(&r.ast),
        Ast::Group(g) => ast_left_out(&g.ast),
        Ast::Alternation(x) => x.asts.iter().any(ast_left_out),
        Ast::Concat(x) => x.asts.iter().any(ast_left_out),
        _ => false,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("name the file to write");
    let random: usize = args.get(2).map(|x| x.parse().expect("a count")).unwrap_or(30000);
    let syntax = source("regex-syntax-0.8.12");
    let mut cases: Vec<(char, String)> = Vec::new();
    let mut own = Vec::new();
    crate_tests(&syntax, &mut own);
    for p in own {
        cases.push(('s', p));
    }
    let mut data = Vec::new();
    testdata(&source("regex-1.13.2").join("testdata"), &mut data);
    for p in data {
        cases.push(('t', p));
    }
    for (file, key) in [("general_category.rs", "gc"), ("script.rs", "sc")] {
        for n in names(&syntax, file) {
            cases.push(('u', format!("\\p{{{}}}", n)));
            cases.push(('u', format!("\\P{{{}}}", n)));
            cases.push(('u', format!("\\p{{{}={}}}", key, n)));
            cases.push(('u', format!("(?i)\\p{{{}}}", n)));
        }
    }
    for (k, alphabet) in PIECES.iter().enumerate() {
        let mut r = Random(0x9E37_79B9_7F4A_7C15 + k as u64);
        for _ in 0..random {
            cases.push(('r', random_pattern(&mut r, alphabet)));
        }
    }
    let mut out = String::new();
    for (kind, p) in &cases {
        out.push(*kind);
        hex(&mut out, p.as_bytes());
        match regex_syntax::parse(p) {
            Ok(h) => {
                let mut d = String::new();
                dump(&h, &mut d);
                out.push_str(" O");
                out.push_str(" x");
                hex(&mut out, d.as_bytes());
                out.push_str(" x");
                let printed = h.to_string();
                hex(&mut out, printed.as_bytes());
                let mut again = String::new();
                match regex_syntax::parse(&printed) {
                    Ok(h2) => dump(&h2, &mut again),
                    Err(_) => again.push('!'),
                }
                out.push_str(" x");
                hex(&mut out, again.as_bytes());
            }
            Err(_) => out.push_str(" E x x x"),
        }
        let left = match regex_syntax::ast::parse::Parser::new().parse(p) {
            Ok(a) => ast_left_out(&a),
            Err(_) => false,
        };
        out.push_str(if left { " L" } else { " K" });
        out.push('\n');
    }
    if let Some(dir) = Path::new(path).parent() {
        std::fs::create_dir_all(dir).expect("make the folder for the cases");
    }
    std::fs::write(path, out).expect("write the cases");
    println!("oracle: {} cases", cases.len());
}
