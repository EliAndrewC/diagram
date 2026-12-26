"""Read live.py's record against the slot-wait lines (feature 461 T249): for each state (wide slots held, a tree waiting or not),
its seconds, the container's cores used (median / mean / 10th), the share of seconds with 4+ cores idle, CPU pressure, rustc.

    python3 live-read.py LIVE.jsonl EVENTS_DIR[,..]
"""
import collections, glob, json, os, statistics, sys
from datetime import datetime

L = [json.loads(l) for l in open(sys.argv[1])]
ts = lambda s: datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
lo, hi = L[0]["t"], L[-1]["t"]
W = []
for e in sys.argv[2].split(","):
    for f in glob.glob(os.path.join(e, "*.jsonl")):
        for l in open(f, errors="replace"):
            if '"slot-wait"' in l:
                r = json.loads(l)
                if not r.get("scratch") and ts(r["t1"]) >= lo and ts(r["t0"]) <= hi:
                    W.append((ts(r["t0"]), ts(r["t1"])))
print(f"{len(L)} s live, {datetime.utcfromtimestamp(lo):%H:%M:%S}-{datetime.utcfromtimestamp(hi):%H:%M:%S}Z; {len(W)} slot waits")
by = collections.defaultdict(list)
for s in L:
    w = sum(1 for a, b in W if a <= s["t"] <= b)
    s["w"] = w
    by[(s["wide"], s["lane"], min(w, 3))].append(s)
print("(wide held, lane held, waiters capped 3): seconds | cores used median / mean / 10th | host median | idle>=4 share | cpu_some median | rustc median / max | anon GiB max | avail GiB min")
for k in sorted(by):
    v = by[k]
    c = sorted(s["cores"] for s in v)
    print(f"  {k}: {len(v):5} | {statistics.median(c):5.1f} / {statistics.mean(c):5.1f} / {c[len(c)//10]:5.1f} | {statistics.median(s['host_cores'] for s in v):5.1f} | "
          f"{sum(1 for x in c if x <= 18) / len(c):4.2f} | {statistics.median(s['cpu_some'] for s in v):4.2f} | "
          f"{statistics.median(s['rustc'] for s in v):3} / {max(s['rustc'] for s in v):3} | {max(s['anon'] for s in v)/2**30:4.2f} | {min(s['avail'] for s in v)/2**30:4.2f}")
full = [s for s in L if s["wide"] >= 2 and s["w"] >= 1]
if full:
    c = [s["cores"] for s in full]
    print(f"both wide slots held and a tree waiting: {len(full)} s ({len(full)/len(L):.0%}); cores used mean {statistics.mean(c):.1f}; "
          f"seconds with 4+ of 22 idle {sum(1 for x in c if x <= 18)} ({sum(1 for x in c if x <= 18)/len(c):.0%}), with 8+ idle {sum(1 for x in c if x <= 14)} ({sum(1 for x in c if x <= 14)/len(c):.0%})")
c = [s["cores"] for s in L]
print(f"all: cores used mean {statistics.mean(c):.1f}, median {statistics.median(c):.1f}; host MemAvailable min {min(s['avail'] for s in L)/2**30:.2f} GiB; container anon max {max(s['anon'] for s in L)/2**30:.2f} GiB")
