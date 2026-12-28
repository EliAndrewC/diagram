#!/usr/bin/env python3
# Libraries compiled in test builds though nothing in the build stands on them (S2213): cargo made them for doctests, of which there are none.
#   python3 needless.py <git dir> <tree> <from UTC> <to UTC>
# A build's asked crates are its line's `crates`; a library is needless where its crate was asked, has no program of its own (main.rs,
# bin/, tests/) and no other asked crate stands on it, however far down (dev-dependencies too), by the tree's manifests.
import collections, glob, json, os, re, sys, tomllib
git, tree, since, until = sys.argv[1:5]
name, deps, prog = {}, {}, {}
for path in glob.glob(tree + "/rust/**/Cargo.toml", recursive=True):
    t = tomllib.load(open(path, "rb")); d = os.path.dirname(path)
    if "package" not in t: continue
    r = os.path.relpath(d, tree); name[r] = t["package"]["name"].replace("-", "_")
    prog[r] = any(os.path.exists(d + x) for x in ("/src/main.rs", "/src/bin", "/tests"))
    deps[r] = {os.path.relpath(os.path.normpath(os.path.join(d, v["path"])), tree)
               for k in ("dependencies", "dev-dependencies") for v in t.get(k, {}).values() if isinstance(v, dict) and "path" in v}
def below(r, seen=None):
    seen = set() if seen is None else seen
    for x in deps.get(r, ()):
        if x not in seen: seen.add(x); below(x, seen)
    return seen
under = {r: below(r) for r in name}
tot = collections.defaultdict(lambda: [0, 0.0, 0, 0.0, set(), 0.0])
for path in glob.glob(git + "/l7r-events/*.jsonl"):
    for line in open(path, errors="replace"):
        if '"units"' not in line or '"step":"build"' not in line: continue
        try: e = json.loads(line)
        except ValueError: continue
        if not since <= e["t0"] <= until: continue
        who = "promotion" if e.get("clone", "").endswith("/check") else "builders" if "/.worktrees/b" in e.get("clone", "") else None
        if not who or not any(u["kind"].startswith("test") for u in e["units"]): continue
        asked = [c for c in e["crates"] if c in name]
        row = tot[who]
        for u in e["units"]:
            s = u.get("secs", 0.0); row[2] += 1; row[3] += s
            c = [c for c in asked if name[c] == u["crate"].replace("-", "_")]
            if not c or not u["kind"].startswith("lib") or u.get("made") is False: continue
            c = c[0]
            if prog[c] or any(c in under[x] for x in asked if x != c): continue
            row[0] += 1; row[1] += s; row[4].add((os.path.basename(path), e.get("task")))
for who, (n, s, units, secs, tasks, _) in tot.items():
    print(f"{who}: {n} needless libraries, {s / 60:.1f} min, of {units} units and {secs / 60:.1f} min ({100 * s / secs:.1f}%), in {len(tasks)} tasks")
