#!/usr/bin/env python3
"""Edit one theorem of a .lex.tex file in place: swap the two sides of its top-level equation.

    edit.py FILE THEOREM

A statement edit that keeps the theorem true and decidable, so the kernel's verdict is unchanged
and only that theorem's kernel term moves.
"""
import sys

def swap(s, name):
    i = s.index(f"name: {name},")
    j = s.index("statement: ", i) + len("statement: ")
    depth, k, eq = 0, j, None
    while True:
        c = s[k]
        depth += c == "("
        depth -= c == ")"
        if depth == 1 and eq is None and s.startswith(" = ", k):
            eq = k
        k += 1
        if depth == 0:
            break
    left, right = s[j + 1:eq], s[eq + 3:k - 1]
    return s[:j] + f"({right} = {left})" + s[k:]

path, name = sys.argv[1], sys.argv[2]
s = open(path).read()
t = swap(s, name)
assert t != s
open(path, "w").write(t)
print(f"edited {name} in {path}")
