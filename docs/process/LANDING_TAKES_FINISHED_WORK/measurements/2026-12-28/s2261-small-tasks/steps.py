# PROCESS: LANDING_TAKES_FINISHED_WORK.trial_code_kept_off
# The steps inside `make builder-checks` and `make builder-done` of the tasks named, from the event log: each second of a run goes to the
# step under way that began last, `shared-build` (the compiler cache's server, no step) left out; what no step holds is `no step named`.
# Usage: python3 steps.py <event log> S1404 S1494 ...
import json, sys, collections, statistics
from datetime import datetime
sec = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
tasks = sys.argv[2:]
runs = collections.defaultdict(list)
for line in open(sys.argv[1]):
    if '"Phase"' not in line or not any(f'"{t}"' in line for t in tasks):
        continue
    r = json.loads(line)
    if r.get("task") in tasks and r.get("make") in ("builder-checks", "builder-done") and r.get("run"):
        runs[r["task"], r["make"], r["run"]].append((sec(r["t0"]), sec(r["t1"]), r["step"]))
out = {m: collections.defaultdict(lambda: collections.Counter()) for m in ("builder-checks", "builder-done")}
count = collections.Counter()
for (task, make, _), steps in runs.items():
    count[make, task] += 1
    lo, hi = min(s[0] for s in steps), max(s[1] for s in steps)
    real = [s for s in steps if s[2] not in ("shared-build", "end")]
    cuts = sorted({lo, hi, *(x for s in real for x in s[:2])})
    for a, b in zip(cuts, cuts[1:]):
        on = [s for s in real if s[0] <= a and s[1] >= b]
        name = max(on, key=lambda s: (s[0], -s[1]))[2] if on else "no step named"
        out[make][name][task] += b - a
for make, rows in out.items():
    print(f"\n`make {make}`, seconds a task\n")
    print("| step | the middle task | " + " | ".join(tasks) + " |\n|---|---:|" + "---:|" * len(tasks))
    print("| runs | | " + " | ".join(str(count[make, t]) for t in tasks) + " |")
    mid = lambda c: statistics.median(c[t] for t in tasks)
    for name, c in sorted(rows.items(), key=lambda kv: -mid(kv[1])):
        print(f"| {name} | {mid(c):.1f} | " + " | ".join(f"{c[t]:.1f}" for t in tasks) + " |")
    print("| all | | " + " | ".join(f"{sum(c[t] for c in rows.values()):.0f}" for t in tasks) + " |")
