# 519 T23: the workspace read as crates and modules, for graph.py and replay.py beside it. Nothing is compiled.
# A crate's library names are read with comments and tests out; a top-level module of base, lane and queue is `l7r_<crate>::<module>`.
import collections, glob, os, re, subprocess
SHARED = ("l7r_base", "l7r_lane", "l7r_queue")
is_test = lambda p: bool(re.search(r"(^|/)tests?(/|\.rs$)|_tests?(/|\.rs$)|testkit", p))
strip = lambda s: re.sub(r"(?m)//.*$", "", s)
O2 = {"l7r_guard", "l7r_guard_run_state", "l7r_guard_command_rules", "l7r_guard_upkeep", "l7r_guard_session", "l7r_guard_tree_rules", "l7r_guard_builders", "l7r_guard_questions"}
sec = lambda c, n: (12.06 + 4.154 * n / 1000) if c in O2 else (0.95 + 0.980 * n / 1000)      # 501 T90's fit

def load(tree):
    crates = {}
    for m in glob.glob(tree + "/rust/**/Cargo.toml", recursive=True):
        if "/target/" in m: continue
        t = open(m).read(); nm = re.search(r'(?m)^name\s*=\s*"([^"]+)"', t)
        if not nm or "[package]" not in t: continue
        d = os.path.dirname(m)
        src = {os.path.relpath(os.path.join(b, f), d + "/src"): open(os.path.join(b, f)).read()
               for b, _, fs in os.walk(d + "/src") for f in fs if f.endswith(".rs")}
        head, _, dev = t.partition("[dev-dependencies]")
        crates[nm.group(1)] = dict(dir=os.path.relpath(d, tree), deps=set(re.findall(r"(?m)^(l7r_\w+)\s*=", head)) - {nm.group(1)},
                                   kit=bool(re.search(r"(?m)^l7r_base.*test-env", dev)), src=src,
                                   mods={p.removesuffix(".rs") for p in src})
    return crates

def lib_text(p, s):
    k = s.find("#[cfg(test)]\nmod tests {")
    return s[:k] if k >= 0 else s

def names(text):
    # the use trees a source holds, flattened to (path, the name it goes by), and every other path it writes
    text = strip(text); uses = []
    def go(pre, x):
        depth, cur, items = 0, "", []
        for ch in x:
            depth += (ch == "{") - (ch == "}")
            if ch == "," and depth == 0: items.append(cur); cur = ""
            else: cur += ch
        for it in items + [cur]:
            it = it.strip(); j = it.find("{")
            if j >= 0: go(pre + it[:j].strip(), it[j + 1:it.rfind("}")]); continue
            if not it: continue
            path, _, by = (pre + it).partition(" as "); path = path.strip().removesuffix("::self")
            uses.append((path, by.strip() or path.split("::")[-1]))
    for u in re.findall(r"(?s)\buse\s+([^;]+);", text): go("", re.sub(r"\s+", " ", u))
    return uses, re.findall(r"((?:\w+::)+\w+)", re.sub(r"(?s)\buse\s+[^;]+;", "", text))

def paths(crates, crate, p, s):
    # the paths a file names, each as (crate, [module, ...]): `crate::`, `super::`, a child module and a `use`d name all followed.
    # a `use` of a module itself counts only by what is then named through it
    parts = [] if p in ("lib.rs", "main.rs") else p.removesuffix(".rs").split("/")
    mods = lambda c: crates[c]["mods"]
    def whole(q):
        if q[0].startswith("l7r_"): return q
        if q[0] == "crate": return [crate] + q[1:]
        if q[0] == "super":
            n = next((i for i, x in enumerate(q) if x != "super"), len(q)); return [crate] + parts[:max(0, len(parts) - n)] + q[n:]
        if "/".join(parts + q[:1]) in mods(crate): return [crate] + parts + q
        return None
    uses, others = names(s); by = {}
    for path, name in uses:
        w = whole(path.split("::"))
        if not w: continue
        by[name] = w
        if w[0] not in crates or "/".join(w[1:]) not in mods(w[0]): yield w[0], w[1:]
    for path in others:
        q = path.split("::"); w = by[q[0]] + q[1:] if q[0] in by else whole(q)
        if w: yield w[0], w[1:]

def commits(git, since, rev, crates):
    out = subprocess.run(["git", "-C", git, "log", "--no-merges", "--since", since, "--format=@%h", "--name-only", rev, "--", "rust/"],
                         capture_output=True, text=True, check=True).stdout
    dirs = sorted(((v["dir"] + "/src/", c) for c, v in crates.items()), key=lambda x: -len(x[0]))
    def home(p):                                              # a file whose crate was split since is the one crate's that holds its path now
        at = next(((c, p[len(d):]) for d, c in dirs if p.startswith(d)), None)
        if (at and at[1] in crates[at[0]]["src"]) or "/src/" not in p: return at
        now = [c for c in crates if p.split("/src/", 1)[1] in crates[c]["src"]]
        return (now[0], p.split("/src/", 1)[1]) if len(now) == 1 else at
    rows = [(b.split("\n")[0], [h for h in map(home, [p for p in b.split("\n")[1:] if p.endswith(".rs")]) if h]) for b in out.split("@")[1:]]
    return [r for r in rows if r[1]]

def code_commits(git, since, rev):
    # the commits whose .rs changes are more than whole-line comments and blank lines
    out = subprocess.run(["git", "-C", git, "log", "--no-merges", "--since", since, "--format=@@%h", "-p", "-U0", "-M", rev, "--", "rust/*.rs"],
                         capture_output=True, text=True, errors="replace", check=True).stdout
    return {b.split("\n", 1)[0] for b in re.split(r"(?m)^@@(?=[0-9a-f]+$)", out)[1:]
            if any(re.match(r"[+-](?![+-][+-] )\s*(?!//)\S", x) for x in b.split("\n"))}

def each_of(crates, c):
    # every module its own piece: a top-level one, and in the queue one level deeper
    deep = lambda m: "/".join(m.split("/")[:2]) if c == "l7r_queue" and m.split("/")[0] in ("builder_queue", "handout") else m.split("/")[0]
    return sorted({deep(m) for m in crates[c]["mods"] if not is_test(m + ".rs")} - {"lib"})
