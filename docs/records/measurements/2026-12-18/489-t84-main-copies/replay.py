# 489 T84: each take-main since 2026-12-08 merged again two ways, with git's own merge alone (none of the carry's rules): PLAIN, main onto
# the staging side as the lane did it; and BY STEPS, main's first-parent commits taken in order, a run of copies by the staging side's
# tree, the rest by a merge whose base is then the copy before. A recorded stop BY STEPS no longer conflicts in was the copies'.
# Every object it writes goes to a scratch directory given as its argument. Run: python3 replay.py <scratch dir>
import collections
import json
import os
import re
import subprocess
import sys

ROOT = "/diagram"
OBJ = os.path.abspath(sys.argv[1])
os.makedirs(OBJ, exist_ok=True)
ENV = dict(os.environ, GIT_OBJECT_DIRECTORY=OBJ, GIT_ALTERNATE_OBJECT_DIRECTORIES=ROOT + "/.git/objects",
           GIT_AUTHOR_NAME="r", GIT_AUTHOR_EMAIL="r@r", GIT_COMMITTER_NAME="r", GIT_COMMITTER_EMAIL="r@r")


def g(*a):
    p = subprocess.run(["git", "-C", ROOT, *a], capture_output=True, text=True, errors="replace", env=ENV)
    return p.returncode, p.stdout.strip()


def lines(name):
    return [json.loads(x) for x in open(f"{ROOT}/.git/l7r-lane/{name}")]


def keys(*span):
    out = g("log", "--no-merges", "--format=%H%x00%an%x00%at%x00%s", *span)[1]
    return {x.split("\0", 1)[0]: x.split("\0", 1)[1] for x in out.splitlines()}


def merge(ours, theirs):
    rc, out = g("merge-tree", "--write-tree", "--name-only", "--no-messages", ours, theirs)
    got = out.splitlines()
    return got[0], set(got[1:]) if rc else set()


def commit(tree, *parents):
    return g("commit-tree", tree, *[x for p in parents for x in ("-p", p)], "-m", "r")[1]


def by_steps(side, main):
    held = set(keys(f"{main}..{side}").values())
    at, stops, pend, last = side, set(), None, False
    chain = g("rev-list", "--first-parent", "--reverse", main, "^" + side)[1].split()
    steps = []
    for c in chain:
        new = keys(c, "^" + side, f"^{c}^1")
        copy = bool(new) and all(k in held for k in new.values())
        if steps and steps[-1][1] == copy:
            steps[-1][0] = c
        else:
            steps.append([c, copy])
    for c, copy in steps:
        if copy:
            tree = g("rev-parse", at + "^{tree}")[1]
        else:
            tree, more = merge(at, c)
            stops |= more
        at = commit(tree, at, c)
    return at, stops, sum(1 for s in steps if s[1]), len(steps)


repairs = {v["repair"]: v for v in lines("repairs.jsonl") if v.get("repair") and "attempt" in v and v["utc"] >= "2026-12-08"}
tally, clean = collections.Counter(), collections.Counter()
for v in lines("lane.jsonl"):
    if v["event"] != "take-main" or v["utc"] < "2026-12-08":
        continue
    main = v["main"]
    if "conflict" not in v:
        side = v["to"] + "^1"
        at, stops, copies, steps = by_steps(side, main)
        tree, plain = merge(side, main)
        same = g("rev-parse", at + "^{tree}")[1] == tree
        clean["no copies" if not copies else "copies; new stop" if stops - plain else "copies; same tree" if same else "copies; other tree"] += 1
        continue
    side = re.search(r"into staging ([0-9a-f]+)", repairs[v["repair"]]["attempt"]).group(1)
    named = {re.split(r" \(", x)[0] for x in v["conflict"]}
    _, plain = merge(side, main)
    _, stops, copies, steps = by_steps(side, main)
    left = {n for n in named if n in stops}
    kind = "no copies" if not copies else "the copies' whole" if not left else "the copies' in part" if left != named else "main's own"
    tally[kind] += 1
    print(v["utc"][:16], v["repair"], kind, f"recorded {len(named)}, left {len(left)}; git's stops {len(plain)} -> {len(stops)}; new {sorted(stops - plain)[:3]}", sorted(left)[:4])
print("conflicts:", dict(tally))
print("clean takes:", dict(clean))
