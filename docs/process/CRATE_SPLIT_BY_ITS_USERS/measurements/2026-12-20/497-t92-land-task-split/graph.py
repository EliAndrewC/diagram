#!/usr/bin/env python3
"""497 T92: the module graph of l7r_gate_land and l7r_gate_task, read by 494 T16's own reader of use-paths.
A module is a name directly under the crate's root (`land::` for the land crate). For each: library lines, test lines, the modules its
library code names (how many distinct paths), and those only its tests name; first each crate's import cycles.
usage: graph.py <repo> <out.json>"""
import collections, json, os, re, sys
ROOT, OUT = sys.argv[1:3]
src = open(f"{ROOT}/docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-18/494-t16-shared-guard-split/graph.py").read()
G = {"re": re, "collections": collections, "sys": sys, "os": os, "NEST": ()}
exec(src[src.index("def clean"):src.index("files = {}")], G)
clean, parts_of, cut, expand, supers, is_test, sccs = (G[k] for k in "clean parts_of cut expand supers is_test sccs".split())
VIS = r"(?:pub(?:\([^)]*\))? )?"


def items(s):
    lifted = []

    def take(m):
        lifted.append(m.group(0))
        return ""

    s = re.sub(r"(?ms)^#\[cfg\(test\)\]\n(?:#\[[^\n]*\n)*" + VIS + r"(?:fn|impl|struct|mod)\b[^\n]*\{\n.*?^\}\n", take, s)
    s = re.sub(r"(?ms)^#\[cfg\(test\)\]\n" + VIS + r"(?:use|const|static)\b.*?;\n", take, s)
    return s, "".join(lifted)


R = {}
for c, pre in (("land", ["land"]), ("task", [])):
    base = f"{ROOT}/rust/gate/crates/{c}/src"
    fs = {}
    for b, _, names in os.walk(base):
        for f in names:
            if f.endswith(".rs"):
                fs[os.path.relpath(os.path.join(b, f), base)] = open(os.path.join(b, f)).read()
    decl = set()
    for r, s in fs.items():
        for m in re.finditer(r"#\[cfg\((?:all\()?test[^\n]*\]\s*(?://[^\n]*\n\s*)*(?:#\[[^\n]*\n\s*)*" + VIS + r"mod (\w+);", s):
            decl.add(tuple(parts_of(r) + [m.group(1)]))

    def unit(p):
        p = p[len(pre):] if p[:len(pre)] == pre else p
        return p[0] if p else "(root)"

    mods = {unit(parts_of(r)) for r in fs}
    new = lambda: collections.defaultdict(lambda: collections.defaultdict(set))
    lib, tst, n = new(), new(), collections.defaultdict(lambda: [0, 0])
    for r, s in fs.items():
        mp = parts_of(r)
        u = unit(mp)
        t = is_test(r) or u == "take_tip" or any(tuple(mp[:i]) in decl for i in range(1, len(mp) + 1))
        a, b = ("", s) if t else cut(s)
        if not t:
            a, x = items(a)
            b = x + b
        n[u][0] += a.count("\n")
        n[u][1] += b.count("\n")
        for text, e, inner in ((a, lib, 0), (b, tst, 0 if t else 1)):
            text = clean(text)
            for p in expand(text, "crate") + supers(text, mp + (["tests"] if inner else [])):
                v = unit(p)
                v = v if v in mods else "(root)"
                if v != u:
                    e[u][v].add(r + " " + "::".join(p))
    plain = lambda g: {u: {v: sorted(x) for v, x in d.items()} for u, d in g.items()}
    R[c] = {"lines": n, "lib": plain(lib), "test": plain(tst)}
    g = {m: sorted(x for x in lib[m] if x != "(root)") for m in sorted(mods) if m != "(root)"}
    print("==", c, "cycles", [x for x in sccs(g) if len(x) > 1])
    for m in sorted(mods, key=lambda m: -sum(n[m])):
        said = " ".join(f"{v}({len(x)})" for v, x in sorted(lib[m].items()))
        only = " ".join(f"{v}({len(x)})" for v, x in sorted(tst[m].items()) if v not in lib[m])
        print(f"{n[m][0]:6}{n[m][1]:6} {m}: {said}   | tests: {only}")
json.dump(R, open(OUT, "w"), indent=1)
