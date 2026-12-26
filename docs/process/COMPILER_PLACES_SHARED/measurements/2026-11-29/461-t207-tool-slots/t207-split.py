#!/usr/bin/env python3
"""461 T207: the census's compiler looks split by what builds - a tree's gate launcher, the develop tools' refresh (464 T62, its
out-dir under ~/.cache/l7r-tools, read as tree `?`), the guard, or a slotted check - with each one's most at once and RSS, and each
tree's own peak. python3 -I t207-split.py <census.jsonl>"""
import collections, json, sys

tot = 0
c, peak, rss = collections.Counter(), collections.Counter(), collections.defaultdict(float)
tree_mx = collections.defaultdict(lambda: (0, 0.0))
at_once = collections.Counter()
for line in open(sys.argv[1]):
    d = json.loads(line)
    per, r = collections.Counter(), collections.Counter()
    trees = collections.defaultdict(lambda: [0, 0.0])
    for p in d["procs"]:
        tot += 1
        o = p["origin"]
        if o.startswith("tool-rebuild"):
            k = "tools-refresh (develop)" if p["tree"] == "?" else "gate launcher (a tree's own)"
            trees[p["tree"]][0] += 1
            trees[p["tree"]][1] += p["rss_kb"] / 2**20
        elif o == "guard-rebuild":
            k = "guard launcher"
        else:
            k = "slotted: " + o
        c[k] += 1
        per[k] += 1
        r[k] += p["rss_kb"] / 2**20
    for k in per:
        peak[k] = max(peak[k], per[k])
        rss[k] = max(rss[k], r[k])
    for t, (n, g) in trees.items():
        a, b = tree_mx[t]
        tree_mx[t] = (max(a, n), max(b, g))
    at_once[len(trees)] += 1
print("compiler looks", tot)
for k, v in c.most_common():
    print(f"{k:30} {v:5} {100 * v / tot:5.1f}%  most at once {peak[k]:3}  RSS at once max {rss[k]:.2f} GiB")
print("one tree's tool build at its most (tree: rustc, GiB):")
for t, (n, g) in sorted(tree_mx.items()):
    print(f"  {t}: {n}, {g:.2f}")
print("looks by trees building tools at once:", dict(sorted(at_once.items())))
