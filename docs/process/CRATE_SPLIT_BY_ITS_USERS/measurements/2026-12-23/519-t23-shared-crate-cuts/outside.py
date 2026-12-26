# 519 T23: what the crates above name of a shared crate's modules, and how many crates stand above each of them.
# usage: outside.py <tree> <crate> [<module prefix> ...]
import collections, sys
from model import *
T, C, *pre = sys.argv[1:]
cr = load(T); rev = collections.defaultdict(set)
for c, v in cr.items():
    for d in v["deps"]: rev[d].add(c)
def up(c):
    s, st = set(), [c]
    while st:
        for y in rev[st.pop()] - s: s.add(y); st.append(y)
    return s
got = collections.defaultdict(lambda: collections.defaultdict(set))
for c, v in cr.items():
    if c == C: continue
    for p, s in v["src"].items():
        if is_test(p): continue
        for k, q in paths(cr, c, p, lib_text(p, s)):
            m = "::".join(q)
            if k == C and (not pre or any("/".join(q).startswith(x) for x in pre)): got[c][m].add(p)
for c in sorted(got, key=lambda c: -len(up(c))): print(f"{c} ({len(up(c))} above): " + ", ".join(f"{m} x{len(f)}" for m, f in sorted(got[c].items())))
