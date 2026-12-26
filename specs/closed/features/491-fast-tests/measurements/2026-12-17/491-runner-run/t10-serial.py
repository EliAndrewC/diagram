#!/usr/bin/env python3
# 491 T10 (plan D3): the serial seconds of `runner::run`'s tests, now in two crates, from libtest JSON written as run-binaries.sh writes
# it (--test-threads=1, --report-time). Usage: t10-serial.py <lane_batch json> <lane_snapshot json>   (group, tests, seconds, 100 ms or more)
import json, sys
def tests(f):
    out = []
    for l in open(f):
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("type") == "test" and d.get("event") in ("ok", "failed"): out.append((d["name"], d.get("exec_time", 0), d["event"]))
    return out
b, s = tests(sys.argv[1]), tests(sys.argv[2])
git = lambda n: n.startswith("run::tests::")
G = [("lane_batch run:: (its own)", [t for t in b if t[0].startswith("run::")]),
     ("lane_snapshot run:: outside run::tests", [t for t in s if t[0].startswith("run::") and not git(t[0])]),
     ("lane_snapshot run::tests, whole-run tests", [t for t in s if git(t[0])]),
     ("lane_batch tests::whole_run, the same again", [t for t in b if t[0].startswith("tests::whole_run::")]),
     ("lane_batch, not the module", [t for t in b if not t[0].startswith(("run::", "tests::whole_run::"))])]
G.insert(4, ("THE MODULE, the four above", G[0][1] + G[1][1] + G[2][1] + G[3][1]))
for n, x in G: print(f"{n}\t{len(x)}\t{sum(t[1] for t in x):.1f}\t{sum(t[1] >= .1 for t in x)}\tfailed {sum(t[2] != 'ok' for t in x)}")
