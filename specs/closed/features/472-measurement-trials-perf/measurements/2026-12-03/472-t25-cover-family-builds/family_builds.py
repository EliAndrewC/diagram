"""472 T25: the lane's cover step - its family builds, one after another - split into slot wait and compile.

Reads the l7r-events `Phase` lines of the land tree (`diagram-backlog-land`, then `/diagram/.worktrees/land`), make `done`:
  - `cover-build` (t0 after the slot is taken, so its span is the compile, slot wait excluded; `cover.rs` `build()`);
  - `slot-wait` (written by `slot.rs` only for a call that waited; carries no step, so a wait is attributed to the cover build
    whose t0 it ends at: t1 in [t0 - 1.5 s, t0 + 0.05 s], the nearest one).
A cover STEP is a run of cover-build lines of one make whose next t0 falls within 60 s of the previous t1 (`covered_each` builds
its families back to back). Each lane log (`<common>/l7r-lane/attempts/lane-*.log`) prints `cover build of N crate(s) X s`,
X timed from `build()`'s start, so X - span - slot wait = the rest before the compile: the target-lock wait (461 T253), the slot wait and
argument building. Logs are matched to steps by their crate-count sequence, each X >= span - 0.5, their sum within
[wall - 15 s, wall + 5 s] and the nearest mtime within an hour after the step.

Usage: python3 -I 472-t25-family-builds.py <events dir> <attempts dir> [SINCE, a UTC prefix]
"""
import datetime as dt
import glob
import json
import os
import re
import statistics
import sys

events, attempts = sys.argv[1], sys.argv[2]
since = sys.argv[3] if len(sys.argv) > 3 else ""
until = sys.argv[4] if len(sys.argv) > 4 else "9"
five = len(sys.argv) > 5 and sys.argv[5] == "five"
LAND = ("/diagram/.clones/diagram-backlog-land", "/diagram/.worktrees/land")


def ts(u):
    return dt.datetime.fromisoformat(u.replace("Z", "+00:00")).timestamp()


