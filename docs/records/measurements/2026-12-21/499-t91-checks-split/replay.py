# 499 T91 (from 497 T93's replay-after.py): a week of develop's commits to l7r_gate_checks laid over a tree's crates as built - before the split (develop's tip) and after it.
# Each commit is charged every crate it edits (a path of the old crate mapped to its crate in the tree, the four process checks'
# modules to l7r_gate_process_checks where it stands) and, for an edit outside the tests, every crate built on one by the manifests' own
# [dependencies]. Lines are each crate's .rs lines, tests counted. A commit's edits of other crates are left out of both sides.
# usage: replay-after.py <tree> <git repo> <since> <rev>
import collections, glob, os, re, statistics, subprocess, sys
TREE, GIT, SINCE, REV = sys.argv[1:5]
Q = "rust/gate/crates/checks/src/"
crates, lines = {}, {}
for m in glob.glob(TREE + "/rust/**/Cargo.toml", recursive=True):
    t = open(m).read()
    nm = re.search(r'(?m)^name\s*=\s*"([^"]+)"', t)
    if not nm or "[package]" not in t:
        continue
    d = os.path.dirname(m)
    crates[nm.group(1)] = set(re.findall(r"(?m)^(l7r_\w+)\s*=", t.split("[dev-dependencies]")[0]))
    lines[nm.group(1)] = sum(open(os.path.join(b, f)).read().count("\n") for b, _, fs in os.walk(d + "/src") for f in fs if f.endswith(".rs"))
split = "l7r_gate_process_checks" in crates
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


PROC = ("checks/process_idents", "checks/process_self_assessment", "checks/process_coverage", "checks/decision_quiz")


def crate_of(p):
    if split and p.startswith(PROC):
        return "l7r_gate_process_checks"
    return "l7r_gate_checks"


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
print(f"{n} commits since {SINCE} at {REV}; tree {'after' if split else 'before'} the split")
print("   " + ", ".join(f"{c} {lines[c] / 1000:.1f}k" for c in ("l7r_gate_checks", "l7r_gate_process_checks") if c in lines))
print(f"   dependents (transitive, by manifests): l7r_gate_checks {len(up({'l7r_gate_checks'})) - 1}"
      + (f", l7r_gate_process_checks {len(up({'l7r_gate_process_checks'})) - 1}" if split else ""))
print(f"   mean lines a commit: its own crates {sum(own) / n / 1000:.1f}k (largest {sum(big) / n / 1000:.1f}k);"
      f" with every crate built on them {sum(total) / n / 1000:.1f}k (median {statistics.median(total) / 1000:.1f}k)")
by = collections.Counter(crate_of(p) for ps in commits for p in {crate_of(q) and q for q in ps})
print("   commits touching each: " + ", ".join(f"{c} {sum(1 for ps in commits if any(crate_of(p) == c for p in ps))}" for c in sorted({crate_of(p) for ps in commits for p in ps})))
