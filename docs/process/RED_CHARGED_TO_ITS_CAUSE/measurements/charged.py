"""Changes thrown out for a red, and those whose repair ended with nothing to build, by the UTC day. Usage: charged.py <common git dir> <since> <until>."""
import collections
import json
import sys

git, since, until = sys.argv[1:]


def rows(path):
    with open(path, encoding="utf-8") as f:
        for line in f:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if isinstance(row, dict):
                yield row


lane = [r for r in rows(git + "/l7r-lane/lane.jsonl") if since <= r.get("utc", "") < until]
moots = {r["repair_of"]: r.get("moot") or "" for r in rows(git + "/builder-pool.log") if r.get("event") == "moot" and r.get("repair_of")}
RED = {"red", "revert", "inferred", "unplaced", "develop"}
days = collections.defaultdict(collections.Counter)
listed = []
for r in lane:
    day, event = r["utc"][:10], r.get("event")
    if event == "eject" and r.get("why") in RED:
        tier = "promotion" if str(r.get("batch", "")).startswith("check-") else "validation"
        days[day][tier] += 1
        if r.get("repair") in moots:
            days[day]["nothing to build"] += 1
            listed.append((r["utc"], r["batch"], r["change"][:10], r["repair"], " ".join(moots[r["repair"]].split())[:160]))
    if event == "probe" and r.get("code"):
        days[day]["develop red itself"] += 1
    if event == "recheck" and r.get("code") == 0:
        days[day]["mended on staging"] += 1
    if event == "run" and r.get("another"):
        days[day]["prefix cured later"] += 1
    if event == "eject-asked":
        days[day]["asked by hand"] += 1
COLUMNS = ["promotion", "validation", "nothing to build", "develop red itself", "mended on staging", "prefix cured later", "asked by hand"]
print("day", *COLUMNS, sep="\t")
for day in sorted(days):
    print(day, *(days[day][c] for c in COLUMNS), sep="\t")
print("all", *(sum(d[c] for d in days.values()) for c in COLUMNS), sep="\t")
print()
for row in listed:
    print(*row, sep="\t")