builds, waits, seen = [], [], set()
for path in glob.glob(f"{events}/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"cover-build"' not in line and '"slot-wait"' not in line:
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("ev") != "Phase" or e.get("clone") not in LAND or e.get("make") != "done":
            continue
        key = (e["t0"], e["t1"], e["step"], tuple(e.get("crates", [])))
        if key in seen:
            continue
        seen.add(key)
        rec = (ts(e["t0"]), ts(e["t1"]), e["t0"], e.get("crates", []), e.get("compiled"), e.get("code"))
        (builds if e["step"] == "cover-build" else waits).append(rec)
builds.sort()
waits.sort()

steps, cur = [], []
for b in builds:
    if cur and b[0] - cur[-1][1] > 60:
        steps.append(cur)
        cur = []
    cur.append(b)
if cur:
    steps.append(cur)


def wait_before(t0):
    best = None
    for w in waits:
        if t0 - 1.5 <= w[1] <= t0 + 0.05 and (best is None or abs(w[1] - t0) < abs(best[1] - t0)):
            best = w
    return (best[1] - best[0]) if best else 0.0


logs = []
for path in glob.glob(f"{attempts}/lane-*.log"):
    text = re.sub(r"\x1b\[[0-9;]*m", "", open(path, errors="replace").read())
    seq = [(int(n), float(s)) for n, s in re.findall(r"cover build of (\d+) crate\(s\) ([\d.]+) s", text)]
    tr = re.search(r"cover tests and reports of (\d+) crate\(s\).*? ([\d.]+) s", text)
    if seq:
        logs.append((os.path.getmtime(path), os.path.basename(path), seq, float(tr.group(2)) if tr else None))


def match(step):
    end = step[-1][1]
    best = None
    for mt, name, seq, tr in logs:
        if [n for n, _ in seq] != [len(b[3]) for b in step] or not end - 5 <= mt <= end + 3600:
            continue
        # back to back: the log's builds summed are the step's wall from its first slot wait, less the gaps between builds
        wall = end - (step[0][0] - wait_before(step[0][0]))
        if not wall - 15 <= sum(x for _, x in seq) <= wall + 5:
            continue
        if any(x < (b[1] - b[0]) - 0.5 for (_, x), b in zip(seq, step)):
            continue
        if best is None or mt < best[0]:  # the nearest log written after the step
            best = (mt, name, seq, tr)
    return best


# the five-family steps (a 10+ crate group among them): the task's subject
rows = []
for step in steps:
    if not since <= step[0][2] < until or not any(len(b[3]) >= 10 for b in step) or (five and len(step) != 5):
        continue
    spans = [b[1] - b[0] for b in step]
    slot = [wait_before(b[0]) for b in step]
    lg = match(step)
    logged = [x for _, x in lg[2]] if lg else None
    rows.append((step, spans, slot, lg, logged))

print(f"steps with a 10+ crate family build, land tree, make done, {since or 'the logs begin'} to {until}{', five-family steps only' if five else ''}: {len(rows)}\n")
print("t0 (UTC)            fam  compile  slot-wait  other-pre  log-sum  wall(first t0..last t1)  log")
tot = {"compile": [], "slot": [], "pre": [], "wall": [], "gate": [], "rest": [], "rest_max": [], "fam_wall": []}
per_family = {}
for step, spans, slot, lg, logged in rows:
    pre = [max(0.0, x - s - w) for x, s, w in zip(logged, spans, slot)] if logged else None
    wall = step[-1][1] - (step[0][0] - slot[0])  # from the first build's wait for its slot
    gi = max(range(len(step)), key=lambda i: len(step[i][3]))
    rest = [s for i, s in enumerate(spans) if i != gi]
    print(f"{step[0][2][:19]}  {len(step)}   {sum(spans):7.1f}  {sum(slot):9.1f}  "
          f"{(sum(pre) if pre is not None else float('nan')):9.1f}  {(sum(logged) if logged else float('nan')):7.1f}  "
          f"{wall:8.1f}   {lg[1] if lg else '-'}")
    for b, s in zip(step, spans):
        fam = b[3][0].split("/crates/")[0] if b[3] else "?"
        per_family.setdefault(fam, []).append((s, len(b[3]), b[4]))
    tot["compile"].append(sum(spans))
    tot["slot"].append(sum(slot))
    tot["wall"].append(wall)
    tot["gate"].append(spans[gi])
    tot["rest"].append(sum(rest))
    if pre is not None:
        tot["pre"].append(sum(pre))

n = len(rows)
if n:
    def med(x):
        return statistics.median(x) if x else float("nan")
    print(f"\nmedian a step: compile {med(tot['compile']):.1f} s, slot wait {med(tot['slot']):.1f} s, "
          f"other pre-compile (log matched, {len(tot['pre'])}) {med(tot['pre']):.1f} s, wall {med(tot['wall']):.1f} s")
    print(f"summed over {n} steps: compile {sum(tot['compile']):.1f} s, slot wait {sum(tot['slot']):.1f} s "
          f"({100 * sum(tot['slot']) / (sum(tot['slot']) + sum(tot['compile'])):.1f}% of wait+compile), "
          f"other pre-compile {sum(tot['pre']):.1f} s over the {len(tot['pre'])} log-matched, wall {sum(tot['wall']):.1f} s")
    print(f"the 10+ crate family's compile: median {med(tot['gate']):.1f} s; the other families' compiles summed: median "
          f"{med(tot['rest']):.1f} s")
    side = [max(g, r) for g, r in zip(tot["gate"], tot["rest"])]
    print(f"SIDE BY SIDE IN TWO WIDE SLOTS (no contention): max(big, sum of rest) median {med(side):.1f} s against "
          f"sequential {med(tot['compile']):.1f} s; summed {sum(side):.1f} against {sum(tot['compile']):.1f} s "
          f"(saves {sum(tot['compile']) - sum(side):.1f} s over {n} steps, {(sum(tot['compile']) - sum(side)) / n:.1f} s a step)")
    print("\nper family: builds, compile median / p90 / max, crates, compiled median")
    for fam, xs in sorted(per_family.items()):
        s = sorted(x[0] for x in xs)
        p90 = s[min(len(s) - 1, int(0.9 * len(s)))]
        print(f"  {fam:28s} {len(xs):3d}  {med(s):6.1f} / {p90:6.1f} / {s[-1]:6.1f} s   crates {med([x[1] for x in xs]):.0f}"
              f"  compiled {med([x[2] for x in xs if x[2] is not None]):.0f}")
