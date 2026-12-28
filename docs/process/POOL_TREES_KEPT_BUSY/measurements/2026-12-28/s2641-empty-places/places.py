# HOW MANY RUST BUILDERS WERE AT WORK, AND HOW LONG A FREED PLACE STOOD EMPTY (S2641): `python3 places.py <from> <to>`, ISO UTC, run in
# any tree of the clone. A builder starts at the time in its output file's name (a line's `utc` is when its sweep began) and leaves its
# place at its tree's `done`, `builder-ended` or `hand-release` line in the pool's log. Paired by tree, never by task: a task briefed again
# has its new start logged ahead of its last end, and a tally by task drops it as ended.
import json
import re
import subprocess
import sys
from datetime import datetime
from pathlib import Path
from statistics import median

COMMON = Path(subprocess.check_output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip())


def secs(t):
    return datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp()


def lines(path):
    with open(path, errors="replace") as log:
        for text in log:
            try:
                yield json.loads(text)
            except ValueError:
                continue


low, high = secs(sys.argv[1]), secs(sys.argv[2])
events = []
for line in lines(COMMON / "l7r-lane/lane.jsonl"):
    if line.get("move") == "run-dispatch" and "/light" not in line["builder"]:
        day, h, m, s = re.search(r"-(\d{4}-\d\d-\d\d)T(\d\d)(\d\d)(\d\d)Z", line["agent_log"]).groups()
        events.append((secs(f"{day}T{h}:{m}:{s}Z"), 1, line["builder"]))
for line in lines(COMMON / "builder-pool.log"):
    if line.get("event") in ("done", "builder-ended", "hand-release") and "/light" not in line.get("tree", ""):
        events.append((secs(line["utc"]), 0, line["tree"]))
events.sort()
work, spent, freed, waits, last = set(), {}, [], [], low
for at, starts, tree in events:
    if at > high:
        break
    if at > low:
        spent[len(work)] = spent.get(len(work), 0) + at - max(last, low)
        last = at
    if starts:
        work.add(tree)
        # the count comes back to where it stood before the last end not made good
        if freed:
            since = freed.pop()
            if since > low:
                waits.append(at - since)
    elif tree in work:
        work.remove(tree)
        freed.append(at)
spent[len(work)] = spent.get(len(work), 0) + high - max(last, low)
total = sum(spent.values())
for n in sorted(spent):
    print(f"{n} at work: {spent[n] / total:.0%}")
waits.sort()
if waits:
    print(f"{len(waits)} places filled again: median {median(waits):.0f} s, 90% within {waits[int(len(waits) * 0.9)]:.0f} s")
