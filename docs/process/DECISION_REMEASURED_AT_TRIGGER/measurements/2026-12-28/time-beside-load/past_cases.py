"""How many false misses the rule would have caught, and how many real slowdowns it would have excused (S2292, question 7).

Usage: python3 -I past_cases.py <load.tsv, as past_looks.py reads it> <l7r-events directory>
The cases do not come from the rule: three steps nobody changed, each clock hour of 20 runs or more held against the hour before it, with a line
at 1.5 times that hour's median. A miss there is false, whatever made it. A sound miss is the same hour with a slowdown of 3 (and of 2) planted.
The two limits were chosen on the days from 2026-12-26, on which the 12 was fitted too (steps.py), and then tried once on the days before.
"""
import bisect, collections, datetime, functools, glob, json, statistics, sys

DOUBLES, TRUSTED, LINE, FEWEST = 12.0, 2.24, 1.5, 20
STEPS = ("check:md-size", "check:spec-lint", "check:comment-form")
ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
rows = [l.split("\t") for l in open(sys.argv[1])]
at = [ts(r[0]) for r in rows]


@functools.cache
def cpu(hour):
    part = rows[bisect.bisect_left(at, hour * 3600):bisect.bisect_left(at, (hour + 1) * 3600)]
    return statistics.mean(float(r[1]) for r in part) if part else None


runs = collections.defaultdict(list)
for path in glob.glob(sys.argv[2] + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l:
            continue
        try:
            v = json.loads(l)
        except ValueError:
            continue
        if v.get("step") in STEPS and v.get("make") == "builder-checks" and not v.get("code"):
            a = ts(v["t0"])
            runs[v["step"], int(a // 3600)].append(ts(v["t1"]) - a)

split = int(ts("2026-12-26T00:00:00Z") // 3600)
pairs = {False: [], True: []}
for (step, h), now in sorted(runs.items()):
    before = runs.get((step, h - 1), [])
    if min(len(now), len(before)) < FEWEST or None in (cpu(h - 1), cpu(h)):
        continue
    times = (1 + cpu(h) / DOUBLES) / (1 + cpu(h - 1) / DOUBLES)
    pairs[h >= split].append((statistics.median(now) / statistics.median(before), times))


def said(mine, moves, differs):
    out = []
    for name, by in (("false", 1), ("real x3", 3), ("real x2", 2)):
        missed = [(x * by, t) for x, t in mine if x * by > LINE]
        n = sum(t >= moves and (x / t <= LINE * differs or t > TRUSTED) for x, t in missed)
        out.append(f"{name} misses {len(missed)}, excused {n}")
    return "; ".join(out)


print(f"chosen by the days from 2026-12-26, {len(pairs[True])} pairs of hours:")
for moves in (1.1, 1.15, 1.25):
    for differs in (1.25, 1.5, 1.75, 2.0):
        print(f"  moved from {moves}, scatter {differs}: {said(pairs[True], moves, differs)}")
print(f"tried on the days before, {len(pairs[False])} pairs of hours:")
for moves in (1.1, 1.25):
    print(f"  moved from {moves}, scatter 1.25: {said(pairs[False], moves, 1.25)}")
