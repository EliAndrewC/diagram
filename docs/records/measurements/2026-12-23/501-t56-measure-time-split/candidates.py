# 501 T56: the cuts of l7r_gate_measure_time weighed - a week of the commits to rust/ charged the crates each edits and, where it edits
# code that is not a test, every crate built on them. The crates and what is built on what are read from the Cargo.toml files.
# usage: candidates.py <tree> <git repo> <since> <rev>
import collections, os, re, subprocess, sys
tree, git, since, rev = sys.argv[1:5]
P = "rust/gate/crates/measure_time/src/"
MT = "l7r_gate_measure_time"
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))
lines = lambda p: open(p).read().count("\n")
roots, deps = {}, {}
for b, ds, fs in os.walk(os.path.join(tree, "rust")):
    ds[:] = [d for d in ds if d != "target"]
    if "Cargo.toml" in fs:
        t = open(os.path.join(b, "Cargo.toml")).read()
        name = re.search(r'^name = "(\w+)"', t, re.M)
        if name:
            roots[os.path.relpath(b, tree)] = name[1]
            body = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", t, re.M | re.S)
            deps[name[1]] = set(re.findall(r"^(l7r_\w+) = ", body[1] if body else "", re.M))
def crate_of(p):
    while p:
        p = os.path.dirname(p)
        if p in roots:
            return roots[p]
size, mine = collections.Counter(), collections.Counter()
for r, n in roots.items():
    for b, _, fs in os.walk(os.path.join(tree, r, "src")):
        for f in fs:
            if f.endswith(".rs"):
                p = os.path.relpath(os.path.join(b, f), tree)
                size[n] += lines(os.path.join(tree, p))
                if n == MT:
                    mine[p[len(P):].removeprefix("measure/")] = lines(os.path.join(tree, p))
out = subprocess.run(["git", "-C", git, "log", "--no-merges", "--since", since, "--format=@%h", "--name-only", rev, "--", "rust/"],
                     capture_output=True, text=True, check=True).stdout
commits = [[x for x in b.split("\n") if x.startswith("rust/") and x.endswith(".rs")] for b in out.split("@")[1:]]
commits = [c for c in commits if c]
top = lambda p: p.split("/")[0].removesuffix(".rs")
SMALL = ("task_time/held", "task_time/program", "task_time/book/cats", "task_time/ticked", "task_time/asked")
def cut(groups, small=None):  # groups: module -> crate; small: where the parts named by crates below task_time go
    def of(p):
        for s in SMALL:
            if small and p.startswith(s):
                return small.get(s, "time")
        return groups.get(top(p), "time")
    return of
W = {m: "where" for m in ("where_time", "feature_report", "task_phases", "regressions")}
EV = {"events": "where", "lean": "where"}
APART = {"events": "events", "lean": "events"}
low = {"task_time/held": "events", "task_time/program": "where", "task_time/book/cats": "where", "task_time/ticked": "where", "task_time/asked": "where"}
one = {k: "where" for k in low}
O = {"l7r_gate_measure_session", "l7r_gate_measure_lane", "l7r_gate_land_hand_in", "l7r_gate_measure"}
S, L, H, M = "l7r_gate_measure_session", "l7r_gate_measure_lane", "l7r_gate_land_hand_in", "l7r_gate_measure"
cuts = {  # name: (file -> part, part -> the crates and parts built directly on it)
    "as it stands": (lambda p: "time", {"time": O}),
    "two: where_time and what it reads below the rest": (cut({**W, **EV}, one), {"where": {"time", S}, "time": {L, H, M}}),
    "three: the usage log and the sampler above the task times": (
        cut({**W, **EV, "usage_log": "usage", "sampler": "usage"}, one), {"where": {"time", S, "usage"}, "time": {L, M}, "usage": {H, M}}),
    "four: the usage log apart from the sampler": (
        cut({**W, **EV, "usage_log": "usage", "sampler": "sampler"}, one),
        {"where": {"time", S, "usage"}, "time": {L, M}, "usage": {H, "sampler"}, "sampler": {M}}),
    "five: the event lines apart too": (
        cut({**W, **APART, "usage_log": "usage", "sampler": "sampler"}, low),
        {"events": {"where", S}, "where": {"time", "usage"}, "time": {L, M}, "usage": {H, "sampler"}, "sampler": {M}}),
}
print(f"{len(commits)} commits to rust/ since {since} at {rev}, {sum(any(x.startswith(P) for x in c) for c in commits)} of them to {MT}")
for name, (of, up) in cuts.items():
    sz = collections.Counter(size)
    del sz[MT]
    for p, n in mine.items():
        sz[of(p)] += n
    g = {n: set(d) - {MT} for n, d in deps.items() if n != MT}
    parts = {x for x in map(of, mine)}
    for x in parts:
        g[x] = {d for d in deps[MT]}
    for x, us in up.items():
        for u in us:
            g[u].add(x)
    users = collections.defaultdict(set)
    for n, d in g.items():
        for x in d:
            users[x].add(n)
    def over(x):
        seen, todo = set(), [x]
        while todo:
            for u in users[todo.pop()]:
                if u not in seen:
                    seen.add(u)
                    todo.append(u)
        return seen
    above = {x: over(x) for x in sz}
    mean = lambda c: sum(sz[x] for x in c)
    allk = own = ownall = n = 0
    for c in commits:
        hit, lib, touched = set(), set(), False
        for p in c:
            k = of(p[len(P):].removeprefix("measure/")) if p.startswith(P) else crate_of(p)
            touched |= p.startswith(P)
            if k:
                hit.add(k)
                if not is_test(p):
                    lib.add(k)
        every = mean(hit.union(*(above[x] for x in lib)))
        allk += every
        if touched:
            n += 1
            own += mean(hit & parts)
            ownall += every
    print(f"{name}: " + ", ".join(f"{x} {sz[x]/1000:.1f}k (under {len(above[x])} crates)" for x in sorted(parts)))
    print(f"    its commits: {own/n/1000:.1f}k of its own a commit, {ownall/n/1000:.1f}k with all built on it, {ownall/1e6:.2f}M in all; every commit {allk/1e6:.2f}M")
