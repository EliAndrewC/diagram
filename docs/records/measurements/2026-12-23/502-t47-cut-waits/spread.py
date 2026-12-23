"""How the waits for a compile place spread: each long wait of a builder tree, and the later-come waits of other builder trees it saw served first.

    python3 spread.py <from UTC> <to UTC>
"""
import glob, json, re, statistics, sys
from datetime import datetime
def at(t): return datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()
lo, hi = at(sys.argv[1]), at(sys.argv[2])
w = set()
for p in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    with open(p, errors="replace") as fh:
        for line in fh:
            if '"slot-wait"' not in line: continue
            try: d = json.loads(line)
            except ValueError: continue
            m = re.search(r"/\.worktrees/((b|light)\d+)$", d.get("clone", ""))
            if m and d.get("step") == "slot-wait" and not d.get("scratch") and lo <= at(d["t0"]) <= hi: w.add((at(d["t0"]), at(d["t1"]), m.group(1), d.get("make") or ""))
w = sorted(w)
print("wait band | waits | seconds | later-come waits of other builder trees that ended first: median, max | share passed by one or more")
for a, b in ((0, 60), (60, 170), (170, 600), (600, 1800), (1800, 1e9)):
    x = [i for i in w if a <= i[1] - i[0] < b]
    n = [sum(1 for j in w if i[0] < j[0] and j[1] < i[1] and j[2] != i[2]) for i in x]
    if x: print(f"{a} to {b:.0f} s | {len(x)} | {sum(i[1]-i[0] for i in x):.0f} | {statistics.median(n)}, {max(n)} | {sum(k > 0 for k in n) / len(n):.0%}")
