# 519 T23: each top-level module of a shared crate: its lines, the commits that edited its library, what it names in its own crate,
# and the crates whose library names it. usage: graph.py <tree> <git> <since> <rev> <crate>
import collections, sys
from model import *
T, G, S, R, C = sys.argv[1:6]
cr = load(T); me = cr[C]
top = lambda p: p.removesuffix(".rs").split("/")[0]
mods = {top(p) for p in me["src"]} - {"lib"}
size = collections.Counter(); inner = collections.defaultdict(set); users = collections.defaultdict(set)
for c, v in cr.items():
    for p, s in v["src"].items():
        if c == C: size[top(p)] += s.count("\n")
        if is_test(p): continue
        for k, q in paths(cr, c, p, lib_text(p, s)):
            if k == C and q and q[0] in mods:
                if c != C: users[q[0]].add(c)
                elif q[0] != top(p): inner[top(p)].add(q[0])
ed = collections.Counter(); te = collections.Counter()
for h, ps in commits(G, S, R, cr):
    for m in {top(p) for c, p in ps if c == C and not is_test(p)}: ed[m] += 1
    for m in {top(p) for c, p in ps if c == C} : te[m] += 1
short = lambda c: c.removeprefix("l7r_").replace("gate_", "g:").replace("guard_", "G:")
for m in sorted(mods, key=lambda m: (-ed[m], -size[m])):
    u = sorted(map(short, users[m]))
    print(f"{m}: {size[m]} lines, lib edits {ed[m]} (any {te[m]}), names {' '.join(sorted(inner[m])) or '-'}; named by {len(u)}: {' '.join(u) if len(u) <= 14 else ' '.join(u[:8]) + ' ...'}")
