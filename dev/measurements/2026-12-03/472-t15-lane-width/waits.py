"""472 T15: the slot-wait lines of a window by kind (wide, the lane's) and make target, with quantiles, per hour, and the lane's
holders by step from holds.jsonl. Run: python3 -I waits.py <since ISO> <until ISO> [<common git dir>, default /diagram/.git]
[<holds.jsonl>, default ~/.cache/l7r-build-slots/holds.jsonl]. Reads day.py's rows (same dedupe, same lane test)."""
import glob, json, os, sys
from collections import Counter, defaultdict
from datetime import datetime
SINCE, UNTIL = sys.argv[1], sys.argv[2]
GIT = sys.argv[3] if len(sys.argv) > 3 else "/diagram/.git"
HOLDS = sys.argv[4] if len(sys.argv) > 4 else os.path.expanduser("~/.cache/l7r-build-slots/holds.jsonl")
P = lambda s: datetime.fromisoformat(s.rstrip("Z"))
rows, seen = [], set()
for f in sorted(glob.glob(f"{GIT}/l7r-events/*.jsonl")):
    for line in open(f, errors="replace"):
        if '"slot-' not in line:
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("ev") != "Phase" or r.get("src") != "rust" or not str(r.get("step", "")).startswith("slot-"):
            continue
        if not (SINCE <= r.get("t0", "") < UNTIL):
            continue
        k = (r["step"], r["t0"], r.get("t1"), r.get("clone"), tuple(r.get("crates", [])), r.get("make"))
        if k in seen:
            continue
        seen.add(k)
        r["d"] = (P(r["t1"]) - P(r["t0"])).total_seconds()
        rows.append(r)
smalls = defaultdict(list)
for r in rows:
    if r["step"] == "slot-small":
        smalls[r.get("clone")].append(r)
def lane_code(w):
    for s in smalls.get(w.get("clone"), []):
        if abs((P(s["t0"]) - P(w["t0"])).total_seconds()) < 0.05:
            return s.get("code")
    return None
def q(xs, p):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(p * len(xs)))] if xs else 0.0
waits = [w for w in rows if w["step"] == "slot-wait" and w.get("scratch") is not True]
by = defaultdict(list)
hours = defaultdict(lambda: [0.0, 0.0])
codes = Counter()
for w in waits:
    c = lane_code(w)
    kind = "wide" if c is None else "lane"
    if c is not None:
        codes[c] += 1
    by[(kind, w.get("make") or "-")].append(w["d"])
    hours[w["t0"][:13]][0 if kind == "wide" else 1] += w["d"]
print(f"window {SINCE} to {UNTIL}; slot-wait lines {len(waits)} (scratch left out)")
for kind in ("wide", "lane"):
    allk = [d for (k, _), ds in by.items() if k == kind for d in ds]
    print(f"\n{kind}: {len(allk)} lines, {sum(allk):.1f} s; median {q(allk, .5):.1f} s, 90th {q(allk, .9):.1f}, max {max(allk or [0]):.1f}")
    for (k, m), ds in sorted(by.items(), key=lambda kv: -sum(kv[1])):
        if k == kind:
            print(f"  {m:18} {len(ds):5} lines {sum(ds):9.1f} s  median {q(ds, .5):6.1f}  90th {q(ds, .9):6.1f}  max {max(ds):6.1f}")
print("\nlane waits by the slot-small code that ended them (0 the lane, 2 a free wide slot, 1 none):", dict(sorted(codes.items())))
print("\nby hour (UTC): wide s, lane s")
for h in sorted(hours):
    print(f"  {h}  {hours[h][0]:8.1f}  {hours[h][1]:7.1f}")
held = Counter()
for line in open(HOLDS, errors="replace"):
    try:
        h = json.loads(line)
    except ValueError:
        continue
    if SINCE <= h.get("t0", "") < UNTIL:
        held[(h.get("slot"), h.get("step"))] += 1
print("\nholds taken (holds.jsonl) by slot and step:", {f"{a}/{b}": n for (a, b), n in sorted(held.items(), key=lambda kv: -kv[1])})
