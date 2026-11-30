"""Join busy.py's samples with the run's Phase lines (feature 461 T249): per step, its seconds, the cores running (mean, median,
90th, max), rustc at once (max) and anonymous memory (max).

    python3 join.py BUSY.jsonl EVENTS_DIR CLONE_PATH
"""
import collections, glob, json, os, statistics, sys
from datetime import datetime

busy, events, clone = sys.argv[1:4]
S = [json.loads(l) for l in open(busy)]
summ = [s for s in S if s.get("summary")]
S = [s for s in S if not s.get("summary")]
lo, hi = S[0]["t"], S[-1]["t"]
ts = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
P = []
for f in glob.glob(os.path.join(events, "*.jsonl")):
    for l in open(f, errors="replace"):
        if '"Phase"' not in l or clone not in l:
            continue
        r = json.loads(l)
        if r.get("clone") == clone and ts(r["t1"]) >= lo - 1 and ts(r["t0"]) <= hi + 1:
            P.append((ts(r["t0"]), ts(r["t1"]), r["step"], r.get("crates", [r.get("name")])))
P.sort()
print(summ[0] if summ else "")
for a, b, step, cr in P:
    if step in ("slot-tell", "format"):
        continue
    # a step's span less any slot-wait inside it
    waits = [(x, y) for x, y, s, _ in P if s == "slot-wait" and a <= x and y <= b + 0.01 and step != "slot-wait"]
    start = max([y for x, y in waits], default=a)
    v = [s for s in S if start <= s["t"] <= b]
    if not v:
        print(f"{step:11} {b-a:6.1f} s (no sample) {cr}")
        continue
    r = [s["running"] for s in v]
    rc = [s["procs"].get("rustc", 0) + s["procs"].get("clippy-driver", 0) for s in v]
    print(f"{step:11} {b-a:6.1f} s (held {b-start:6.1f}) cores running mean {statistics.mean(r):4.1f} median {statistics.median(r):4.1f} "
          f"90th {sorted(r)[int(len(r)*.9)]:3} max {max(r):3} | rustc max {max(rc):2} | anon max {max(s['anon'] for s in v)/2**30:4.2f} GiB | {cr}")
