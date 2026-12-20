"""Read-only: each `check` line's wait by the lane its telling gave, and the replay of one wait a family: lanes.py <git common dir> <from> <to>."""
import collections
import datetime
import glob
import json
import statistics
import sys

common, start, end = sys.argv[1:4]


def at(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


trees = collections.defaultdict(dict)
for path in glob.glob(common + "/l7r-events/*.jsonl") + glob.glob(common + "/worktrees/*/l7r-events/*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            if '"Phase"' in line and '"builder-checks"' in line:
                try:
                    r = json.loads(line)
                except ValueError:
                    continue
                if r.get("src") == "rust" and start <= r["t0"] <= end:
                    trees[r["clone"]][(r["t0"], r["t1"], r["step"], str(r.get("crates")))] = r
told = {0: "alone (short lane)", 1: "wide (common)", 2: "nothing to compile"}
by = collections.defaultdict(list)
steps = []
for got in trees.values():
    got = sorted(got.values(), key=lambda r: (r["t0"], r["t1"]))
    tell, last, waits, group = None, None, [], None
    for r in got:
        a, b = at(r["t0"]), at(r["t1"])
        if r["step"] == "slot-tell":
            tell = r
        elif r["step"] == "slot-wait":
            waits.append((a, b))
        elif r["step"] in ("build", "test", "format"):
            group = None
        elif r["step"] == "check":
            lane = told.get(tell["code"]) if tell and tell["crates"] == r["crates"] else "untold"
            # the wait's line ends inside the check's span, but sorts after it
            inside = sum(at(w["t1"]) - at(w["t0"]) for w in got if w["step"] == "slot-wait" and at(w["t0"]) >= a - .05 and at(w["t1"]) <= b + .05)
            by[lane].append((inside, b - a - inside, r.get("compiled")))
            family = "/".join(r["crates"][0].split("/")[:2])
            if group is None or a - last > 120:
                group = {}
                steps.append(group)
            group.setdefault(family, []).append((lane, inside))
            last = b
for lane, got in by.items():
    waits = [w for w, *_ in got]
    print("%-20s lines %4d  wait sum %6.0f mean %5.1f median %5.1f  cargo sum %6.0f median %.2f" % (
        lane, len(got), sum(waits), statistics.mean(waits), statistics.median(waits), sum(c for _, c, _ in got), statistics.median(c for _, c, _ in got)))
fresh = [c for got in by.values() for w, c, n in got if n == 0]
print("compiled 0: %d lines, cargo sum %.0f, median %.2f s" % (len(fresh), sum(fresh), statistics.median(fresh or [0])))
wide = statistics.mean(w for w, *_ in by["wide (common)"])
now = one = most = 0.0
families = 0
for group in steps:
    for got in group.values():
        owed = [w for lane, w in got if lane != told[2]]
        now += sum(w for _, w in got)
        if len(owed) < 2:
            one += sum(owed)
            most += sum(owed)
        else:
            families += 1
            one += wide
            most += max(owed)
print("waits now %.0f s; a family's one wait at the common tokens' mean %.0f s, at its own longest wait %.0f s; joined families %d" % (now, one, most, families))
