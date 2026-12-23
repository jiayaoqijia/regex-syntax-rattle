<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">regex-syntax-rattle</h1>

<p align="center">
  <strong>A parser of regular expressions into the crate's <code>Hir</code>, and classes whose set operations are proved</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-lang/regex/tree/master/regex-syntax"><code>regex-syntax</code></a>,
  rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/port-partial-yellow" alt="port: partial" />
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20regex--syntax%200.8.12-92%2C509%20cases-blue" alt="tested against regex-syntax 0.8.12: 92,509 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-lang/regex/tree/master/regex-syntax"><img src="https://img.shields.io/badge/port%20of-regex--syntax-dea584?logo=rust&amp;logoColor=white" alt="port of: regex-syntax" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **A partial port: patterns to `Hir`, the printer, and classes.** **Proved:** every function ends and none panics or
> overflows, for every pattern, the parser included, which refuses nesting deeper than its limit (250 by default);
> union, intersection, difference, symmetric difference, negation and the canonical form of classes each compute their
> definition, and those hold exactly the code points or bytes that the set operations say; on classes in the canonical
> form they take one walk over both, proved to give the same; the canonical form is sorted, with ranges apart; an
> error's offset is never past the end of the pattern. **Tested only:** that `parse` gives the crate's `Hir` and refuses
> what it refuses (92,509 patterns: 92,477 the same, 0 different, and 32 that use properties this port leaves out), that
> the printer writes what the crate's writes and that what it writes parses back as what the crate writes does, the
> Unicode tables of general categories and scripts with every name of them, and simple case folding. **Missing:** the
> crate's `Ast` as a stage of its own, with its printer and visitor; the boolean Unicode properties (such as
> `Alphabetic`, `Emoji` and `White_Space` as `\p{..}`), script extensions, ages and the break properties; the options of
> `ParserBuilder` but the limit of nesting; `Hir`'s properties but the longest match, `hir::literal` and `utf8`; the
> crate's error kinds and spans, of which an error here gives one kind of its own and one offset. **Limits:** a class
> whose ranges are not in the canonical form, which the parser never makes, takes the definitions' time, which grows
> with the square of its ranges; the limit of nesting counts groups and classes, where the crate also counts
> repetitions, concatenations and alternations. The [whole list](#what-is-missing) is below.

`regex-syntax` reads a regular expression and gives its high-level form, `Hir`: literals, classes of code points or
bytes, assertions, repetitions, groups, concatenations and alternations, after the flags such as `(?i)` and `(?x)`
are applied. Its printer writes a `Hir` back as a pattern. Here every function ends on every pattern and never panics,
and the operations on classes are proved to be the set operations: a code point is in the intersection of two classes
if and only if it is in both, and so on for each.

```rust
match regex_syntax::parse("[a-z&&[^aeiou]]{2,3}?") {
    Ok(h) => println!("{}", String::from_utf8_lossy(&h.print())),     // [b-df-hj-np-tv-z]{2,3}?
    Err(e) => println!("error {} at byte {}", e.kind, e.at),
}
// "foo|foobar|fox"  prints  (?:(?:foo)|(?:foobar)|(?:fox))
// "(?i)k"           prints  [KkK]           with the Kelvin sign, as simple case folding says
// "ab(c"            gives   error 2 at byte 4

/// A code point is in the result if and only if it is in both classes.
#[total]
pub fn shared(a: &[(u32, u32)], b: &[(u32, u32)]) -> Vec<(u32, u32)>
    ensures { (c : ℕ) → member result c ≡ (member a.now c && member b.now c) }
{
    regex_syntax::class::intersection(a, b)
}
```

## Features

- **The syntax of regex-syntax 0.8**: literals and escapes (`\x7F`, `\x{10FFFF}`, `\u`, `\U`, `\n` and the others),
  `.`, `^`, `$`, `\A`, `\z`, word boundaries (`\b`, `\B`, `\<`, `\>`, `\b{start}`, `\b{end}`, `\b{start-half}`,
  `\b{end-half}`), classes with ranges, nesting, `&&`, `--`, `~~`, ASCII classes such as `[:alpha:]`, `\d`, `\s`,
  `\w`, `\p{..}` and `\P{..}`, repetitions greedy and lazy (`*`, `+`, `?`, `{n}`, `{n,}`, `{n,m}`), groups that capture,
  with names (`(?P<name>..)`, `(?<name>..)`) or without, and the flags `i`, `m`, `s`, `U`, `u`, `x` and `R`.
- **`Hir`** as the crate builds it: the same nodes, with the crate's smart constructors, which join literals,
  flatten concatenations and alternations, turn alternations of characters into classes, take out a common prefix,
  turn a class of one member into a literal, and keep repetitions of the empty string small.
- **The printer** of the crate's `hir::print`, byte for byte.
- **Classes** of code points, which step over the surrogates, or of bytes, with proved set operations.
- **Unicode 16.0.0**: every general category and script, under each of their names and aliases, and simple case
  folding.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [rustup](https://rustup.rs) and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so its compiler is built from source first. That takes four to six hours, needs 32 GiB of memory, and has to
be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository beside it: check every proof, and run the example
git clone https://github.com/jiayaoqijia/regex-syntax-rattle.git
cd regex-syntax-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.txt 30000)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.txt
```

The oracle reads the string literals of the crate's own tests, and the patterns of the `testdata` folder of `regex`,
from the copies that `cargo` downloads. The vector test prints `92477 the same, 32 refused here that the crate takes
(left-out properties), 0 different` and exits with 0: the 32 use properties that this port leaves out, named in
[Tests](#tests), and the oracle marks them. It exits with 1 for any other difference, and for a refusal of a pattern
that uses none of them. The first build took about twenty minutes on a shared
machine with 32 cores, most of it for the proofs of Rattle's standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "regex_syntax_rattle")
local_path_override(module_name = "regex_syntax_rattle", path = "../regex-syntax-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@regex_syntax_rattle//regex_syntax",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on the
definitions in [`regex_syntax/specs`](regex_syntax/specs). This is the core:

```
-- Whether a class, a list of ranges, holds `c`.
member [] _ = false
member (r ∷ rest) c = in_range r c || member rest c

-- What is left of `a` without `b`: nothing, `a`, or the parts below and above `b`.
minus unicode a b =
    cond (leb b.0 a.0 && leb a.1 b.1) []
      (cond (ltb (min a.1 b.1) (max a.0 b.0)) [ a ]
        (cond (ltb a.0 b.0) [ (a.0, prev unicode b.0) ] [] ++ cond (ltb b.1 a.1) [ (next unicode b.1, a.1) ] []))

-- `a` without each range of `b`, one after the other.
diff _ a [] = a
diff unicode a (b ∷ rest) = diff unicode (minus_all unicode a b) rest
```

`next` and `prev` step over the surrogates for code points, as the crate's `Bound` does for `char`. Each function of
[`class.rt`](regex_syntax/src/class.rt) gives exactly its definition, and
[`lemmas/Classes.antt`](regex_syntax/lemmas/Classes.antt) proves what the definitions hold:

```
member_diff : (u : Bool) (a b : List (ℕ × ℕ)) (c : ℕ) → valid u c ≡ true
    → member (diff u a b) c ≡ (member a c && not (member b c))
member_inter : (xs ys : List (ℕ × ℕ)) (c : ℕ) → member (inter xs ys) c ≡ (member xs c && member ys c)
member_negate : (u : Bool) (a : List (ℕ × ℕ)) (c : ℕ) → valid u c ≡ true
    → member (diff u (full u) a) c ≡ not (member a c)
member_union : (a b : List (ℕ × ℕ)) (c : ℕ) → Ordered a → Ordered b
    → member (canonical (a ++ b)) c ≡ (member a c || member b c)
```

`valid u c` says that `c` can be a member: a code point that is no surrogate, or a byte. `Ordered` says that each range
starts no later than it ends.

### What is proved

| Function | Promise |
|:--|:--|
| every function | Ends, and never panics, overflows or reads out of bounds, for every input (`#![total]`) |
| `parse`, `parse_bytes` | An error's offset is at most the length of the pattern (`ErrorFits`) |
| `class::difference`, `negate` | Give `diff` and the difference from `full`: what is in `a` and not in `b`, what is not in `a` |
| `class::intersection` | Gives `inter`: what is in both |
| `class::union`, `canonical` | Give `canonical`, sorted and joined: what is in either, what the ranges hold |
| `class::symmetric_difference` | What is in exactly one of the two |

The definitions compare each range with each and sort by insertion, so they take time that grows with the square of
the ranges. The code takes a faster way to the same answer when the classes are in the canonical form (`canon`:
sorted, with a gap between ranges), as the parser keeps every class: intersection, difference and negation walk once
over both classes, union merges them, and `canonical` sorts by halves, merging. Each walk is proved to give the
definition: [`lemmas/Walk.antt`](regex_syntax/lemmas/Walk.antt) for the intersection,
[`lemmas/Negate.antt`](regex_syntax/lemmas/Negate.antt) for difference and negation, and
[`lemmas/Union.antt`](regex_syntax/lemmas/Union.antt) for the union and the sort, through two theorems of
[`lemmas/Canon.antt`](regex_syntax/lemmas/Canon.antt):

```
canon_canonical : (xs : List (ℕ × ℕ)) → Ordered xs → Bounded xs → canon (canonical xs) ≡ true
canon_ext : (a b : List (ℕ × ℕ)) → canon a ≡ true → canon b ≡ true → ((c : ℕ) → member a c ≡ member b c)
    → a ≡ b
```

The first says that `canonical` gives the canonical form, of ranges that each start no later than they end, within 32
bits; the second, that two classes in it with the same members are the same list. Other classes take the definitions.

### What is only tested

- That `parse` gives the crate's `Hir`, node for node, and refuses what the crate refuses.
- That `print` writes what the crate's printer writes, and that what it writes parses back as what the crate writes
  does.
- The tables of general categories and scripts and of case folding, and the names that find them.
- The kind of an error and the place it points to, beyond being inside the pattern.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`regex_syntax/src`](regex_syntax/src), the definitions in
  [`regex_syntax/specs`](regex_syntax/specs), and the theorems in [`regex_syntax/lemmas`](regex_syntax/lemmas).
