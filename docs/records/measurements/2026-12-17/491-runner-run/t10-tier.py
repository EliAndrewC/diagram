#!/usr/bin/env python3
# 491 T10 (plan D3): the correctness tier's test wall over windows, counted one way for logs of both forms. Since 2026-12-23 a
# run's crates write one `test` line each, their t0 a millisecond apart, so tier-split.sh, which takes a run as the lines sharing a
# t0, counts one run several times. Here a run is a stretch of `test` lines that overlap one another in one clone.
# Usage: t10-tier.py <name>=<from ISO>..<to ISO> ...     (a row a window: all runs, then the runs that hold a lane crate)
import glob, json, sys, bisect
from datetime import datetime
EV = "/diagram/.git/l7r-events"
ep = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
# The crate that held `runner::run` until 494 T35 (2026-12-18), and the two its modules are in since.
HELD = {"rust/gate/crates/lane"}, {"rust/gate/crates/lane_batch", "rust/gate/crates/lane_snapshot"}
SPLIT = ep("2026-12-18T23:37:39Z")
load = []
for f in glob.glob(EV + "/samples/mem-samples*.jsonl"):
    for l in open(f, errors="replace"):
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("load1") is not None: load.append((ep(d["utc"]), d["load1"]))
load.sort(); lt = [x[0] for x in load]
rows = []
for f in glob.glob(EV + "/*.jsonl"):
    for l in open(f, errors="replace"):
        if '"make":"check-tier"' not in l or '"step":"test"' not in l: continue
        try: d = json.loads(l)
        except ValueError: continue
        if d.get("ev") == "Phase" and d["t0"] >= "2026-12-15": rows.append((d.get("clone"), ep(d["t0"]), ep(d["t1"]), set(d.get("crates") or [])))
rows.sort(key=lambda r: (r[0] or "", r[1]))
runs = []
for c, a, b, k in rows:
    if runs and runs[-1][0] == c and a < runs[-1][2]:
        r = runs[-1]; r[2] = max(r[2], b); r[3] |= k; r[4].append((b - a, k))
    else: runs.append([c, a, b, set(k), [(b - a, k)]])
def mean_load(rs):
    s = w = 0
    for r in rs:
        v = [x[1] for x in load[bisect.bisect_left(lt, r[1] - 10):bisect.bisect_right(lt, r[2])]]
        if v: s += sum(v) / len(v) * (r[2] - r[1]); w += r[2] - r[1]
    return f"{s / w:.1f}" if w else "-"
print("window\truns\ttest wall min\tmedian run s\tmean load1\tholding runs\ttheir wall min\ttheir median run s\ttheir load1\tthe holding crates' own lines, min\ttheir median line s")
med = lambda v: f"{sorted(v)[len(v) // 2]:.1f}" if v else "-"
for arg in sys.argv[1:]:
    name, span = arg.split("=", 1); a, b = map(ep, span.split(".."))
    rs = [r for r in runs if a <= r[1] < b]
    held = lambda t: HELD[t >= SPLIT]
    h = [r for r in rs if r[3] & held(r[1])]
    own = [d for r in h for d, k in r[4] if k & held(r[1])]
    w = lambda x: [r[2] - r[1] for r in x]
    print("\t".join(map(str, [name, len(rs), f"{sum(w(rs)) / 60:.1f}", med(w(rs)), mean_load(rs), len(h), f"{sum(w(h)) / 60:.1f}", med(w(h)), mean_load(h), f"{sum(own) / 60:.1f}", med(own)])))
