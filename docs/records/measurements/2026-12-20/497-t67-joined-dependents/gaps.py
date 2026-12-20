"""Read-only: for one tree's builder-checks test step, how its wall splits: building, waiting for a slot or token, testing, and neither."""
import datetime
import glob
import json
import sys

common, start, end, tree = sys.argv[1:5]


def at(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


rows = []
for path in glob.glob(common + "/l7r-events/*.jsonl") + glob.glob(common + "/worktrees/*/l7r-events/*.jsonl"):
    with open(path, errors="replace") as lines:
        for line in lines:
            if '"Phase"' not in line or tree + '"' not in line:
                continue
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("make") == "builder-checks" and start <= row.get("t0", "") <= end:
                rows.append((at(row["t0"]), at(row["t1"]), row["step"], (row.get("crates") or [""])[0]))
rows = sorted(set(rows))


def union(steps):
    total, edge = 0.0, 0.0
    for a, b, step, _ in rows:
        if step in steps:
            total += max(0.0, b - max(a, edge))
            edge = max(edge, b)
    return total


wall = max(r[1] for r in rows) - rows[0][0]
busy = union(("build", "test", "slot-tell"))
print("wall %.0f  build (waits inside) %.0f  of it waiting %.0f  test %.0f  neither %.0f" % (
    wall, union(("build",)), union(("slot-wait",)), union(("test",)), wall - busy))
before, after, edge, last = [], [], rows[0][0], None
for a, b, step, crate in rows:
    if step not in ("build", "test", "slot-tell"):
        continue
    if a - edge > 0.05:
        (before if step == "slot-tell" else after).append((a - edge, step, crate))
    edge = max(edge, b)
print("gap ahead of a crate's telling: %d, %.0f s; elsewhere: %d, %.0f s" % (
    len(before), sum(g[0] for g in before), len(after), sum(g[0] for g in after)))
for gap in sorted(before + after, reverse=True)[:8]:
    print("  %.1f s before %s %s" % gap)
