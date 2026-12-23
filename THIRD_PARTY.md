# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `regex-syntax`

Copyright 2014 The Rust Project Developers, under the [MIT](licenses/regex-syntax/LICENSE-MIT) or
[Apache 2.0](licenses/regex-syntax/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `regex_syntax/src/class.rt`, `regex_syntax/specs/Lib.antt` | `hir/interval.rs` of version 0.8.12: classes as lists of ranges, and how a range is taken out of another, with the surrogates skipped |
| `regex_syntax/src/hir.rt` | `hir/mod.rs`: `HirKind`, and the smart constructors `Hir::literal`, `class`, `repetition`, `capture`, `concat` and `alternation`, with `lift_common_prefix` |
| `regex_syntax/src/print.rt` | `hir/print.rs`: what the printer writes for each kind of node, and `is_meta_character` |
| `regex_syntax/src/parse.rt` | `ast/parse.rs`, `hir/translate.rs` and `unicode.rs`: the syntax, the flags, which escapes and names it takes, how classes are folded and negated, and when a pattern without Unicode is refused |
| `regex_syntax/src/alnum.rt` | Written by `tools/alnum.py` from `src/unicode_tables/property_bool.rs` and `general_category.rs` |

## regex-automata-rattle

The parser and the Unicode tables come from
[regex-automata-rattle](https://github.com/jiayaoqijia/regex-automata-rattle), under the GPL-3.0 like this repository. `regex_syntax/src/tables.rt` is its `regex_automata/src/tables.rt`, which its
`tools/generate.py` wrote from `src/unicode_tables` of regex-syntax 0.8.12 (the general categories, the scripts and
their names, and simple case folding) and `src/util/unicode_data` of regex-automata 0.4.19 (the characters of `\w`).
`regex_syntax/src/parse.rt` started as its `regex_automata/src/parse.rt`: here it builds a `Hir` instead of its tree,
keeps open groups and classes on stacks instead of recursing, and has the crate's rules for white space, ranges and
group names where that one differed.

## The Rust crate `regex-automata`

Copyright 2014 The Rust Project Developers, under the [MIT](licenses/regex-automata/LICENSE-MIT) or
[Apache 2.0](licenses/regex-automata/LICENSE-APACHE) license. The table of `\w` in `regex_syntax/src/tables.rt` is its
`perl_word.rs`.

`tests/oracle` and `bench/rust` depend on the crates `regex-syntax` and `regex`, and `cargo` downloads them. The
oracle reads the string literals of the crate's own tests and the test files in the `testdata` folder of `regex`
1.13.2 (MIT or Apache 2.0, like the crates above) where cargo put them. No copy of them is in this repository.

## Unicode data

The tables of classes and of case folding are Unicode 16.0.0 data, under the
[Unicode license](licenses/unicode/LICENSE-UNICODE).

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
