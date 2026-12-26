# 499 T99: l7r_gate_lane_batch's module graph - nodes: top modules, run's submodules and `run` (run.rs's own items)
import os, re, collections, sys
os.chdir(sys.argv[1])
RUN = set(n.removesuffix(".rs") for n in os.listdir("run"))
TOP = set(n.removesuffix(".rs") for n in os.listdir(".")) - {"lib"}
def mod_of(parts):
    if not parts: return "lib"
    if parts[0] == "run":
        return "run::" + parts[1] if len(parts) > 1 and parts[1] in RUN and parts[1] != "tests" else ("run::tests" if len(parts)>1 and parts[1]=="tests" else "run")
    return parts[0] if parts[0] in TOP else "lib"
def is_test(p): return bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))
def expand(body):
    # super::{a, b::c} -> super::a super::b::c (one level of braces)
    def rep(m): return " ".join(m.group(1)+x.strip() for x in m.group(2).split(",") if x.strip() and "{" not in x)
    for _ in range(2): body = re.sub(r"((?:(?:crate|super|self)::)(?:\w+::)*)\{([^{}]*)\}", rep, body)
    return body
edges = collections.defaultdict(collections.Counter); tedges = collections.defaultdict(set)
size = collections.Counter(); tsize = collections.Counter()
for b, _, fs in os.walk("."):
    for f in fs:
        if not f.endswith(".rs"): continue
        p = os.path.relpath(os.path.join(b, f)); parts = p.removesuffix(".rs").split("/")
        m = mod_of(parts); t = is_test(p); s = open(p).read(); body = s
        k = body.find("#[cfg(test)]\nmod tests {")
        if not t and k >= 0: tsize[m] += s[k:].count("\n"); body = s[:k]
        (tsize if t else size)[m] += body.count("\n")
        body = expand(re.sub(r"(?m)//.*$", "", body))
        refs = [x.split("::") for x in re.findall(r"crate::((?:\w+::)*\w+)", body)]
        for sups, rest in re.findall(r"\b((?:super::)+)((?:\w+::)*\w+)", body):
            n = sups.count("super"); base = parts[:-n] if n <= len(parts) else []
            refs.append(base + rest.split("::"))
        for sf in re.findall(r"\bself::((?:\w+::)*\w+)", body):
            refs.append(parts + sf.split("::"))
        # plain `mod x;` children are own; bare use of child names via `use x::...` inside a module: x is a submodule
        for r in refs:
            n = mod_of(r)
            if n != m and not (n == "run" and m.startswith("run::") and False):
                (tedges[m].add(n) if t else edges[m].update([n]))
mods = sorted(set(size)|set(tsize), key=lambda m: -(size[m]+tsize[m]))
for m in mods:
    print(f"{m}: lib {size[m]} test {tsize[m]} -> {dict(edges[m])}  tests-> {sorted(tedges[m]-set(edges[m]))}")
