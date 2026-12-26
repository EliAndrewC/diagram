# 501 T90: the module graph of one crate: a node is a file or directory directly under the crate's main folder, tests/<x>.rs charged to <x>
# where a module <x> stands (else the module named by the longest prefix, else "tests").
# usage: graph.py <tree>/rust/<crate>/src <main folder>      prints each node: lib, test lines, what its library names (references), tests' extras; knots
import os, re, collections, sys
SRC, MAIN = sys.argv[1:3]
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)|testkit", p))
base = os.path.join(SRC, MAIN)
mods = sorted({f.removesuffix(".rs") for f in os.listdir(base)} - {"tests"}) if os.path.isdir(base) else []
mods = [m for m in mods if not m.endswith(".txt")]
def node(p):
    q = p.removesuffix(".rs").split("/")
    if q[0] != MAIN: return "(root)"
    if len(q) == 1: return "(root)"
    if q[1] != "tests": return q[1]
    if len(q) == 2: return "(root)"
    c = [m for m in mods if q[2] == m or q[2].startswith(m + "_")]
    return max(c, key=len) if c else "tests:" + q[2]
size, tsize = collections.Counter(), collections.Counter()
edges, tedges = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
rootuse = {}
for b, _, fs in os.walk(SRC):
    for f in fs:
        if not f.endswith(".rs"): continue
        p = os.path.relpath(os.path.join(b, f), SRC); s = open(os.path.join(b, f)).read(); n = node(p); t = is_test(p)
        k = s.find("#[cfg(test)]\nmod tests {")
        lib = s
        if not t and k >= 0: tsize[n] += s[k:].count("\n"); lib = s[:k]
        (tsize if t else size)[n] += lib.count("\n")
        body = re.sub(r"(?m)//.*$", "", s if t else lib)
        parts = p.removesuffix(".rs").split("/")
        # each use tree flattened: a::{b, c::{d}} -> a::b a::c::d
        def flat(txt):
            out = []
            def go(pre, x):
                x = x.strip()
                i = x.find("{")
                if i < 0:
                    for y in x.split(","): 
                        y = y.strip().split(" as ")[0]
                        if y: out.append(pre + y)
                    return
                depth = 0; cur = ""; items = []
                for ch in x:
                    if ch == "{": depth += 1
                    if ch == "}": depth -= 1
                    if ch == "," and depth == 0: items.append(cur); cur = ""; continue
                    cur += ch
                items.append(cur)
                for it in items:
                    it = it.strip()
                    j = it.find("{")
                    if j < 0: go(pre, it)
                    else: go(pre + it[:j], it[j+1:it.rfind("}")])
            go("", txt); return out
        refs = []
        for u in re.findall(r"(?s)\buse\s+([^;]+);", body): refs += flat(re.sub(r"\s+", " ", u))
        body2 = re.sub(r"(?s)\buse\s+[^;]+;", "", body)
        refs += re.findall(r"((?:\w+::)+\w+)", body2)
        for r in refs:
            q = [x.strip() for x in r.split("::")]
            if q[0] == "crate": a = q[1:]
            elif q[0] == "super":
                i = 0
                while i < len(q) and q[i] == "super": i += 1
                a = parts[:len(parts) - i] + q[i:]
            elif q[0] == "self": a = parts + q[1:]
            elif p == MAIN + ".rs" and q[0] in mods: a = [MAIN] + q
            else: continue
            if a[:1] != [MAIN]: continue
            if len(a) < 2 or not a[1]: continue
            m = a[1] if a[1] in mods else "(root)"
            if a[1] == "tests": m = node("/".join(a[:3]) + ".rs") if len(a) > 2 else "(root)"
            if m != n:
                (tedges if t else edges)[n][m] += 1
                if m == "(root)" and not t: rootuse.setdefault(n, set()).add(a[1])
allm = sorted(set(size) | set(tsize), key=lambda m: -(size[m] + tsize[m]))
for m in allm:
    L = ", ".join(f"{k}({v})" for k, v in edges[m].most_common())
    T = ", ".join(f"{k}({v})" for k, v in tedges[m].most_common() if k not in edges[m])
    print(f"{m}: lib {size[m]} test {tsize[m]} -> {L or '-'}" + (f"; tests-> {T}" if T else "") + (f"; root items: {' '.join(sorted(rootuse[m]))}" if m in rootuse else ""))
# knots, the root's own edges to the modules left out
sys.setrecursionlimit(10000)
idx, low, st, on, out, c = {}, {}, [], set(), [], [0]
def sc(v):
    idx[v] = low[v] = c[0]; c[0] += 1; st.append(v); on.add(v)
    for w in edges[v]:
        if w == "(root)": continue
        if w not in idx: sc(w); low[v] = min(low[v], low[w])
        elif w in on: low[v] = min(low[v], idx[w])
    if low[v] == idx[v]:
        k = []
        while True:
            w = st.pop(); on.discard(w); k.append(w)
            if w == v: break
        out.append(k)
for m in allm:
    if m != "(root)" and m not in idx: sc(m)
print("knots (the root left out):", [sorted(k) for k in out if len(k) > 1] or "none", f"total {sum(size.values())} lib {sum(tsize.values())} test")
