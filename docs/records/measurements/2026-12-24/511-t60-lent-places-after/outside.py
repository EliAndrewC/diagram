"""Promotion's waits for a compile place that waits.py leaves out: its tree's `slot-wait` lines in no `build` span, by what follows them.

    python3 outside.py <from UTC> <to UTC>          e.g. 2026-12-23T13:00Z 2026-12-24T13:00Z
"""
import collections, glob, json, sys
from datetime import datetime

at = lambda x: datetime.fromisoformat(x.replace("Z", "+00:00")).timestamp()
lo, hi = at(sys.argv[1]), at(sys.argv[2])
waits, spans = {}, set()
for f in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    for l in open(f, errors="replace"):
        if '"Phase"' not in l or '/check"' not in l:
            continue
        try:
            r = json.loads(l)
        except ValueError:
            continue
        if not r.get("clone", "").endswith("/check") or not r.get("t1") or not lo <= at(r["t0"]) <= hi:
            continue
        span = (at(r["t0"]), at(r["t1"]))
        if r["step"] == "slot-wait":
            waits[span] = r
        else:
            spans.add((*span, r["step"], r.get("make", "")))
by = collections.defaultdict(list)
for (a, b), r in waits.items():
    held = {s[2] for s in spans if s[0] <= a + .5 and b <= s[1] + .5}
    after = {s[2] for s in spans if abs(b - s[0]) < 1.5}
    kind = "in a build" if "build" in held else "before a tool build" if "tool-build" in after | held else "in " + ",".join(sorted(held)) if held else "no span"
    by[kind, r.get("make", "")].append((round(b - a), r["t0"], r.get("name", ""), r.get("why", "")))
for k, v in sorted(by.items(), key=lambda x: -sum(y[0] for y in x[1])):
    print(k, len(v), "waits,", sum(x[0] for x in v), "s; longest", sorted(v, reverse=True)[:3])
