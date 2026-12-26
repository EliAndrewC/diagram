#!/usr/bin/env python3
"""494 T16: the module graph of l7r_shared and l7r_guard, read from the use-paths of their sources.
A module is a name directly under the crate's root, `guards::<name>` and `suite_tools::<name>` counted one level down.
For each: lines (test lines apart), the modules its library code names, those only its tests name, the crates naming it, and the
commits that touched it in the window. Then the strongly connected components of the library graph (modules no crate boundary can
part) and each module's depth over them.
Comments are dropped before reading, strings kept (a path in a string is rare and shows in the edges). Names reached by `super::`
are resolved against the file's own path. A #[cfg(test)] mod tests { } block at a file's end counts as test code.
usage: graph.py <repo root> <git dir to log, the same tree> <since> <out.json>"""
import collections, json, os, re, subprocess, sys
ROOT, GIT, SINCE, OUT = sys.argv[1:5]
NEST = ("guards", "suite_tools")
CR = {"l7r_shared": "rust/guard/shared/src", "l7r_guard": "rust/guard/src"}

def clean(s): return re.sub(r"(?m)(^|\s)//.*$", r"\1", s)

def parts_of(rel):  # a file's module path
    p = rel[:-3].split("/")
    if p[-1] == "mod": p = p[:-1]
    return [] if p in (["lib"], ["main"]) else p

def unit(p):
    if not p: return "(root)"
    if p[0] in NEST: return "::".join(p[:2]) if len(p) > 1 else p[0]
    return p[0]

def is_test(rel):
    return bool(re.search(r"(^|/)tests(/|\.rs$)|_tests\.rs$", rel))

def cut(s):  # (library text, test text)
    m = re.search(r"(?m)^#\[cfg\(test\)\]\s*\n(?:#\[[^\n]*\n)*mod \w+ \{", s)
    return (s[:m.start()], s[m.start():]) if m else (s, "")

def expand(s, head):
    """every path after `head::`, one level of braces (nested) opened, as lists of segments"""
    out = []
    for m in re.finditer(r"(?<![\w:])" + head + r"::", s):
        i = m.end()
        if s[i:i + 1] == "{":
            d, j = 1, i + 1
            while j < len(s) and d: d += {"{": 1, "}": -1}.get(s[j], 0); j += 1
            out += tree(s[i + 1:j - 1], [])
        else:
            t = re.match(r"(?:\w+::)*(\{)?", s[i:])
            pre = [x for x in t.group(0).rstrip("{").split("::") if x]
            if t.group(1):
                k = i + t.end(); d, j = 1, k
                while j < len(s) and d: d += {"{": 1, "}": -1}.get(s[j], 0); j += 1
                out += tree(s[k:j - 1], pre)
            else:
                last = re.match(r"\w+", s[i + t.end():])
                out.append(pre + ([last.group(0)] if last else []))
    return out

def tree(body, pre):
    out, d, cur = [], 0, ""
    for c in body + ",":
        if c == "," and d == 0:
            cur = cur.strip()
            if cur:
                m = re.match(r"((?:\w+::)*)\{(.*)\}$", cur, re.S)
                if m: out += tree(m.group(2), pre + [x for x in m.group(1).split("::") if x])
                else: out.append(pre + [x for x in re.split(r"::", cur.split(" as ")[0].strip()) if x])
            cur = ""; continue
        d += {"{": 1, "}": -1}.get(c, 0); cur += c
    return out

def supers(s, mp):
    out = []
    for m in re.finditer(r"(?<![\w:])((?:super::)+)", s):
        up = m.group(1).count("super"); base = mp[:len(mp) - up] if up <= len(mp) else []
        for p in expand(s[m.start():m.start() + 2000].replace(m.group(1), "SUP::", 1), "SUP")[:1]: out.append(base + p)
    return out

def sccs(g):
    idx, low, st, on, res, n = {}, {}, [], set(), [], [0]
    sys.setrecursionlimit(10000)
    def go(v):
        idx[v] = low[v] = n[0]; n[0] += 1; st.append(v); on.add(v)
        for w in g[v]:
            if w not in g: continue
            if w not in idx: go(w); low[v] = min(low[v], low[w])
            elif w in on: low[v] = min(low[v], idx[w])
        if low[v] == idx[v]:
            c = []
            while True:
                w = st.pop(); on.discard(w); c.append(w)
                if w == v: break
            res.append(sorted(c))
    for v in g:
        if v not in idx: go(v)
    return res

files = {}
for c, d in CR.items():
    for b, _, fs in os.walk(os.path.join(ROOT, d)):
        for f in fs:
            if f.endswith(".rs"):
                p = os.path.join(b, f); files[(c, os.path.relpath(p, os.path.join(ROOT, d)))] = open(p).read()
TESTDECL = set()  # (crate dir, module path) declared under #[cfg(test)]
def declared(base, rel, s):
    for m in re.finditer(r"#\[cfg\((?:all\()?test[^\n]*\]\s*(?://[^\n]*\n\s*)*(?:#\[[^\n]*\n\s*)*(?:pub(?:\([a-z]+\))? )?mod (\w+);", s):
        TESTDECL.add((base, tuple(parts_of(rel) + [m.group(1)])))
