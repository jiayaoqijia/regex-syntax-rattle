# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## In short

This is a partial port: the parser to `Hir`, the printer and classes, without the crate's `Ast` as a stage of its own.
Proved: that nothing panics, overflows or fails to end, the parser included, for every pattern; that each operation on
classes computes its definition, also when it takes one walk over classes in the canonical form, and that those
definitions are the operations on sets of code points or bytes; that the canonical form is sorted, with ranges apart;
that an error points into the pattern. Tested only: that the parser gives the crate's `Hir`, that the printer writes
what the crate's writes and that what it writes parses back as what the crate writes does, the Unicode tables and case
folding.

## What is proved

**Everything ends.** The crate's root says `#![total]`: every function ends and none panics, overflows or reads out of
bounds, for every input. The parser keeps the groups and classes that are open on stacks of its own, as the crate's
`ast::parse` does, and each of its loops runs at most once for each character of the pattern; it refuses a pattern
nested more deeply than the limit, 250 by default. The printer walks a `Hir` with a stack too, at most two steps for
each node.

**Classes are sets.** [`regex_syntax/specs/Lib.antt`](regex_syntax/specs/Lib.antt) defines a class as a list of ranges
and `member` as what they hold, and defines each operation as the crate's `hir/interval.rs` computes it: `minus` takes
one range out of another, with the surrogates stepped over for code points; `diff`, `inter`, `canonical` (sorted, with
ranges that overlap or touch joined) and `full`. `class::difference`, `intersection`, `canonical`, `union`, `negate`,
`symmetric_difference` and `full` each give exactly their definition.
[`regex_syntax/lemmas/Classes.antt`](regex_syntax/lemmas/Classes.antt) then proves what they hold, for every `c` that can be a member (`valid`: a code point that is no surrogate, or a byte):

- `member_diff`: `c` is in `a` without `b` if and only if it is in `a` and not in `b`;
- `member_negate`: `c` is in the negation if and only if it is not in the class;
- `member_inter`: `c` is in the intersection if and only if it is in both, for every `c`;
- `member_canonical`, `member_union`: the canonical form holds what the ranges hold, and the union what either holds,
  when each range starts no later than it ends (`Ordered`);
- `member_symmetric`: the symmetric difference holds what exactly one of them holds.

**Classes in the canonical form take one walk.** The definitions compare each range with each, and sort by insertion.
`canon` (in `specs`) says that a class is in the canonical form: sorted, each range within 32 bits and ending before
the next one starts, with a gap. When the classes are in it, as the parser keeps them, the code takes another way to
the same answer, and the proofs say that it is the same:

- `walk_inter` ([`Walk.antt`](regex_syntax/lemmas/Walk.antt)): the walk over both classes is `inter`;
- the steps of [`Negate.antt`](regex_syntax/lemmas/Negate.antt): a part of a range below the range of `b` being taken
  out stays as it is (`diff_head`), and each range of `a` is cut apart from the others (`diff_append`), so the walks
  for negation and difference give `diff`;
- `union_walk` ([`Union.antt`](regex_syntax/lemmas/Union.antt)): merging two classes and joining the ranges that touch
  gives `canonical (a ++ b)`; `canon_same`: sorting by halves gives `canonical a`;
- `canonical_canon`, `canon_canonical` and `canon_ext` ([`Canon.antt`](regex_syntax/lemmas/Canon.antt)): a class in
  the canonical form is its own canonical form; `canonical` gives the canonical form, of ranges that each start no
  later than they end, within 32 bits; and two classes in the canonical form with the same members are equal.

Whether a class is in the canonical form is checked when the function is called (`is_canon`, proved to compute
`canon`); a class that is not takes the definitions.

**Errors point into the pattern.** `parse` and `parse_bytes` promise `ErrorFits`: an error's offset is at most the
length of the pattern.

## What is only tested

- That `parse` gives the crate's `Hir` for each pattern, and refuses what the crate refuses: the dump of each node is
  compared with the crate's on the patterns of the crate's own tests, the `testdata` of `regex`, every name of a
  general category and a script, and random patterns ([Tests](README.md#tests) has the counts).
- That `print` writes what the crate's printer writes, and that what it writes parses back as what the crate writes
  does.
- The Unicode tables and simple case folding, which come from the crate's tables through regex-automata-rattle.
- The kind of an error and where it points, beyond being in the pattern: the crate's spans are not compared.

## What the proofs rest on

- Rattle's compiler, its proof checker AnTT, and the contracts of its standard library, as of commit
  [`3237c1496`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56). No axiom, no
  `unproved` and no `proved = False` is used here.
- The definitions in `specs`: a proof shows that the code computes them, and the lemmas show what they hold. If a
  definition said something else than the crate means, the proofs would not notice; the tests compare with the crate.

## What the proofs don't cover

Time and memory. On classes in the canonical form, which the parser always makes, the operations take time in
proportion to the ranges, and `canonical` sorts by halves; a class given to `class::difference`, `intersection` or
`negate` that is not in that form takes the definitions, which compare each range with each, and `canonical` sorts by
insertion a class with a range that ends before it starts. Nothing about time is proved.
