# 501 T90: a week of develop's commits replayed over candidate cuts of four tool crates (497 T93's method, one script for the four).
# Each .rs file of a crate is charged to a piece by its path; a piece's crates, and which pieces a dependent crate builds on, are read from
# the names the library code holds (tests out). A commit is charged the pieces it edits and, for a library edit, every crate built on one.
# Lines are each crate's .rs lines, tests counted, at today's sizes. Seconds and memory are MODELED from 477 T664's per-crate figures.
# usage: replay.py <tree> <git repo> <since> <rev>
import collections, glob, os, re, statistics, subprocess, sys
TREE, GIT, SINCE, REV = sys.argv[1:5]
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)|testkit", p))
strip = lambda s: re.sub(r"(?m)//.*$", "", s)
O2 = {"l7r_guard", "l7r_guard_run_state", "l7r_guard_command_rules", "l7r_guard_upkeep", "l7r_guard_session", "l7r_guard_tree_rules"}
crates = {}
for m in glob.glob(TREE + "/rust/**/Cargo.toml", recursive=True):
    t = open(m).read(); nm = re.search(r'(?m)^name\s*=\s*"([^"]+)"', t)
    if not nm or "[package]" not in t: continue
    d = os.path.dirname(m)
    src = {os.path.relpath(os.path.join(b, f), d + "/src"): open(os.path.join(b, f)).read()
           for b, _, fs in os.walk(d + "/src") for f in fs if f.endswith(".rs")}
    crates[nm.group(1)] = (os.path.relpath(d, TREE), set(re.findall(r"(?m)^(l7r_\w+)\s*=", t.split("[dev-dependencies]")[0])), src)
# lane_dispatch and lane_batch have no main folder: their top modules are read as standing under one named `m`
for C in ("l7r_gate_lane_dispatch", "l7r_gate_lane_batch"):
    r, d, src = crates[C]
    crates[C] = (r, d, {(p if p == "lib.rs" else "m/" + p): (s if p == "lib.rs" else re.sub(r"\bcrate::", "crate::m::", s)) for p, s in src.items()})
    for c, (r, d, src) in list(crates.items()):
        if c != C and C in d: crates[c] = (r, d, {p: re.sub(rf"\b{C}::", f"{C}::m::", s) for p, s in src.items()})
LINES = {c: sum(s.count("\n") for s in v[2].values()) for c, v in crates.items()}
sec = lambda c, n: (12.06 + 4.154 * n / 1000) if c.split(":")[0] in O2 else (0.95 + 0.980 * n / 1000)
gb = lambda n: 0.19 + 0.0115 * n / 1000

def names(text):
    # every path a source names, its use trees flattened
    text = strip(text); out = []
    def go(pre, x):
        depth, cur, items = 0, "", []
        for ch in x:
            depth += (ch == "{") - (ch == "}")
            if ch == "," and depth == 0: items.append(cur); cur = ""
            else: cur += ch
        for it in items + [cur]:
            it = it.strip(); j = it.find("{")
            if j < 0: out.append(pre + it.split(" as ")[0].strip()) if it else None
            else: go(pre + it[:j].strip(), it[j + 1:it.rfind("}")])
    for u in re.findall(r"(?s)\buse\s+([^;]+);", text): go("", re.sub(r"\s+", " ", u))
    return out + re.findall(r"((?:\w+::)+\w+)", re.sub(r"(?s)\buse\s+[^;]+;", "", text))

# a cut: piece -> path prefixes under the crate's main folder ("" = the rest and the root); item names a dependent reads by a re-export -> piece
def cut_of(cfg, spec):
    main = cfg["main"]
    def piece(p):
        q = p.removesuffix(".rs")
        q = q[len(main) + 1:] if q.startswith(main + "/") else ("" if q == main else "lib")
        best = ("", spec["rest"])
        for k, ps in spec["pieces"].items():
            for x in ps:
                if (q == x or q.startswith(x + "/")) and len(x) > len(best[0]): best = (x, k)
        return best[1]
    return piece

