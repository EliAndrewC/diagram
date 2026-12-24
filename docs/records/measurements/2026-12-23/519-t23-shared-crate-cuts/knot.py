# 519 T23: which of a shared crate's pieces name which, with the names, tests out. usage: knot.py <tree> <crate>
import collections, sys
from model import *
T, C = sys.argv[1:3]
cr = load(T); pre = sorted(each_of(cr, C), key=lambda x: -len(x))
piece = lambda q: next((x for x in pre if q == x or q.startswith(x + "/")), "?")
got = collections.defaultdict(lambda: collections.defaultdict(collections.Counter)); size = collections.Counter()
for p, s in cr[C]["src"].items():
    me = piece(p.removesuffix(".rs")); size[me] += s.count("\n")
    if is_test(p): continue
    for k, q in paths(cr, C, p, lib_text(p, s)):
        if k != C or not q: continue
        to = next((piece("/".join(q[:i])) for i in range(len(q), 0, -1) if "/".join(q[:i]) in cr[C]["mods"]), None)
        if to and to != me: got[me][to]["::".join(q[1:])] += 1
for a in sorted(got): print(f"{a} ({size[a]}):" + "".join(f"\n    -> {b}: {', '.join(sorted(n))}" for b, n in got[a].items()))
