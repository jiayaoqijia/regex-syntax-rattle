---
name: regex-syntax-rattle
description: "Use regex-syntax-rattle, the syntax of regular expressions for Rattle with proofs. Use when Rattle code (.rt files) parses a regular expression, walks or prints its Hir, or computes with classes of code points or bytes (union, intersection, difference, negation); when porting Rust code that uses the `regex-syntax` crate; or when a proof has to say what a class holds."
license: GPL-3.0-only
---

# regex-syntax-rattle

The Rust crate `regex-syntax` 0.8.12: a pattern parsed into the crate's `Hir`, the crate's printer, and classes of code
points or bytes. A partial port. Proved: nothing panics or overflows and every call ends, the parser included; each
class operation computes its definition, and the definitions are the set operations; an error's offset is inside the
pattern. Tested only: that the `Hir` and the printout are the crate's, against the crate.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `regex-syntax-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/regex-syntax-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "regex_syntax_rattle")
   local_path_override(module_name = "regex_syntax_rattle", path = "../regex-syntax-rattle")
   ```

3. Add `"@regex_syntax_rattle//regex_syntax"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
match regex_syntax::parse("(?i)a[b-d]+") {
    Ok(h) => {
        let text = h.print();        // the bytes of "(?:[Aa][B-Db-d]+)", as the crate's Display
        let top = h.root;            // h.nodes[top] is a Kind, its parts are indices into h.nodes
    }
    Err(e) => { /* e.kind is one of the constants of parse, e.at an offset in bytes */ }
}
let both = regex_syntax::class::intersection(&[(0x41, 0x5A)], &[(0x50, 0x7A)]);   // [(0x50, 0x5A)]
```

- `parse(&str)` and `parse_bytes(&[u8], limit)` give `Result<Hir, Error>`, as the crate's `regex_syntax::parse` and
  `ParserBuilder::new().nest_limit(limit)`. There are no other options; the flags in the pattern all work.
- A `Hir` is a list of nodes, `Kind::Empty`, `Literal(bytes)`, `Class(unicode, ranges)`, `Look(n)`,
  `Repetition(min, max, greedy, sub)`, `Capture(index, name, sub)`, `Concat(subs)`, `Alternation(subs)`, where the
  parts are indices; `Look(n)` is the `n`-th variant of the crate's `Look`. An empty class is the crate's `fail`.
- A class is a list of `(first, last)` pairs. `class::union`, `intersection`, `difference`, `symmetric_difference`,
  `negate(unicode, ..)` and `canonical` work on code points, stepping over the surrogates, or on bytes up to 255.
- Missing: the crate's `Ast` as a stage of its own, the boolean Unicode properties, script extensions, ages and the
  break properties, `Properties` but the longest match, and the crate's error kinds and spans.

## Prove with it

`Rattle.regex_syntax.specs` has the definitions, `Rattle.regex_syntax.specs.Lemmas.Classes` the theorems. Import each
in a `ghost { from … use … };` line of its own.

| Word | Meaning |
|:--|:--|
| `member xs c` | Whether one of the ranges holds `c` |
| `valid unicode c` | `c` can be a member: a code point that is no surrogate, or a byte |
| `diff unicode a b`, `inter a b`, `canonical xs`, `full unicode` | The operations, as the code computes them |
| `Ordered xs` | Each range starts no later than it ends |
| `ErrorFits result n` | An error's offset is at most `n` |

| After | The fact is |
|:--|:--|
| `class::difference(u, a, b)` | `result ≡ diff u a.now b.now` |
| `class::intersection(a, b)` | `result ≡ inter a.now b.now` |
| `class::union(a, b)` | `result ≡ canonical (a.now ++ b.now)` |
| `class::negate(u, a)` | `result ≡ diff u (full u) a.now` |
| `class::canonical(a)` | `result ≡ canonical a.now` |
| `parse(p)`, `parse_bytes(p, limit)` | `ErrorFits result (length p.now)` |

Then `member_diff`, `member_inter`, `member_negate`, `member_union`, `member_symmetric` and `member_canonical` turn
these into what a class holds: for example `member (inter a b) c ≡ (member a c && member b c)`. The example's proof is
one line: `rw known.intersection.ensures.value (member_inter _ _ c)`. That the `Hir` is the crate's is tested, not
proved.

On classes in the canonical form (`canon xs ≡ true`: sorted, with a gap between ranges), as the parser makes them,
the operations take one walk, with the same contracts. `Rattle.regex_syntax.specs.Lemmas.Canon` has `canon_canonical`,
that `canonical` gives that form, and `canon_ext`, that two classes in it with the same members are equal.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about twenty minutes.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
