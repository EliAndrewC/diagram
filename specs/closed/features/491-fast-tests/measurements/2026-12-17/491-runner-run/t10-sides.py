#!/usr/bin/env python3
# 491 T10 (plan D3; US2 scenario 4): the correctness tier's step split over windows, each step's seconds summed beside its lines'
# merged wall, because since 2026-12-23 a run writes one line a crate and its lines overlap. Test-side is `test`, `suite` and
# `guard-cases`, as T02's; build-side is every other step. Usage: t10-sides.py <name>=<from ISO>..<to ISO> ...
import glob, json, sys
from datetime import datetime
ep = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
rows = []
for f in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    for l in open(f, errors="replace"):
        if '"make":"check-tier"' not in l: continue
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("ev") == "Phase": rows.append((d["step"], ep(d["t0"]), ep(d["t1"])))
def merged(iv):
    w, e = 0, 0
    for a, b in sorted(iv):
        if b > e: w += b - max(a, e); e = b
    return w / 60
TEST = {"test", "suite", "guard-cases"}
print("window\tside or step\tlines\tsummed min\tmerged wall min")
for arg in sys.argv[1:]:
    name, span = arg.split("=", 1); a, b = map(ep, span.split(".."))
    rs = [r for r in rows if a <= r[1] < b]
    groups = [("TEST-SIDE", [r for r in rs if r[0] in TEST]), ("BUILD-SIDE", [r for r in rs if r[0] not in TEST]), ("BOTH", rs)]
    groups += [(s, [r for r in rs if r[0] == s]) for s in sorted({r[0] for r in rs})]
    for g, x in groups:
        s = sum(r[2] - r[1] for r in x) / 60
        if s >= 0.05: print(f"{name}\t{g}\t{len(x)}\t{s:.1f}\t{merged([(r[1], r[2]) for r in x]):.1f}")
