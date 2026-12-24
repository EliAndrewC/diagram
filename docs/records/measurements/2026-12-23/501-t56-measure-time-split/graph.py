# 501 T56: l7r_gate_measure_time's module graph, a node a module: its lines (lib, test), the commits that touched it, the modules it names
# usage: graph.py <tree> <git repo> <since> <rev>
import collections
import os
import re
import subprocess
import sys

tree, git, since, rev = sys.argv[1:5]
P = "rust/gate/crates/measure_time/src/measure/"
root = os.path.join(tree, P)
G = sorted({n.removesuffix(".rs") for n in os.listdir(root)})
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))
size, tsize, edges = collections.Counter(), collections.Counter(), collections.defaultdict(set)
for b, _, fs in os.walk(root):
    for f in fs:
        if not f.endswith(".rs"):
            continue
        p = os.path.relpath(os.path.join(b, f), root)
        m = p.split("/")[0].removesuffix(".rs")
        s = open(os.path.join(root, p)).read()
        k = 0 if is_test(p) else s.find("#[cfg(test)]\nmod tests {")
        k = len(s) if k < 0 else k
        size[m] += s[:k].count("\n")
        tsize[m] += s[k:].count("\n")
        for i, l in enumerate(s.split("\n"), 1):
            c = re.sub(r"//.*", "", l)
            for g in G:
                if g != m and re.search(rf"\b{g}::|::{g}\b|super::\{{[^}}]*\b{g}\b", c):
                    edges[m].add((g, f"{p}:{i}", l.strip()[:110]))
log = subprocess.run(["git", "-C", git, "log", "--no-merges", "--since", since, "--format=@%h", "--name-only", rev, "--", P],
                     capture_output=True, text=True, check=True).stdout
commits, n = collections.Counter(), 0
for b in log.split("@")[1:]:
    ms = {x[len(P):].split("/")[0].removesuffix(".rs") for x in b.split("\n") if x.startswith(P)}
    if ms:
        n += 1
        commits.update(ms)
print(f"{n} commits since {since} at {rev}")
for g in sorted(G, key=lambda g: -(size[g] + tsize[g])):
    print(f"{g}: lib {size[g]} test {tsize[g]} commits {commits[g]} -> {sorted({e[0] for e in edges[g]})}")
print()
for g in G:
    for e in sorted(edges[g]):
        print(g, "->", *e)
