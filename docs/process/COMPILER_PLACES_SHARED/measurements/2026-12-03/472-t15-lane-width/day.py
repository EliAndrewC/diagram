"""472 T15 (from 472 T03's day.py, the common git dir an argument): a day's slot lines from the clone's event logs (every feature's, a line written to two logs counted once).
Run: python3 -I day.py <since ISO> <until ISO> [-v]. Prints the slot-wait lines (each with its tree, make, task, sid, whether a
slot-small line of the same tree follows it, whether marked scratch), their sums, and the slot-tell and slot-small counts by code."""
import glob
import json
import sys
from collections import Counter
from datetime import datetime

CLONE = sys.argv[3] if len(sys.argv) > 3 and not sys.argv[3].startswith("-") else "/diagram/.git"
SINCE, UNTIL = sys.argv[1], sys.argv[2]
P = lambda s: datetime.fromisoformat(s.rstrip("Z"))
# the reader's KNOWN_SCRATCH (`where_time/columns.rs`, 451 T426): T355's lint-wait.sh, unmarked scratch holds
KNOWN = [("diagram-backlog-t270", "2026-11-27T01:48:50Z", "2026-11-27T02:01:30Z")]
scratch = lambda w: w.get("scratch") is True or any(
    w.get("clone", "").rsplit("/", 1)[-1] == n and lo <= w["t0"][:19] + "Z" <= hi for n, lo, hi in KNOWN)
rows, seen = [], set()
for f in sorted(glob.glob(f"{CLONE}/l7r-events/*.jsonl")):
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
        r["log"] = f.rsplit("/", 1)[-1]
        rows.append(r)
rows.sort(key=lambda r: r["t0"])
waits = [r for r in rows if r["step"] == "slot-wait"]
smalls = [r for r in rows if r["step"] == "slot-small"]
tells = [r for r in rows if r["step"] == "slot-tell"]
def lane(w):
    # the slot-small line of the same span and tree that follows a lane wait (columns: `rustc/slot.rs` writes it right after)
    return any(s.get("clone") == w.get("clone") and abs((P(s["t0"]) - P(w["t0"])).total_seconds()) < 0.05 for s in smalls)
print(f"window {SINCE} to {UNTIL}")
tot = {"wide": [0, 0.0], "lane": [0, 0.0], "scratch": [0, 0.0]}
for w in waits:
    kind = "scratch" if scratch(w) else ("lane" if lane(w) else "wide")
    tot[kind][0] += 1
    tot[kind][1] += w["d"]
    if "-v" in sys.argv or w["d"] >= 1:
        print(f"  {w['t0']} {w['d']:7.2f}s {kind:7} {w.get('clone','?').rsplit('/',1)[-1]:28} make={w.get('make','-'):15} "
              f"task={w.get('task','-'):6} sid={str(w.get('sid','-'))[:8]} log={w['log']}")
print(f"slot-wait lines {len(waits)}, {sum(w['d'] for w in waits):.1f} s ({sum(w['d'] for w in waits)/60:.2f} min)")
for k, (n, s) in tot.items():
    print(f"  {k}: {n} lines, {s:.1f} s ({s/60:.2f} min)")
print(f"  no task field: {sum(1 for w in waits if not w.get('task'))} lines, {sum(w['d'] for w in waits if not w.get('task')):.1f} s")
print("slot-tell by code:", dict(sorted(Counter(r.get("code") for r in tells).items())))
print("slot-small by code:", dict(sorted(Counter(r.get("code") for r in smalls).items())),
      f"lane wait spans {sum(r['d'] for r in smalls):.2f} s")