- **That they are the crate's.** The definitions of the class operations follow the crate's `hir/interval.rs`, and the
  tests compare the answers, but nothing proves that they agree.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, in `regex_syntax`, not counting the generated Unicode tables:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 2,640 | 150 | 1,040 |

The classes came first: each operation is a few loops over lists of ranges, each written as the definition it computes,
so that its proof is one invariant for each loop; the theorems about members are short inductions on the lists. The
walks over classes in the canonical form came later, for speed, and took most of the proofs: each step of a walk is a
lemma about the definition, and `canon_ext` turns the merges into the definition of the union and of the sort. The
parser, the `Hir` and the printer are tested, not proved, but they are total: they keep what is open on stacks, as the
crate's own parser does, so that every loop is bounded by the length of the pattern or the number of nodes, and the
build proves that none of them panics.

## Design

```mermaid
flowchart LR
    pattern["pattern"] --> parse["<b>parse</b><br/>groups and classes<br/>on stacks, flags"]
    parse --> hir["<b>Hir</b><br/>the smart<br/>constructors"]
    parse --> classes["<b>class</b><br/>union, intersection,<br/>difference, negation"]
    tables["<b>tables</b><br/>Unicode 16.0.0"] --> parse
    hir --> print["<b>print</b><br/>the printer, a dump"]
    classes --> hir
    classDef proved fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class classes proved
    class parse,hir,print,tables step
```