def run(C, cfg, name, spec):
    rel, deps0, src = crates[C]; main = cfg["main"]; piece = cut_of(cfg, spec)
    items = {**cfg.get("items", {}), **spec.get("items", {})}
    size = collections.Counter()
    for p, s in src.items(): size[piece(p)] += s.count("\n")
    size.update(spec.get("moved", {}))
    def of_item(parts, home=None):                         # the piece a path below the main folder names
        if not parts: return home
        if parts[0] in items: return items[parts[0]]
        for i in range(len(parts), 0, -1):
            q = main + "/" + "/".join(parts[:i]) + ".rs"
            if q in src: return piece(q)
        return items.get("*", piece(main + ".rs"))
    deps = {c: set(d) for c, (_, d, _) in crates.items() if c != C}
    # the pieces' own dependencies: the crates their library names, and each other
    inner, why = collections.defaultdict(set), collections.defaultdict(set)
    base = set(re.findall(r"\bl7r_\w+", strip(src.get("lib.rs", ""))))
    for p, s in src.items():
        if is_test(p): continue
        k = s.find("#[cfg(test)]\nmod tests {"); s = s[:k] if k >= 0 else s
        me = piece(p); parts = p.removesuffix(".rs").split("/")
        inner[me] |= ({x for x in re.findall(r"\bl7r_\w+(?=::)", strip(s))} | base) & (deps0 - {C})
        for r in names(s):
            q = r.split("::")
            if q[0] == "crate": a = q[1:]
            elif q[0] == "super":
                n = next(i for i, x in enumerate(q + ["."]) if x != "super"); a = parts[:len(parts) - n] + q[n:]
            else: continue
            if a[:1] != [main]: continue
            if len(a) == 2 and a[1] in cfg.get("root_down", ()): t = spec.get("low", piece(main + ".rs"))
            else: t = of_item(a[1:], piece(main + ".rs"))
            if t and t != me: inner[me].add(t); why[me, t].add(f"{p}: {r}")
    for a, b in spec.get("add", ()): inner[a].add(b)
    broken = {e: w for e, w in why.items() if e in spec.get("mend", ())}
    for a, b in broken: inner[a].discard(b)
    for k in size: deps[k] = inner[k]
    # the dependents' pieces
    for c, (_, d, s) in crates.items():
        if c == C or C not in d: continue
        deps[c].discard(C)
        alias = any(re.search(rf"\buse\s+{C}::{main}\s*;|pub use {C}::{main}\b\s*;", strip(x)) for x in s.values())
        got = set()
        for p, x in s.items():
            if is_test(p): continue
            for r in names(x):
                q = r.split("::")
                if q[0] == C and len(q) > 2: got.add(of_item(q[2:]))
                elif alias and q[0] == main and len(q) > 1: got.add(of_item(q[1:]))
                elif alias and q[:2] == ["crate", main] and len(q) > 2: got.add(of_item(q[2:]))
        if spec.get("manifest"): got = got or {spec["rest"]}     # today: cargo reads the manifest, whatever the sources name
        deps[c] |= {g for g in got if g}
    rev = collections.defaultdict(set)
    for c, d in deps.items():
        for x in d: rev[x].add(c)
    def up(seed):
        s, st = set(seed), list(seed)
        while st:
            for y in rev[st.pop()]:
                if y not in s: s.add(y); st.append(y)
        return s
    cyc = [(a, b) for a in size for b in size if a < b and b in up({a}) and a in up({b})]
    L = {**LINES, **size}
    rate = lambda x: sec(C if x in size else x, L[x])
    # the week's commits
    own = []; big = []; tot = []; st = []; so = []; touched = collections.Counter()
    for ps in cfg["commits"]:
        hit = {piece(p) for p in ps}; lib = {piece(p) for p in ps if not is_test(p)}
        touched.update(hit); al = up(lib) | hit
        own.append(sum(L[x] for x in hit)); big.append(max(L[x] for x in hit)); tot.append(sum(L[x] for x in al))
        so.append(sum(rate(x) for x in hit)); st.append(sum(rate(x) for x in al))
    # every commit of the week to rust/: what the pieces cost a commit made below them
    whole = 0; whole_s = 0
    for ps in ALL:
        hit, lib = set(), set()
        for c, p in ps:
            k = piece(p) if c == C else c
            hit.add(k)
            if not is_test(p): lib.add(k)
        al = up(lib) | hit
        whole += sum(L[x] for x in al); whole_s += sum(rate(x) for x in al)
    n = len(own)
    print(f"== {name}")
    print("   pieces: " + "; ".join(f"{k} {size[k]/1000:.1f}k, edited by {touched[k]}, crates built on it {len(up({k}))-1}" for k in sorted(size, key=lambda k: -size[k])))
    print(f"   a commit's mean lines: own {sum(own)/n/1000:.1f}k, largest {sum(big)/n/1000:.1f}k, with all built on them {sum(tot)/n/1000:.1f}k (median {statistics.median(tot)/1000:.1f}k)")
    print(f"   a commit's mean compile seconds (modeled): own {sum(so)/n:.0f}, with all built on them {sum(st)/n:.0f}; the largest harness {gb(max(size.values())):.2f} GiB (modeled)")
    print(f"   the week, M lines: own {sum(own)/1e6:.2f}, with all built on them {sum(tot)/1e6:.2f}; all {len(ALL)} commits to rust/ {whole/1e6:.2f}, {whole_s/3600:.2f} compile hours (modeled)")
    if cyc: print("   CYCLE, not buildable as drawn: " + ", ".join(f"{a} <-> {b}" for a, b in cyc) + "\n      " + "\n      ".join(f"{a} -> {b}: {len(w)}: " + " | ".join(sorted(w)[:6]) for (a, b), w in sorted(why.items(), key=lambda x: len(x[1]))))
    for (a, b), w in broken.items(): print(f"   to mend, {a} -> {b}: " + " | ".join(sorted(w)))
    return sum(own) / 1e6, sum(tot) / 1e6, whole / 1e6, sum(so) / 3600, sum(st) / 3600, whole_s / 3600

