# 499 T91: l7r_gate_checks's module graph - each module under checks/ with its lib and test lines and the modules its library (and tests alone) name
# usage: graph.py <crate src dir>
import os, re, collections, sys
os.chdir(sys.argv[1])
TOP = set(n.removesuffix(".rs") for n in os.listdir("checks"))


def mod_of(parts):
    if parts and parts[0] == "checks":
        return parts[1] if len(parts) > 1 and parts[1] in TOP else "checks"
    return parts[0] if parts else "lib"


def is_test(p):
    return bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))


edges = collections.defaultdict(set)
tedges = collections.defaultdict(set)
size = collections.Counter()
tsize = collections.Counter()
for b, _, fs in os.walk("."):
    for f in fs:
        if not f.endswith(".rs"):
            continue
        p = os.path.relpath(os.path.join(b, f))
        parts = p.removesuffix(".rs").split("/")
        m = mod_of(parts)
        t = is_test(p)
        s = open(p).read()
        body = s
        k = body.find("#[cfg(test)]\nmod tests {")
        if not t and k >= 0:
            tsize[m] += s[k:].count("\n")
            body = s[:k]
        (tsize if t else size)[m] += body.count("\n")
        body = re.sub(r"(?m)//.*$", "", body)
        refs = [x.split("::") for x in re.findall(r"crate::((?:\w+::)*\w+)", body)]
        for sups, rest in re.findall(r"((?:super::)+)((?:\w+::)*\w+)", body):
            n = sups.count("super")
            here = parts if parts[-1] not in ("mod",) else parts[:-1]
            base = here[:-n] if n <= len(here) else []
            refs.append(base + rest.split("::"))
        for r in refs:
            n = mod_of(r)
            if n != m:
                (tedges if t else edges)[m].add(n)
mods = sorted(set(size) | set(tsize), key=lambda m: -(size[m] + tsize[m]))
for m in mods:
    lib = sorted(edges[m])
    tst = sorted(tedges[m] - edges[m])
    print(f"{m}: lib {size[m]} test {tsize[m]} -> {lib}  tests-> {tst}")
