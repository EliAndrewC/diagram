# 497 T93: l7r_queue's module graph - each module's lib and test lines and the modules its library (and tests alone) name
import os, re, collections, sys
ROOT = sys.argv[1]
os.chdir(ROOT)


def mod_of(p):
    q = p.removesuffix(".rs").split("/")
    if q[0] in ("builder_queue", "guards") and len(q) > 1:
        return q[0] + "::" + q[1]
    return q[0]


def is_test(p):
    return bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)", p))


edges = collections.defaultdict(collections.Counter)
tedges = collections.defaultdict(set)
size = collections.Counter()
tsize = collections.Counter()
for b, _, fs in os.walk("."):
    for f in fs:
        if not f.endswith(".rs"):
            continue
        p = os.path.relpath(os.path.join(b, f))
        s = open(p).read()
        m = mod_of(p)
        t = is_test(p)
        body = s
        k = body.find("#[cfg(test)]\nmod tests {")
        if not t and k >= 0:
            tsize[m] += s[k:].count("\n")
            body = s[:k]
        (tsize if t else size)[m] += body.count("\n")
        body = re.sub(r"(?m)//.*$", "", body)
        parts = p.removesuffix(".rs").split("/")
        refs = re.findall(r"crate::((?:\w+::)*\w+)", body)
        for sups, rest in re.findall(r"((?:super::)+)((?:\w+::)*\w+)", body):
            k = sups.count("super")
            base = parts[:-k] if k <= len(parts) else []
            refs.append("::".join(base + [rest]))
        for x in refs:
            n = mod_of(x.replace("::", "/") + ".rs")
            if n != m:
                (tedges[m].add(n) if t else edges[m].update([n]))
mods = sorted(set(size) | set(tsize), key=lambda m: -(size[m] + tsize[m]))
for m in mods:
    lib = sorted(k for k in edges[m] if k in size)
    tst = sorted(k for k in tedges[m] - set(edges[m]) if k in size)
    print(f"{m}: lib {size[m]} test {tsize[m]} -> {lib}  tests-> {tst}")