def log(path):
    out = subprocess.run(["git", "-C", GIT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", REV, "--", path],
                         capture_output=True, text=True, check=True).stdout
    return [[p for p in b.split("\n")[1:] if p.endswith(".rs")] for b in out.split("@")[1:]]
dirs = sorted(((v[0] + "/src/", c) for c, v in crates.items()), key=lambda x: -len(x[0]))
def home(p):
    # a file gone today (its crate split within the week) is the one crate's whose src/ holds the same path, else its old directory's
    at = next(((c, p[len(d):]) for d, c in dirs if p.startswith(d)), None)
    if (at and at[1] in crates[at[0]][2]) or "/src/" not in p: return at
    tail = p.split("/src/", 1)[1]
    now = [c for c in crates if tail in crates[c][2]]
    if len(now) != 1 and tail.startswith("guards/"):          # a guard's own file renamed or removed since: its guard's crate
        g = "/".join(tail.split("/")[:2]).removesuffix(".rs") + ".rs"
        now = [c for c in crates if g in crates[c][2]]
    return (now[0], tail) if len(now) == 1 else at
FLAT = {'l7r_gate_lane_dispatch', 'l7r_gate_lane_batch'}
raw_home = home
def home(p):
    # the `m/` of the two flat crates
    for C in FLAT:
        d = crates[C][0] + '/src/'
        if p.startswith(d): return (C, 'm/' + p[len(d):]) if p != d + 'lib.rs' else (C, 'lib.rs')
    return raw_home(p)
ALL = [x for x in ([h for h in map(home, ps) if h] for ps in log("rust/")) if x]
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "cuts.py")).read())
print(f"since {SINCE} at {REV}: {len(ALL)} commits to rust/")
rows = []
for C, cfg in CUTS.items():
    cfg["commits"] = [c for c in ([p for k, p in ps if k == C] for ps in ALL) if c]
    print(f"\n######## {C}: {LINES[C]/1000:.1f}k lines, {len(cfg['commits'])} commits")
    first = None
    for name, spec in cfg["cuts"].items():
        r = run(C, cfg, name, spec); first = first or r
        rows.append((C, name, *(a - b for a, b in zip(first, r))))
print("\nsaved over the week, against the crate as it stands: M lines own | M lines with all built on them | M lines over every rust commit | modeled compile hours, own | with all built | every commit")
for r in sorted(rows, key=lambda r: -r[4]):
    if any(abs(x) > 1e-9 for x in r[2:]): print(f"{r[0]}, {r[1]}: " + " | ".join(f"{x:.2f}" for x in r[2:]))
