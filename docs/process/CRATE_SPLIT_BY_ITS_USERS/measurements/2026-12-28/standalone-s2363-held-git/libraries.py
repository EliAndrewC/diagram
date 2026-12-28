#!/usr/bin/env python3
# The three figures of the cut of the tests' git in memory out from under the libraries (S2363), from the logs alone.
#   python3 libraries.py <git dir> <from UTC> <to UTC>
# works: libraries a builder's build compiled because l7r_held_git had changed, as cargo gave the reason; 0 once no library names it.
#   It reads no manifest, so a library that names the crate again shows.
# unbroken: kept red runs of tests, any tree's, that stopped on a program holding no git in memory (l7r_git_seam's MISSING).
# used: builders' builds that compiled l7r_held_git itself, for a file of its own.
import glob, json, os, sys
from datetime import datetime, timezone
git, since, until = sys.argv[1:4]
works = secs = used = 0
seen = set()
for path in glob.glob(git + "/l7r-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"units"' not in line or '"step":"build"' not in line or "l7r_held_git" not in line or line in seen:
            continue
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if not since <= e.get("t0", "") < until or "/.worktrees/b" not in (e.get("clone") or ""):
            continue
        seen.add(line)
        units = [u for u in e["units"] if not u.get("served")]
        for u in units:
            if u.get("why") == "dep l7r_held_git" and not u["kind"].startswith("test"):
                works += 1
                secs += u.get("secs") or 0.0
        used += any(u["crate"] == "l7r_held_git" and not u.get("why", "").startswith("dep ") for u in units)
at = lambda x: datetime.fromisoformat(x).replace(tzinfo=timezone.utc).timestamp()
red = 0
for path in glob.glob(git + "/l7r-events/rust-failed/*.txt"):
    if at(since) <= os.path.getmtime(path) < at(until):
        red += "this test program holds no git in memory" in open(path, errors="replace").read()
print(f"{since} to {until}: works {works} ({secs:.0f} s); unbroken {red}; used {used}")