**One pass to `Hir`.** The crate parses a pattern into an `Ast` and then translates the `Ast` into a `Hir`. Here the
parser builds the `Hir` as it reads, with the same rules: the flags in force, folding and negation of classes, and the
refusals of a pattern for text, such as `(?-u:\xFF)`.

**Stacks, not recursion.** Open groups wait on a stack with the items and branches before them, and open classes on
another, as in the crate's `ast::parse`. Every loop is bounded by the length of the pattern, so the build proves that
the parser ends.

**Nodes in one list.** A `Hir` is a list of nodes, each part before the node that holds it, and the index of the top.
`Hir::concat`, `alternation` and the other constructors are the crate's, and add nodes to the list.

**Classes as lists of pairs.** A class is a `Vec<(u32, u32)>` of ranges, of code points or of bytes. On
classes in the canonical form the operations take one walk over both, proved to give what the simple definitions give:
see [Benchmarks](#benchmarks).

## API

| Part | Available |
|:--|:--|
| Parsing | `parse`, `parse_bytes` (with a limit of nesting), `parse::Error` and its kinds, `parse::NEST_LIMIT` |
| `Hir` | `Hir`, `Kind` (`Empty`, `Literal`, `Class`, `Look`, `Repetition`, `Capture`, `Concat`, `Alternation`), the constructors `empty`, `literal`, `class`, `look`, `repetition`, `capture`, `concat`, `alternation` |
| Printing | `Hir::print`, as the crate's `Display`; `Hir::dump`, a plain form of the nodes; `to_pattern` |
| Classes | `class::union`, `intersection`, `difference`, `symmetric_difference`, `negate`, `canonical`, `full`, `copy` |

A class is `(unicode, ranges)` in `Kind::Class`; an assertion is the number of the crate's `Look`, from `Start` at 0 to
`WordEndHalfUnicode` at 17. A pattern is given as `&str`, or as its bytes to `parse_bytes`.

### What is missing

- The crate's `Ast`, `ast::parse::Parser`, `ast::print`, `ast::Visitor`, `hir::Visitor` and `hir::translate` as
  stages of their own: here one parser does both.
- `ParserBuilder` and its options but `nest_limit`: `case_insensitive`, `multi_line`, `dot_matches_new_line`,
  `swap_greed`, `ignore_whitespace`, `unicode`, `utf8`, `line_terminator`, `octal`, `crlf` and `empty_min_range` at
  the start. The flags in the pattern all work.
- The boolean Unicode properties (`Alphabetic`, `Emoji`, `White_Space`, `Math` and the others as `\p{..}`), script
  extensions (`scx`), ages (`age`), and the break properties (`gcb`, `wb`, `sb`), which `parse` refuses.
- `Properties` but the longest match, `hir::literal`, `utf8`, `Hir::fail` and `dot` as such, `Class::case_fold_simple`
  and the other methods of `ClassUnicode` and `ClassBytes`.
- The crate's `Error`, `ErrorKind` and spans: an error here has one of twelve kinds of its own and one offset.

## Use it with an AI model

[`skills/regex-syntax-rattle`](skills/regex-syntax-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/regex-syntax-rattle
/plugin install regex-syntax-rattle@regex-syntax-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/regex-syntax-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Parse the user's pattern, and prove that the class I build from it never holds a character of my deny list.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`regex_syntax/src`](regex_syntax/src) | The code, with its contracts |
| [`regex_syntax/specs`](regex_syntax/specs) | The definitions: classes and their operations, errors that fit |
| [`regex_syntax/lemmas`](regex_syntax/lemmas) | Theorems for users: what each class operation holds, and that the walks give the definitions |
| [`regex_syntax/proofs`](regex_syntax/proofs) | The proofs of the code |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`tools`](tools) | The script that writes the table of characters for group names |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

[`tests/oracle`](tests/oracle) writes, for each pattern, what `regex-syntax` 0.8.12 gives: a dump of its `Hir`, what its
printer writes, and what its parser makes of that; or that it refuses the pattern.
[`tests/vector_test`](tests/vector_test) parses each pattern with this library and compares.

| Patterns | From | The same | Different | Left out |
|:--|:--|--:|--:|--:|
| The crate's own tests | string literals in its parser, translator and printer tests | 752 | 0 | 11 |
| `testdata` of `regex` 1.13.2 | every `regex = ..` | 897 | 0 | 21 |
| Unicode names | every general category and script, as `\p{..}`, `\P{..}`, `\p{gc=..}` or `\p{sc=..}`, and with `(?i)` | 828 | 0 | 0 |
| Random | 30,000 from each of three alphabets: operators, classes and their operators, groups, flags and escapes | 90,000 | 0 | 0 |
| **All** | | **92,477** | **0** | **32** |

The 32 left out are patterns that the crate accepts and this library refuses, because they use a property that it
leaves out: `age` (6, with the classes around them), the break properties `gcb`, `wb` and `sb` (15), script extensions
(5), and `Emoji`, `Math`, `Extended_Pictographic` and `Regional_Indicator` (6). The oracle marks each pattern that
names such a property, and the vector test counts those apart: it exits with 1 if a marked pattern is taken and differs,
if an unmarked one is refused, or for any other difference. Of the 49,388 patterns that both accept, the printer
writes what the crate's writes, and what it writes parses back as what the crate writes does.

The quickstart runs the tests. A wrong `Hir` is caught: a planted bug in `Hir::concat` that does not join literals
makes 23,761 cases fail, and the build still accepts it, since that is not proved.

## Benchmarks

On a shared x86-64 machine with 32 cores, the best of 30 runs, here and with the crate (`bench/rust`), built with
`-O3` and `--release`:

| Work | Rattle | Rust | Rattle / Rust |
|:--|--:|--:|--:|
| an e-mail address | 454 µs | 843 µs | 0.5 |
| a date | 590 µs | 731 µs | 0.8 |
| words, folded | 773 µs | 1.4 ms | 0.6 |
| Greek letters | 763 µs | 591 µs | 1.3 |
| a class with set operations | 2.0 ms | 1.8 ms | 1.1 |
| alternation with a prefix | 376 µs | 563 µs | 0.7 |
| no word characters | 725 µs | 744 µs | 1.0 |
| print an e-mail address, 100 times | 546 µs | 920 µs | 0.6 |
| literals x 100 | 80 µs | 92 µs | 0.9 |
| literals x 1000 | 811 µs | 933 µs | 0.9 |
| groups x 100 | 90 µs | 167 µs | 0.5 |
| groups x 1000 | 946 µs | 1.6 ms | 0.6 |
| classes x 100 | 35 µs | 80 µs | 0.4 |
| classes x 1000 | 330 µs | 732 µs | 0.5 |
| a class backwards x 100 | 15 µs | 22 µs | 0.7 |
| a class backwards x 1000 | 146 µs | 267 µs | 0.5 |

The first seven rows parse a pattern 100 times; `literals x 1000` parses one pattern of 1,000 copies of `abcdefgh`,
and so on; `a class backwards x 1000` is one class of 1,000 letters written from the last to the first, which have to
be sorted. Every row takes at most 1.3 times as long as in the crate. The classes that the parser makes are in the
canonical form, so their operations take one walk over both and the time grows with the number of ranges, not with
its square: `[\w&&[^\d]--[_]]+`, with the hundreds of ranges of `\w`, and `\W+`, which negates them, take about as
long as in the crate. Before those walks, the first took 330 times as long.

### How the time grows

Each pattern is made of n of something, and is parsed at n, 2n and 4n, the best of 5 runs each. The columns give the
time at 4n, and that time over the time at n: 4 when the time grows with the length, 16 when it grows with its square.
The letters are every second one from U+4E00 on, and the second class of two is every third; the classes are `[ab]`,
the class of classes `[[a][a]..]`, the alternatives `x0|x1|..`, the repetitions `a{2}`, the escapes `\x41`.

| Pattern | n | Rattle at 4n | Rust at 4n | Rattle, 4n / n | Rust, 4n / n |
|:--|--:|--:|--:|--:|--:|
| literals | 10,000 | 8.4 ms | 5.8 ms | 4.3 | 4.4 |
| alternatives | 2,000 | 12.5 ms | 10.2 ms | 5.3 | 4.3 |
| groups | 10,000 | 30.2 ms | 49.6 ms | 4.1 | 5.2 |
| groups n deep | 25 | 44 µs | 70 µs | 3.9 | 3.1 |
| a class of n letters | 2,000 | 1.0 ms | 1.9 ms | 4.1 | 4.5 |
| a class of n letters, the last first | 2,000 | 2.2 ms | 6.7 ms | 4.2 | 10.2 |
| classes | 2,000 | 3.3 ms | 9.4 ms | 4.3 | 4.3 |
| intersection of two classes of n letters | 2,000 | 1.4 ms | 3.9 ms | 4.8 | 4.3 |
| difference of two classes of n letters | 2,000 | 1.7 ms | 5.7 ms | 3.1 | 5.3 |
| symmetric difference of two classes of n letters | 2,000 | 1.3 ms | 5.8 ms | 4.0 | 4.2 |
| negation of a class of n letters | 2,000 | 607 µs | 2.9 ms | 4.0 | 4.7 |
| a class of n classes | 2,000 | 3.7 ms | 6.9 ms | 6.1 | 4.0 |
| letters folded | 2,000 | 1.9 ms | 6.0 ms | 3.6 | 4.0 |
| counted repetitions | 2,000 | 7.5 ms | 8.8 ms | 4.4 | 4.0 |
| Greek letters | 100 | 1.8 ms | 742 µs | 3.9 | 4.1 |
| a class of n word classes | 100 | 60.8 ms | 2.4 ms | 3.9 | 4.1 |
| escapes | 2,000 | 3.4 ms | 2.1 ms | 4.3 | 2.0 |
| negation twice of n letters, the last first | 2,000 | 2.3 ms | 7.0 ms | 3.8 | 8.0 |

No row grows with the square here. A class of n `\w` grows with n, but each union of `\w`'s hundreds of ranges
takes about 25 times as long as in the crate. `canonical` sorts a class written backwards once, by halves.
`bazel run //bench -- growth` and `cargo run --release -- growth` in `bench/rust` print the table.

## FAQ

### Is the `Hir` the crate's?

The tests say so for 92,477 patterns, node for node. The proofs say that the parser ends and never panics, and that
the class operations are set operations; which `Hir` a pattern gives is tested, not proved.

### Can I match with it?

No. This is the syntax only, as in the crate. A matcher takes the `Hir`:
[regex-automata-rattle](https://github.com/jiayaoqijia/regex-automata-rattle) has one with proofs, with its own parser.

### How does this relate to regex-automata-rattle?

That repository is a matcher, the crate `regex-automata`'s PikeVM, and it has a parser of its own: it reads the same
syntax into a small tree, of seven kinds of nodes, in which literals, flags, case folding and set operations are
already classes, and its proofs start at that tree. This one is the syntax alone, as the crate `regex-syntax` is: it
builds the crate's `Hir`, node for node, with the crate's smart constructors and printer, and proves the operations
on classes. The parser here started from that one, and the Unicode tables and case folding are that repository's.
Neither uses the other: a `Hir` from here is not yet the input of that matcher.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `regex-syntax` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src`, the definitions in `specs` and the theorems in `lemmas`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //regex_syntax:regex_syntax.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/regex-syntax-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

regex-syntax-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The syntax, the `Hir`, its constructors and its printer follow
[`regex-syntax`](https://github.com/rust-lang/regex/tree/master/regex-syntax) by Andrew Gallant and The Rust Project
Developers, which is under the [MIT](licenses/regex-syntax/LICENSE-MIT) or
[Apache 2.0](licenses/regex-syntax/LICENSE-APACHE) license. The parser and the Unicode tables started in
[regex-automata-rattle](https://github.com/jiayaoqijia/regex-automata-rattle). [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
