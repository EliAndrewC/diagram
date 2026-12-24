# 501 T56: the week's commits to rust/ laid over the crates as they stood and as built, each charged the crates it edits and, where it edits
# code that is not a test, every crate built on them (the Cargo.toml files' [dependencies]; no dev-dependency). Lines are each crate's .rs.
# usage: replay.py <before tree> <after tree> <git repo> <since> <rev>
import collections, os, re, subprocess, sys
before, after, git, since, rev = sys.argv[1:6]
OLD = "rust/gate/crates/measure_time/src/"
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))
SHARED = {"held": "held", "held_tests": "held_tests", "program": "program", "ticked": "ticked", "asked": "asked", "book/cats": "cats"}
WHERE = ("events", "feature_report", "lean", "regressions", "task_phases", "where_time")
def moved(p):
    if not p.startswith(OLD + "measure/"):
        return p
    rest = p[len(OLD + "measure/"):]
    for a, b in SHARED.items():
        if rest == f"task_time/{a}.rs":
            return f"rust/gate/crates/measure_where/src/measure/shared/{b}.rs"
    top = rest.split("/")[0].removesuffix(".rs")
    crate = "where" if top in WHERE else {"usage_log": "usage", "sampler": "sampler"}.get(top, "time")
    return f"rust/gate/crates/measure_{crate}/src/measure/{rest}"
def read(tree):
    roots, deps, size = {}, {}, collections.Counter()
    for b, ds, fs in os.walk(os.path.join(tree, "rust")):
        ds[:] = [d for d in ds if d != "target"]
        if "Cargo.toml" in fs:
            t = open(os.path.join(b, "Cargo.toml")).read()
            name = re.search(r'^name = "(\w+)"', t, re.M)
            if name:
                roots[os.path.relpath(b, tree)] = name[1]
                body = re.search(r"^\[dependencies\]\n(.*?)(?=^\[|\Z)", t, re.M | re.S)
                deps[name[1]] = set(re.findall(r"^(l7r_\w+) = ", body[1] if body else "", re.M))
                for c, _, xs in os.walk(os.path.join(b, "src")):
                    size[name[1]] += sum(open(os.path.join(c, x)).read().count("\n") for x in xs if x.endswith(".rs"))
    users = collections.defaultdict(set)
    for n, d in deps.items():
        for x in d:
            users[x].add(n)
    above = {}
    for x in deps:
        seen, todo = set(), [x]
        while todo:
            for u in users[todo.pop()] - seen:
                seen.add(u)
                todo.append(u)
        above[x] = seen
    return roots, size, above
out = subprocess.run(["git", "-C", git, "log", "--no-merges", "--since", since, "--format=@%h", "--name-only", rev, "--", "rust/"],
                     capture_output=True, text=True, check=True).stdout
commits = [[x for x in b.split("\n") if x.startswith("rust/") and x.endswith(".rs")] for b in out.split("@")[1:]]
commits = [c for c in commits if c]
print(f"{len(commits)} commits to rust/ since {since} at {rev}")
for name, tree, at in (("before", before, lambda p: p), ("after", after, moved)):
    roots, size, above = read(tree)
    def crate(p):
        while p:
            p = os.path.dirname(p)
            if p in roots:
                return roots[p]
    parts = [n for n in roots.values() if re.fullmatch(r"l7r_gate_measure_(time|where|usage|sampler)", n)]
    every = n = own = mine = 0
    touched = collections.Counter()
    for c in commits:
        ps = [at(p) for p in c]
        hit = {crate(p) for p in ps} - {None}
        lib = {crate(p) for p in ps if not is_test(p)} - {None}
        cost = sum(size[x] for x in hit.union(*(above[x] for x in lib)))
        every += cost
        if any(p.startswith(OLD) for p in c):
            n += 1
            own += sum(size[x] for x in hit & set(parts))
            mine += cost
            touched.update(hit & set(parts))
    print(f"{name}: " + ", ".join(f"{x} {size[x]/1000:.1f}k, {len(above[x])} crates above, {touched[x]} commits" for x in sorted(parts)))
    print(f"    {n} commits to them: {own/n/1000:.1f}k of their own lines each, {mine/n/1000:.1f}k with all built on them, {mine/1e6:.2f}M in all; every commit {every/1e6:.2f}M")
