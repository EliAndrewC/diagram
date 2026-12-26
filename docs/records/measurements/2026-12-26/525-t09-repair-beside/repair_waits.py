#!/usr/bin/env python3
"""How long promotion stood from filing a repair to writing its owed line (525 T09).

Run: python3 -I repair_waits.py [<since> [<until>]]   (read-only; reads the lane's log and the repairs' of /diagram/.git)
"""
import datetime, json, statistics, sys

LANE = "/diagram/.git/l7r-lane/"
since, until = (sys.argv[1:] + ["2026-12-21T23", "2026-12-26T12"][len(sys.argv) - 1:])[:2]


def rows(name):
    return [json.loads(l) for l in open(LANE + name) if l.strip()]


def sec(utc):
    return datetime.datetime.fromisoformat(utc.replace("Z", "+00:00")).timestamp()


filed = {}
for r in rows("repairs.jsonl"):
    if r.get("repair"):
        filed.setdefault(r["repair"], r["utc"])
lane = rows("lane.jsonl")
# a repair whose red tests were first run on staging's tip waited on that check, which stays in the step: its run is taken off
ran = {r["repair"]: r["minutes"] * 60 for r in reversed(lane) if r["event"] == "recheck" and r.get("repair")}
first = {}
for r in lane:
    own = r["event"] == "owed" and r.get("tier") == "check" and r.get("repair") in filed
    # a repair of the shared tools is filed by a thread, not by promotion's step
    if own and since < r["utc"] < until and not str(r.get("id")).startswith("tools"):
        first.setdefault(r["repair"], (max(0, sec(r["utc"]) - sec(filed[r["repair"]]) - ran.get(r["repair"], 0)), r["id"]))
waits = sorted(first.values(), reverse=True)
s = [w for w, _ in waits]
print(f"{len(s)} repairs, {sum(s) / 60:.1f} min, median {statistics.median(s):.0f} s, longest {[(round(w), i) for w, i in waits[:4]]}; {sum(1 for r in first if r in ran)} with a check taken off")
