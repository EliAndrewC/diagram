# Splits the build, check and test lines of `make builder-checks` into the crates a builder named and the crates built on them.
# Usage: python3 -I split.py <from> <to>   (UTC, e.g. 2026-12-22T14:45 2026-12-23T14:45)
#
# A run opens at its `format` lines, which name the CRATE= crates; a later line sharing none of them is a dependent's.
import collections
import datetime
import glob
import json
import sys

start, end = sys.argv[1:3]


def at(stamp):
    return datetime.datetime.fromisoformat(stamp.replace("Z", "+00:00")).timestamp()


trees = collections.defaultdict(list)
for path in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            if '"Phase"' not in line or '"builder-checks"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("make") == "builder-checks" and "t1" in row and start <= row["t"] < end:
                trees[row["clone"]].append(row)

table = collections.defaultdict(lambda: [0, 0.0, 0.0, 0, 0])
reds = collections.defaultdict(set)
for rows in trees.values():
    rows.sort(key=lambda r: r["t0"])
    waits = [(at(r["t0"]), at(r["t1"])) for r in rows if r["step"] == "slot-wait"]
    named, closed = set(), True
    for row in rows:
        if row["step"] == "format":
            if closed:
                named, closed = set(), False
            named |= set(row["crates"])
            continue
        closed = True
        if row["step"] not in ("build", "check", "test"):
            continue
        who = "named" if set(row["crates"]) & named else "dependent"
        a, b = at(row["t0"]), at(row["t1"])
        waited, upto = 0.0, 0.0
        for x, y in sorted((max(a, x), min(b, y)) for x, y in waits if max(a, x) < min(b, y)):
            waited += max(0.0, y - max(x, upto))
            upto = max(upto, y)
        cell = table[row["step"], who]
        cell[0] += 1
        cell[1] += b - a
        cell[2] += b - a - waited
        cell[3] += row.get("compiled") or 0
        cell[4] += bool(row["code"])
        if row["step"] == "test" and row["code"] and who == "dependent":
            reds[row["crates"][0]].add((path, row["clone"], row.get("task")))

print("step whose lines minutes minutes-less-waits crates-compiled red")
for (step, who), (n, wall, net, compiled, red) in sorted(table.items()):
    print(step, who, n, round(wall / 60), round(net / 60), compiled, red)
print("\na dependent's red tests, by crate: the tasks that met them")
for crate, tasks in sorted(reds.items(), key=lambda kv: -len(kv[1])):
    print(len(tasks), crate)
