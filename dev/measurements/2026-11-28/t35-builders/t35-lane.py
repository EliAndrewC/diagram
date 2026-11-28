#!/usr/bin/env python3
"""461 T35: the lane's queue wait - from a hand-in (the pool log's done line, handed_in, its commit) to the first batch that took
that commit, and to the batch's landed line where it landed there. A change ejected and handed in again is a new commit, a new row.
    python3 t35-lane.py [<git dir>] [<until ISO>] > lane.txt"""
import datetime as D, json, statistics as st, sys
GIT = sys.argv[1] if len(sys.argv) > 1 else "/diagram/.clones/diagram-backlog/.git"
UNTIL = sys.argv[2] if len(sys.argv) > 2 else "2026-11-28T20:19:10Z"
ts = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
T101 = ts("2026-11-28T19:27:00Z")
dones = {}
for l in open(GIT + "/builder-pool.log"):
    e = json.loads(l)
    if e.get("event") == "done" and e.get("handed_in") and e["utc"] < UNTIL:
        dones[e["commit"]] = (ts(e["utc"]), e["detail"])
first, landed, batches = {}, {}, []
for l in open(GIT + "/l7r-lane/lane.jsonl"):
    e = json.loads(l)
    if e["utc"] >= UNTIL:
        continue
    if e["event"] == "batch":
        batches.append((ts(e["utc"]), len(e["changes"])))
        for c in e["changes"]:
            first.setdefault(c, ts(e["utc"]))
    elif e["event"] == "landed":
        for c in e.get("landed", []):
            landed.setdefault(c, ts(e["utc"]))
q = lambda v, p: sorted(v)[min(len(v) - 1, int(p * len(v)))]
def dist(v):
    return f"n {len(v)}, median {st.median(v):.1f}, 25th-75th {q(v, .25):.1f}-{q(v, .75):.1f}, 90th {q(v, .9):.1f}, largest {max(v):.1f}, sum {sum(v):.1f} min" if v else "none"
for name, a, b in (("the lane running, before T101 (2026-11-28T02:07Z, its first batch, to 19:27Z)", ts("2026-11-28T02:07:00Z"), T101), ("since T101 (19:27Z)", T101, 9e12)):
    d = {c: v for c, v in dones.items() if a <= v[0] < b}
    wait = [(first[c] - t) / 60 for c, (t, _) in d.items() if c in first]
    land = [(landed[c] - t) / 60 for c, (t, _) in d.items() if c in landed]
    print(f"{name}: hand-ins {len(d)}; taken into a batch {len(wait)}; landed as handed in {len(land)}; in no batch by {UNTIL}: {len(d) - len(wait)}")
    print(f"  hand-in to its first batch's start (the queue wait): {dist(wait)}")
    print(f"  hand-in to landed, where that commit landed: {dist(land)}")
    bs = [n for t, n in batches if a <= t < b]
    print(f"  batches formed: {len(bs)}, changes a batch: {dist(bs).replace(' min', '')}")
print("a hand-in blocks no builder while it waits: its tree is released at the done line. These minutes are the landing tier's.")
