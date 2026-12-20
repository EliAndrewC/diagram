#!/usr/bin/env python3
"""497 T92: a week of develop's commits replayed over the crates as split, against the two they were.
Each crate's dependencies are its manifest's own `[dependencies]`; a file's crate today is moved.json's (old path -> new path). A commit
is charged each crate it edits and, for an edit outside the tests, every crate of these built on one, through any path. Lines are the
.rs lines of each crate, tests counted. Other crates a commit edits are left out of both sides.
usage: replay-after.py <split tree> <since> <rev>"""
import collections, json, os, re, statistics, subprocess, sys
ROOT, SINCE, REV = sys.argv[1:4]
C = "rust/gate/crates/"
moved = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "moved.json")))
names = [c for c in sorted(os.listdir(f"{ROOT}/{C}")) if re.match(r"(land|task|lane)", c)]
deps, size = {}, {}
for c in [*names, "bin"]:
    at = f"{ROOT}/rust/gate" if c == "bin" else f"{ROOT}/{C}{c}"
    s = open(f"{at}/Cargo.toml").read()
    part = re.search(r"(?ms)^\[dependencies\]\n(.*?)(?=^\[|\Z)", s)[1]
    deps[c] = {x for x in re.findall(r"(?m)^l7r_gate_(\w+) ", part) if x in names}
    size[c] = sum(open(os.path.join(b, f)).read().count("\n") for b, _, fs in os.walk(f"{at}/src") for f in fs if f.endswith(".rs"))
new = [c for c in names if re.match(r"(land|task)", c)]
old = {k: sum(size[c] for c in new if c.startswith(k)) for k in ("land", "task")}
lane = [c for c in names if c.startswith("lane")]
on_task = [c for c in lane]  # every lane crate built on both of the old crates, through lane_base


def above(s):
    got = set(s)
    while True:
        more = {c for c, d in deps.items() if d & got} - got
        if not more:
            return got
        got |= more


test = lambda p: bool(re.search(r"(^|/)tests(/|\.rs$)", p))
out = subprocess.run(["git", "-C", ROOT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--", C + "land/src", C + "task/src"],
                     capture_output=True, text=True, check=True).stdout
rows, hits = [], collections.Counter()
for b in out.split("@")[1:]:
    ps = [p for p in b.split("\n")[1:] if p.endswith(".rs") and p in moved]
    if not ps:
        continue
    lib_old, hit_old = {p.split("/")[3] for p in ps if not test(p)}, {p.split("/")[3] for p in ps}
    was = set(hit_old) | ({"land"} if "task" in lib_old else set())
    before = sum(old[c] for c in was) + (sum(size[c] for c in [*on_task, "bin"]) if lib_old else 0)
    hit = {moved[p].split("/")[3] for p in ps}
    now = above({moved[p].split("/")[3] for p in ps if not test(p)}) | hit
    hits.update(hit)
    rows.append((sum(old[c] for c in hit_old), max(old[c] for c in hit_old), before, sum(size[c] for c in hit), max(size[c] for c in hit), sum(size[c] for c in now)))
print("lines", {c: size[c] for c in new})
for c in [*new, *lane]:
    print(f"  {c} builds on {sorted(deps[c])}")
m = lambda i: statistics.mean(r[i] for r in rows) / 1000
print(f"{len(rows)} commits; each crate touched by {dict(hits.most_common())}")
print(f"the crates it edits: {m(0):.1f}k lines before, {m(3):.1f}k after; the largest of them {m(1):.1f}k, {m(4):.1f}k")
print(f"with every land, task and lane crate and the binary built on them: {m(2):.1f}k before, {m(5):.1f}k after")
