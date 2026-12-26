# 491 T09: the branch arms of the lane's run (`run.rs` and `run/` of lane_batch and lane_snapshot), from a cargo llvm-cov --branch
# --json report (argv[1]), merged over instantiations by (line, column) as 491 T21's t21-branch-arms.py does: an arm is reached where
# any instantiation reached it. Prints file, arms reached of all, lines, and each missed arm (line:column true|false).
import collections, json, re, sys

WANT = re.compile(r"rust/gate/crates/((lane_batch|lane_snapshot)/src/run(/.*)?\.rs)$")
for f in json.load(open(sys.argv[1]))["data"][0]["files"]:
    found = WANT.search(f["filename"])
    name = found.group(1) if found else ""
    if not found or "/tests/" in name or name.endswith("tests.rs"):
        continue
    arms = collections.defaultdict(lambda: [0, 0])
    for b in f["branches"]:
        arms[(b[0], b[1])][0] += b[4]
        arms[(b[0], b[1])][1] += b[5]
    hit = sum((t > 0) + (n > 0) for t, n in arms.values())
    miss = ["%d:%d %s" % (l, c, w) for (l, c), (t, n) in sorted(arms.items()) for w, k in (("true", t), ("false", n)) if k == 0]
    s = f["summary"]["lines"]
    print("%s\tarms %d/%d\tlines %d/%d\t%s" % (name.replace("/src/run", " run"), hit, 2 * len(arms), s["covered"], s["count"], "; ".join(miss)))
