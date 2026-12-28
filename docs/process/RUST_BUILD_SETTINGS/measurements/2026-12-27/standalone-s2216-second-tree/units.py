# What the builds of one tree compiled, from its event lines: `python3 units.py <glob of event files> <the tree's path>`.
import collections
import datetime
import glob
import json
import sys


def at(stamp):
    return datetime.datetime.fromisoformat(stamp.replace("Z", "+00:00")).timestamp()


units, secs, wall, asked = (collections.Counter() for _ in range(4))
for file in glob.glob(sys.argv[1]):
    for line in open(file):
        if '"Phase"' not in line or f'"{sys.argv[2]}"' not in line:
            continue
        row = json.loads(line)
        if row["step"] == "shared-build":
            asked.update(hits=row["hits"], misses=row["misses"])
        if row["step"] != "build":
            continue
        kinds = ["library" if u["kind"].startswith("lib") else "test or program" for u in row.get("units", [])]
        for unit, kind in zip(row.get("units", []), kinds):
            kind += " served" if unit.get("served") else ""
            units[kind] += 1
            secs[kind] += unit["secs"]
        wall["with a library" if "library" in kinds else "without"] += at(row["t1"]) - at(row["t0"])
for name, count in [("units", units), ("compile s", secs), ("wall s of builds", wall), ("cache", asked)]:
    print(name, {k: round(v) for k, v in count.items()})