def under_test(base, rel):
    q = parts_of(rel)
    return any((base, tuple(q[:i])) in TESTDECL for i in range(1, len(q) + 1))
for (k, r), s in files.items(): declared(k, r, s)
def items(s):
    """top-level `#[cfg(test)]` fn/const/use/impl items lifted out of a library text: (kept, lifted)"""
    lifted = []
    def take(m): lifted.append(m.group(0)); return ""
    s = re.sub(r"(?ms)^#\[cfg\(test\)\]\n(?:#\[[^\n]*\n)*(?:pub(?:\([a-z]+\))? )?(?:fn|impl|struct|mod)\b[^\n]*\{\n.*?^\}\n", take, s)
    s = re.sub(r"(?ms)^#\[cfg\(test\)\]\n(?:pub(?:\([a-z]+\))? )?(?:use|const|static)\b.*?;\n", take, s)
    return s, "".join(lifted)
R = {}
EV = collections.defaultdict(set)
TE = collections.defaultdict(set)
for c in CR:
    mods = {unit(parts_of(r)) for (k, r) in files if k == c}
    loc, tloc = collections.Counter(), collections.Counter()
    lib, tst = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    sh_lib, sh_tst = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    root_items = collections.defaultdict(collections.Counter)
    for (k, r), s in files.items():
        if k != c: continue
        mp = parts_of(r); u = unit(mp); t = is_test(r) or under_test(c, r)
        a, b = (("", s) if t else cut(s))
        if not t: a, x = items(a); b = x + b
        loc[u] += a.count("\n"); tloc[u] += b.count("\n")
        for text, e, sh, inner in ((a, lib, sh_lib, 0), (b, tst, sh_tst, 0 if t else 1)):
            text = clean(text)
            own = mp + (["tests"] if inner else [])
            for p in expand(text, "crate") + supers(text, own):
                if c == "l7r_guard" and p[:1] in (["shared"], ["protocol"]):
                    sh[u][unit(p[1:] if p[0] == "shared" else p)] += 1; continue
                v = unit(p)
                if v not in mods:
                    root_items[u]["::".join(p[:2])] += 1; v = p[0] if p and p[0] in mods else "(root)"
                if v != u:
                    e[u][v] += 1
                    (EV if e is lib else TE)[c + " " + u + " -> " + v].add(r + " " + "::".join(p))
            if c == "l7r_guard":
                for p in expand(text, "l7r_shared"): sh[u][unit(p)] += 1
    g = {m: sorted(x for x in lib[m] if x != "(root)") for m in sorted(mods) if m != "(root)"}
    comp = sccs(g)
    R[c] = dict(modules={m: dict(lib=loc[m], test=tloc[m], uses={k: v for k, v in lib[m].items()}, test_uses=dict(tst[m]),
                shared=dict(sh_lib[m]), shared_test=dict(sh_tst[m]), root_items=dict(root_items[m])) for m in sorted(mods)}, sccs=[x for x in comp if len(x) > 1])
DP = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0]))  # crate -> full path named -> [lib, test]
use = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0]))
for b, ds, fs in os.walk(os.path.join(ROOT, "rust")):
    ds[:] = [d for d in ds if d not in ("target", "shared")]
    for f in fs:
        if not f.endswith(".rs"): continue
        p = os.path.join(b, f); rel = os.path.relpath(p, os.path.join(ROOT, "rust"))
        q = rel.split("/"); crate = q[2] if q[:2] == ["gate", "crates"] else q[0]
        a, t = ("", open(p).read()) if is_test(rel) or "/tests/" in rel else cut(open(p).read())
        for i, x in enumerate((a, t)):
            x = clean(x)
            ps = expand(x, "l7r_shared")
            if crate == "guard": ps += [y[1:] if y[0] == "shared" else y for y in expand(x, "crate") if y[:1] in (["shared"], ["protocol"])]
            for y in ps: use[unit(y)][crate][i] += 1; DP[crate]["::".join(y)][i] += 1
R["l7r_shared"]["dependents"] = {m: {k: v for k, v in d.items()} for m, d in use.items()}
for c, d in CR.items():
    log = subprocess.run(["git", "-C", GIT, "log", "--no-merges", "--since", SINCE, "--format=@%h", "--name-only", "--", d], capture_output=True, text=True, check=True).stdout
    n = collections.Counter(); cl = []
    for blk in log.split("@")[1:]:
        us = {unit(parts_of(l[len(d) + 1:])) for l in blk.split("\n")[1:] if l.startswith(d + "/") and l.endswith(".rs")}
        for u in us: n[u] += 1
        ls = {unit(parts_of(l[len(d) + 1:])) for l in blk.split("\n")[1:] if l.startswith(d + "/") and l.endswith(".rs") and not is_test(l) and not under_test(c, l[len(d) + 1:])}
        if us: cl.append([blk.split("\n")[0], sorted(ls)])  # the commit, the modules whose library files it touched
        if us: n["(any)"] += 1
    R[c]["commits"] = dict(n); R[c]["commit_list"] = cl
R["dep_paths"] = {k: dict(v) for k, v in DP.items()}
R["test_evidence"] = {k: sorted(v) for k, v in TE.items()}
R["evidence"] = {k: sorted(v) for k, v in EV.items()}
json.dump(R, open(OUT, "w"), indent=1)
