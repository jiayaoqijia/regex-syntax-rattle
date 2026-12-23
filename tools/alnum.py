#!/usr/bin/env python3
# Copyright 2026 The regex-syntax-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only
"""Writes regex_syntax/src/alnum.rt, the characters that are alphabetic and numeric, from the Unicode tables of
regex-syntax: `ALPHABETIC` of `property_bool.rs`, and `DECIMAL_NUMBER`, `LETTER_NUMBER` and `OTHER_NUMBER` of
`general_category.rs`, joined.

Usage: alnum.py SYNTAX ROOT, where SYNTAX is the folder of regex-syntax 0.8.12 and ROOT this repository.
"""
import re
import sys

SYNTAX, ROOT = sys.argv[1], sys.argv[2]


def char(lit):
    lit = lit[1:-1]
    m = re.fullmatch(r"\\u\{([0-9a-fA-F]+)\}", lit)
    if m:
        return int(m.group(1), 16)
    esc = {"\\'": "'", '\\\\': '\\', '\\n': '\n', '\\t': '\t', '\\r': '\r', '\\0': '\0', '\\"': '"'}
    if lit in esc:
        return ord(esc[lit])
    assert len(lit) == 1, lit
    return ord(lit)


def ranges(path, name):
    text = open(path, encoding="utf-8").read()
    body = text[text.index(f"pub const {name}:"):]
    body = body[body.index("&[") + 2: body.index("];")]
    pairs = re.findall(r"\(('(?:[^'\\]|\\.|\\u\{[0-9a-fA-F]+\})'), ('(?:[^'\\]|\\.|\\u\{[0-9a-fA-F]+\})')\)", body)
    return [(char(a), char(b)) for a, b in pairs]


def canonical(rs):
    out = []
    for a, b in sorted(rs):
        if out and a <= out[-1][1] + 1:
            out[-1] = (out[-1][0], max(out[-1][1], b))
        else:
            out.append((a, b))
    return out


def table(name, doc, rs):
    flat = [v for r in rs for v in r]
    lines = [f"/// {doc}: the first and the last of each of {len(rs)} ranges.",
             f"pub static {name}: [u32; {len(flat)}] = ["]
    for i in range(0, len(flat), 12):
        lines.append("    " + ", ".join(f"0x{v:X}" for v in flat[i:i + 12]) + ",")
    lines.append("];")
    return "\n".join(lines) + "\n"


tables = f"{SYNTAX}/src/unicode_tables"
alpha = canonical(ranges(f"{tables}/property_bool.rs", "ALPHABETIC"))
numeric = canonical(sum((ranges(f"{tables}/general_category.rs", n)
                         for n in ["DECIMAL_NUMBER", "LETTER_NUMBER", "OTHER_NUMBER"]), []))
with open(f"{ROOT}/regex_syntax/src/alnum.rt", "w", encoding="utf-8") as f:
    f.write("// Copyright 2026 The regex-syntax-rattle Authors\n// SPDX-License-Identifier: GPL-3.0-only\n\n")
    f.write("//! The characters that may be in a group's name, written by tools/alnum.py from the Unicode tables of\n")
    f.write("//! regex-syntax 0.8.12.\n\n")
    f.write(table("ALPHABETIC", "The characters of the property Alphabetic", alpha))
    f.write("\n")
    f.write(table("NUMERIC", "The characters of the general categories Nd, Nl and No", numeric))
print(len(alpha), len(numeric))
