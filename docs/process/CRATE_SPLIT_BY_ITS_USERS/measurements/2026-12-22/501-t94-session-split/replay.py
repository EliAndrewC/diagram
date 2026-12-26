# 501 T94 (501 T46's replay.py, its paths changed): a week of commits to l7r_guard_session laid over a tree's crates as built - before the
# split (the base's tree) and after it (this tree). Each commit is charged every crate it edits (a guard's path mapped to the family whose
# `src/guards/` holds it in the tree) and, for an edit outside the tests, every crate built on one by the manifests' own [dependencies].
# Lines are each crate's .rs lines, tests counted. A commit's edits of other crates are left out of both sides. The last line lays the
# commits that touched `run_state` over the same trees: `session` built on it before the split and does not after.
# usage: replay.py <tree> <git repo> <since> <rev>
import collections, glob, os, re, statistics, subprocess, sys
TREE, GIT, SINCE, REV = sys.argv[1:5]
Q = "rust/guard/session/src/"
FAMILIES = ("session", "builders", "questions")
crates, lines = {}, {}
for m in glob.glob(TREE + "/rust/**/Cargo.toml", recursive=True):
    if "/target/" in m:
        continue
    t = open(m).read()
    nm = re.search(r'(?m)^name\s*=\s*"([^"]+)"', t)
    if not nm or "[package]" not in t:
        continue
    d = os.path.dirname(m)
    crates[nm.group(1)] = set(re.findall(r"(?m)^(l7r_\w+)\s*=", t.split("[dev-dependencies]")[0]))
    lines[nm.group(1)] = sum(open(os.path.join(b, f)).read().count("\n") for b, _, fs in os.walk(d + "/src") for f in fs if f.endswith(".rs"))
stands = {}
for f in FAMILIES:
    d = f"{TREE}/rust/guard/{f}/src/guards"
    for n in os.listdir(d) if os.path.isdir(d) else ():
        stands[n.removesuffix(".rs")] = "l7r_guard_" + f
rev = collections.defaultdict(set)
for c, ds in crates.items():
    for x in ds:
        rev[x].add(c)


def up(seed):
    s, st = set(seed), list(seed)
    while st:
        for y in rev[st.pop()]:
            if y not in s:
                s.add(y)
                st.append(y)
    return s


split = "l7r_guard_builders" in crates


def crate_of(p):
    g = p.split("/")[1].removesuffix(".rs") if p.startswith("guards/") else ""
    return stands.get(g, "l7r_guard_session")


is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))
out = subprocess.run(["git", "-C", GIT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--", Q],
                     capture_output=True, text=True, check=True).stdout
commits = [[p[len(Q):] for p in b.split("\n")[1:] if p.startswith(Q) and p.endswith(".rs")] for b in out.split("@")[1:]]
commits = [c for c in commits if c]
own, total, big = [], [], []
for ps in commits:
    hit = {crate_of(p) for p in ps}
    lib = {crate_of(p) for p in ps if not is_test(p)}
    own.append(sum(lines[x] for x in hit))
    big.append(max(lines[x] for x in hit))
    total.append(sum(lines[x] for x in up(lib) | hit))
n = len(commits)
names = ["l7r_guard_" + f for f in FAMILIES]
print(f"{n} commits since {SINCE} at {REV}; tree {'after' if split else 'before'} the split")
print("   " + ", ".join(f"{c} {lines[c] / 1000:.1f}k" for c in names if c in lines))
print("   dependents (transitive, by manifests): " + ", ".join(f"{c} {sorted(up({c}) - {c})}" for c in names if c in lines))
print(f"   mean lines a commit: its own crates {sum(own) / n / 1000:.1f}k (largest {sum(big) / n / 1000:.1f}k);"
      f" with every crate built on them {sum(total) / n / 1000:.1f}k (median {statistics.median(total) / 1000:.1f}k)")
print("   commits touching each: " + ", ".join(f"{c} {sum(1 for ps in commits if any(crate_of(p) == c for p in ps))}" for c in sorted({crate_of(p) for ps in commits for p in ps})))
below = up({"l7r_guard_run_state"})
print(f"   an edit of run_state's library: {len(below)} crates, {sum(lines[x] for x in below) / 1000:.1f}k lines: {sorted(below)}")
