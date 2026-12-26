"""Read-only: every make builder-checks run's dependents' test step (the rows after its last dependents' compile, `check`) in a
window, with five or more crates in it; for each, its wall and how it splits as gaps.py splits one."""
import datetime
import glob
import json
import sys
from collections import defaultdict

common, start, end = sys.argv[1:4]
least = int(sys.argv[4]) if len(sys.argv) > 4 else 5
STEPS = ("build", "test", "slot-tell", "slot-wait", "slot-small", "check", "format", "link-heal")


def at(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


rows = set()
for path in glob.glob(common + "/l7r-events/*.jsonl") + glob.glob(common + "/worktrees/*/l7r-events/*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            if '"Phase"' not in line or '"builder-checks"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("make") == "builder-checks" and row.get("step") in STEPS and start <= row.get("t0", "") <= end:
                rows.add((row.get("clone", ""), row.get("sid", ""), at(row["t0"]), at(row["t1"]), row["step"],
                          tuple(row.get("crates") or ()), row.get("t0"), row.get("task", "")))

runs = defaultdict(list)
for r in rows:
    runs[(r[0], r[1])].append(r)


def split(seq):
    """A run of make builder-checks opens with its format step; cut a session's rows there."""
    seq.sort(key=lambda r: (r[2], r[3]))
    out, cur = [], []
    for r in seq:
        if r[4] == "format" and cur and any(c[4] != "format" for c in cur):
            out.append(cur)
            cur = []
        cur.append(r)
    if cur:
        out.append(cur)
    return out


def union(rs, steps):
    total, edge = 0.0, 0.0
    for r in rs:
        if r[4] in steps:
            total += max(0.0, r[3] - max(r[2], edge))
            edge = max(edge, r[3])
    return total


found = []
for key, seq in runs.items():
    for run in split(seq):
        checks = [r for r in run if r[4] == "check"]
        if not checks:
            continue
        edge = max(r[3] for r in checks)
        step = sorted((r for r in run if r[2] >= edge - 0.001 and r[4] in ("build", "test", "slot-tell", "slot-wait", "slot-small")),
                      key=lambda r: (r[2], r[3]))
        crates = {c for r in step for c in r[5]}
        if len(crates) < least or not any(r[4] == "test" for r in step):
            continue
        joined = sum(1 for r in step if r[4] == "build" and len(r[5]) > 1)
        wall = max(r[3] for r in step) - edge
        busy = union(step, ("build", "test", "slot-tell"))
        found.append((step[0][6], key[0].rsplit("/", 1)[-1], step[0][7], len(crates), wall, union(step, ("build",)),
                      union(step, ("slot-wait", "slot-small")), union(step, ("test",)), wall - busy, joined))

found.sort()
print("from\ttree\ttask\tcrates\twall_s\tbuild_s\twait_s\ttest_s\tneither_s\tjoined_builds")
for f in found:
    print("%s\t%s\t%s\t%d\t%.0f\t%.0f\t%.0f\t%.0f\t%.0f\t%d" % f)
n = len(found)
if n:
    tot = [sum(f[i] for f in found) for i in range(3, 10)]
    print("steps %d  crates %d  wall %.0f  build %.0f  waiting %.0f  test %.0f  neither %.0f  joined builds %d" % (n, *tot))
    print("per crate: wall %.1f s  build %.1f  waiting %.1f  test %.1f  neither %.1f" % tuple(t / tot[0] for t in tot[1:6]))
