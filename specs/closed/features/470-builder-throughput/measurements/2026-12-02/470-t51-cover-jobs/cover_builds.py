"""470 T51: the workspace coverage build's wall time, before and after 470 T48's -j 10.

A WORKSPACE coverage build is a `Phase` line of the event logs with step `cover-build`, 10 or more crates and 20 or more
compiled (T51's definition); its wall time is t1 - t0 (the build slot is taken before t0, so a slot wait is not in it). A line
repeated across logs is counted once (t0, clone, crates). The baseline is every such line to 2026-12-02T10:19Z (cargo's default
-j 22); the after window opens at CUT.

Usage: python3 -I cover_builds.py <events dir> <CUT, a UTC prefix>
"""
import datetime as dt
import glob
import json
import statistics
import sys

events, cut = sys.argv[1], sys.argv[2]


def ts(u):
    return dt.datetime.fromisoformat(u.replace("Z", "+00:00"))


rows, seen = [], set()
for path in glob.glob(f"{events}/*.jsonl"):
    for line in open(path):
        if '"cover-build"' not in line:
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("ev") != "Phase" or e.get("step") != "cover-build":
            continue
        key = (e["t0"], e.get("clone"), tuple(e.get("crates", [])))
        if key in seen:
            continue
        seen.add(key)
        if len(e.get("crates", [])) >= 10 and e.get("compiled", 0) >= 20:
            rows.append((e["t0"], (ts(e["t1"]) - ts(e["t0"])).total_seconds(), e.get("clone", "").split("/")[-1]))
rows.sort()


def say(label, xs):
    d = [r[1] for r in xs]
    print(f"{label}: {len(d)} builds, median {statistics.median(d):.1f} s, range {min(d):.1f}-{max(d):.1f} s")


before = [r for r in rows if r[0] < "2026-12-02T10:19"]
say("-j 22, to 2026-12-02T10:19Z, every tree", before)
say("-j 22, to 2026-12-02T10:19Z, the lane gate (diagram-backlog-land)", [r for r in before if r[2] == "diagram-backlog-land"])
after = [r for r in rows if r[0] >= cut]
say(f"-j 10, from {cut}", after)
for r in after:
    print(f"  {r[0]}  {r[1]:7.1f} s  {r[2]}")
