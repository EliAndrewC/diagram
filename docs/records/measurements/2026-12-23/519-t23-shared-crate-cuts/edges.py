# 519 T23: which single dependency on a shared crate keeps the most crates above it: each direct user's edge dropped in turn, the best kept,
# and again. A step's figures say what the commits since 2026-12-20 would save. usage: edges.py <tree> <git> <since> <rev> <crate> [<steps>]
import sys
C, STEPS = sys.argv[5], int(sys.argv[6]) if len(sys.argv) > 6 else 6
from replay import *
DEPS = {c: set(v["deps"]) for c, v in cr.items()}
def ups(deps):
    rev = collections.defaultdict(set)
    for a, d in deps.items():
        for b in d: rev[b].add(a)
    out = {}
    for c in cr:
        s, st = {c}, [c]
        while st:
            for y in rev[st.pop()] - s: s.add(y); st.append(y)
        out[c] = s
    return out
def cost(deps):
    u = ups(deps); n = t = 0
    for h, ps in LOG:
        al = {c for c, _ in ps}
        for c, p in ps:
            if not is_test(p): al |= u[c]
        n += len(al); t += sum(SIZE[c] for c in al)
    return n, t / 1e6, len(u[C]) - 1
now = cost(DEPS); print(f"{C}: {now[2]} above; {now[0]} crate builds, {now[1]:.2f} M lines")
gone = []
for _ in range(STEPS):
    # an edge alone may save nothing while a second holds the same crates: pairs are tried where no single edge pays
    us = [c for c in DEPS if C in DEPS[c]]; best = None
    for e in [(a,) for a in us] + [(a, b) for a in us for b in us if a < b]:
        if len(e) == 2 and best and best[0][1] < now[1] - 0.05: break
        k = cost({c: d - {C} if c in e or c in gone else d for c, d in DEPS.items()})
        if best is None or k[1] < best[0][1]: best = (k, e)
    gone += best[1]; DEPS = {c: d - {C} if c in gone else d for c, d in DEPS.items()}
    print(f"  without {' and '.join(best[1])}: {best[0][2]} above, saves {now[0] - best[0][0]} crate builds, {now[1] - best[0][1]:.2f} M lines more"); now = best[0]
