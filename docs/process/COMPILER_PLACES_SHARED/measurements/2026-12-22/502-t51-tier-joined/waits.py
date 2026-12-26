"""The compile places a promotion's test run took, run by run, from the checks' `Phase` lines.

    python3 waits.py <from UTC> <to UTC>          e.g. 2026-12-21T22:00Z 2026-12-22T22:00Z

A run is the `build` lines the tier's tree (`.worktrees/check`, make `check-tier`) wrote between two of the lane log's tier events, cut
too where a crate is built a second time. A `slot-wait` belongs to the build whose span holds it. A build past its family's first in
a run is one a joined call would not have made; its wait is the wait that goes.
"""
import glob
import json
import sys
from datetime import datetime

GIT = "/diagram/.git"


def at(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00")).timestamp()


def family(crate):
    # the workspace directory a crate stands under, as `cover.rs`'s `family` reads it
    return "/".join(crate.split("/")[:2])


def lines(paths, want):
    for path in paths:
        with open(path, errors="replace") as fh:
            for line in fh:
                if want in line:
                    try:
                        yield json.loads(line)
                    except ValueError:
                        pass


lo, hi = at(sys.argv[1]), at(sys.argv[2])
builds, waits = {}, set()
for d in lines(glob.glob(GIT + "/l7r-events/*.jsonl"), "check-tier"):
    if d.get("ev") != "Phase" or not d.get("clone", "").endswith("/check") or not lo <= at(d["t0"]) <= hi:
        continue
    span = (at(d["t0"]), at(d["t1"]))
    if d["step"] == "build":
        builds[span] = (tuple(d.get("crates", [])), d.get("compiled"), d.get("code"))
    elif d["step"] == "slot-wait":
        waits.add(span)
marks = sorted({at(d["utc"]) for d in lines([GIT + "/l7r-lane/lane.jsonl"], '"check') if d.get("event") in ("run", "snapshot")})
runs, seen, last = [], set(), 0.0
for span, (crates, compiled, code) in sorted(builds.items()):
    wait = sum(b - a for a, b in waits if span[0] <= a and b <= span[1] + 0.5)
    if not runs or set(crates) & seen or any(last <= m <= span[0] for m in marks):
        runs.append([])
        seen = set()
    runs[-1].append((span, crates, compiled, wait))
    seen |= set(crates)
    last = span[1]
total = [0, 0, 0.0, 0.0, 0.0]
print("run start (UTC)      builds  compiling  span s  build s  wait s  wait s past a family's first")
for run in runs:
    fams, later = set(), 0.0
    compiling = [b for b in run if b[2] != 0]
    for _, crates, _, wait in compiling:
        fam = family(crates[0]) if crates else ""
        later += wait if fam in fams else 0.0
        fams.add(fam)
    built = sum(b - a for (a, b), *_ in run)
    wait = sum(b[3] for b in run)
    start = datetime.utcfromtimestamp(run[0][0][0]).strftime("%Y-%m-%dT%H:%M:%S")
    print(f"{start}  {len(run):6}  {len(compiling):9}  {run[-1][0][1] - run[0][0][0]:6.0f}  {built:7.0f}  {wait:6.0f}  {later:6.0f}")
    for i, v in enumerate((len(run), len(compiling), built, wait, later)):
        total[i] += v
print(f"{len(runs)} runs: {total[0]} builds, {total[1]} compiling, {total[2]:.0f} s of builds, {total[3]:.0f} s of it waiting, {total[4]:.0f} s past a family's first build")
