"""Read-only: the `check --dependents` step of each builder's check, sized from the Phase lines.

steps.py <git common dir> <from> <to>: a step is a run of `check` lines of one clone with no other step of the check between
them; its wall, the waits for a token inside it, cargo's own seconds and what lies between the crates."""
import collections
import datetime
import glob
import json
import sys

common, start, end = sys.argv[1:4]
OTHERS = ("test", "build", "cover-build", "cover-run", "lint", "format")


def at(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


rows = {}
for path in glob.glob(common + "/l7r-events/*.jsonl") + glob.glob(common + "/worktrees/*/l7r-events/*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            if '"Phase"' not in line or '"rust"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("src") == "rust" and row.get("make") == "builder-checks" and start <= row.get("t0", "") <= end:
                rows[(row["clone"], row["t0"], row["t1"], row["step"], tuple(row.get("crates") or []))] = row
trees = collections.defaultdict(list)
for (clone, *_), row in rows.items():
    trees[clone].append((at(row["t0"]), at(row["t1"]), row["step"], row))
steps = []
for clone, got in trees.items():
    got.sort(key=lambda r: (r[0], r[1]))
    others = [r for r in got if r[2] in OTHERS]
    groups = []
    for c in (r for r in got if r[2] == "check"):
        last = groups[-1][-1][1] if groups else None
        if groups and c[0] - last < 120 and not any(last <= o[0] < c[0] for o in others):
            groups[-1].append(c)
        else:
            groups.append([c])
    for g in groups:
        inside = [r[1] - r[0] for r in got if r[2] == "slot-wait"
                  and any(r[0] >= c[0] - 0.05 and r[1] <= c[1] + 0.05 for c in g)]
        # a joined call's wait (since 497 T76) ends just ahead of its line, which names every crate it compiled
        ahead = [r for r in got if r[2] == "slot-wait"
                 and any(len(c[3]["crates"]) > 1 and r[0] < c[0] - 0.05 and -0.05 <= c[0] - r[1] < 1 for c in g)]
        waits = inside + [r[1] - r[0] for r in ahead]
        wall = g[-1][1] - min([g[0][0]] + [r[0] for r in ahead])
        spans = sum(c[1] - c[0] for c in g) + sum(r[1] - r[0] for r in ahead)
        steps.append(dict(clone=clone.rsplit("/", 1)[-1], t0=g[0][3]["t0"], n=len({k for c in g for k in c[3]["crates"]}), wall=wall, wait=sum(waits),
                          waits=sum(w > 0.5 for w in waits), run=spans - sum(waits), between=wall - spans,
                          units=sum(c[3].get("compiled") or 0 for c in g), red=sum(c[3]["code"] != 0 for c in g),
                          task=g[0][3].get("task")))


def total(name, some):
    s = {k: sum(x[k] for x in some) for k in ("n", "wall", "wait", "waits", "run", "between", "units")}
    print("%-15s steps %3d crates %4d wall %6.0f s  waiting %5.0f (%d over 0.5 s)  cargo %6.0f  between %4.0f  units %d" % (
        name, len(some), s["n"], s["wall"], s["wait"], s["waits"], s["run"], s["between"], s["units"]))


total("all", steps)
for lo, hi in ((1, 1), (2, 4), (5, 9), (10, 19), (20, 99)):
    total("%d to %d crates" % (lo, hi), [s for s in steps if lo <= s["n"] <= hi])
wall = sorted(s["wall"] for s in steps)
if wall:
    print("step wall median %.0f s, p90 %.0f, max %.0f" % (wall[len(wall) // 2], wall[int(len(wall) * .9)], wall[-1]))
for s in sorted(steps, key=lambda s: -s["wall"])[:10]:
    print("  %(clone)s %(task)s %(t0)s n %(n)d wall %(wall).0f wait %(wait).0f cargo %(run).0f between %(between).0f units %(units)d red %(red)d" % s)
for step in ("build", "test", "check", "lint", "format", "slot-wait"):
    print("%-9s lines' seconds, all builder-checks: %.0f" % (step, sum(r[1] - r[0] for t in trees.values() for r in t if r[2] == step)))
