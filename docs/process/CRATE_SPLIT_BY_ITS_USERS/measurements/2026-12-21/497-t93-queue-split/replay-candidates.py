# 497 T93: a week of develop's commits to l7r_queue replayed over candidate cuts. Each commit that edits the crate's library is
# charged the new crates it edits and every crate built on one (a dependent's pieces read from what its library code names); a
# test-only edit its own pieces alone. Lines are each crate's .rs lines, tests counted.
# usage: replay.py <repo> <since> <rev>
import collections, glob, os, re, subprocess, sys
ROOT, SINCE, REV = sys.argv[1:4]
Q = "rust/guard/shared/queue/src/"
crates = {}
for m in glob.glob(ROOT + "/rust/**/Cargo.toml", recursive=True):
    t = open(m).read()
    nm = re.search(r'(?m)^name\s*=\s*"([^"]+)"', t)
    if not nm or "[package]" not in t:
        continue
    d = os.path.dirname(m)
    deps = set(re.findall(r"(?m)^(l7r_\w+)\s*=", t.split("[dev-dependencies]")[0]))
    src = {}
    for b, _, fs in os.walk(d + "/src"):
        for f in fs:
            if f.endswith(".rs"):
                src[os.path.relpath(os.path.join(b, f), ROOT)] = open(os.path.join(b, f)).read()
    crates[nm.group(1)] = (deps, src)
lines = {c: sum(s.count("\n") for s in v[1].values()) for c, v in crates.items()}
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)|testkit", p))
EV, SD = "guards/event_log_hooks", "guards/set_down_hooks"
CUTS = {
    "today": {},
    "event log alone": {"l7r_event_log": ([EV], [])},
    "event log alone, set-down above": {"l7r_event_log": ([EV], []), "l7r_set_down": ([SD], ["l7r_queue", "l7r_event_log"])},
}


def piece(cut, rel):
    for k, (ps, _) in cut.items():
        if any(rel == p + ".rs" or rel.startswith(p + "/") for p in ps):
            return k
    return "l7r_queue"


def named(cut, text):
    got = set()
    for mods in re.findall(r"l7r_queue::((?:\w+::)*\w+)", re.sub(r"(?m)//.*$", "", text)):
        got.add(piece(cut, mods.replace("::", "/") + ".rs"))
    return got


out = subprocess.run(["git", "-C", ROOT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--", Q],
                     capture_output=True, text=True, check=True).stdout
commits = [[p[len(Q):] for p in b.split("\n")[1:] if p.startswith(Q) and p.endswith(".rs")] for b in out.split("@")[1:]]
commits = [c for c in commits if c]
print(f"{len(commits)} commits since {SINCE} at {REV}")
for name, cut in CUTS.items():
    size = collections.Counter()
    for p, s in crates["l7r_queue"][1].items():
        size[piece(cut, p[len(Q):])] += s.count("\n")
    deps = {c: set(d) - {"l7r_queue"} for c, (d, _) in crates.items() if c != "l7r_queue"}
    for c in deps:
        if "l7r_queue" in crates[c][0]:
            for p, s in crates[c][1].items():
                if not is_test(p):
                    deps[c] |= named(cut, s)
    for k, (_, d) in cut.items():
        deps[k] = set(d)
    deps["l7r_queue"] = {x for x in cut if x in cut.get("l7r_queue", ((), ()))[1]}
    if name == "event log alone, set-down above":
        deps["l7r_queue"] = {"l7r_event_log"}  # set-down's agent readers named by the queue? none: the queue keeps none of them
    rev = collections.defaultdict(set)
    for c, d in deps.items():
        for x in d:
            rev[x].add(c)

    def up(seed):
        s, st = set(seed), list(seed)
        while st:
            for y in rev[st.pop()]:
                if y not in s:
                    s.add(y)
                    st.append(y)
        return s
    L = {**lines, **size}
    own = total = 0
    big = []
    for ps in commits:
        hit = {piece(cut, p) for p in ps}
        lib = {piece(cut, p) for p in ps if not is_test(p)}
        own += sum(L[x] for x in hit)
        big.append(max(L[x] for x in hit))
        total += sum(L[x] for x in (up(lib) | hit))
    n = len(commits)
    print(f"== {name}\n   " + ", ".join(f"{k} {v / 1000:.1f}k" for k, v in sorted(size.items())))
    print(f"   mean lines a commit: its own pieces {own / n / 1000:.1f}k (largest {sum(big) / n / 1000:.1f}k);"
          f" with every crate built on them {total / n / 1000:.1f}k")
