#!/usr/bin/env python3
# How far the saving of replay.py's first cut rests on a few tasks, and how commits by day part over it (S2264). It prints alone.
#   python3 spread.py <tree, the crate whole> <git dir> <from UTC> <to UTC> <first day of the commits counted>
import collections, os, sys
sys.dont_write_bytecode = True
first = sys.argv[5]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from replay import *
from replay import git, tree, until
ups, hi, lo, lolib = pieces("all that l7r_guard alone uses")
rows = sorted(((sum(s) / 60 - after(s, bool(ed & ups), bool(ed - ups), hi, lo, lolib), sum(s) / 60, len(s), t, sorted(ed)) for ed, s, _, t in runs), reverse=True)
for r in rows:
    print(f"{r[0]:6.1f} spared of {r[1]:5.1f} min, {r[2]:2d} compiles, {r[3]}: {' '.join(r[4])}")
got = sum(r[0] for r in rows)
print(f"in all {got:.1f}; without the largest task {got - rows[0][0]:.1f}, without the two largest {got - rows[0][0] - rows[1][0]:.1f}")
days = collections.defaultdict(collections.Counter)
for part in sh("git", "--git-dir", git, "log", "staging", "develop", "--no-merges", "--since", first, "--until", until,
               "--format=%x01%cs", "--name-only", "--", "rust/guard/run_state/src").split("\x01")[1:]:
    day, *ps = part.split()
    ed = {guard(p) for p in ps}
    days[day]["both" if ed & ups and ed - ups else "upper" if ed & ups else "lower"] += 1
print("commits since", first, dict(sum(days.values(), collections.Counter())))
