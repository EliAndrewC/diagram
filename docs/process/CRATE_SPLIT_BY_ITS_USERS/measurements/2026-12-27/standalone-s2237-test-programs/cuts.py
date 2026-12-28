#!/usr/bin/env python3
# For each crate whose test program builders compiled most, the best cut in two and what it would have spared them (S2237).
#   python3 cuts.py <tree> <git dir> <from UTC> <to UTC> [most code lines of a small change, 10] [crates looked at, 20]
# Nothing is compiled. The modules' references to one another are read from the text; modules that all reach one another stay together
# (a knot), and the lower piece of a cut is closed under what it names. The tests go with the file they test, and what a test alone
# names is not held against a cut, so a cut found here is the best that could be hoped for.
# A cut spares the other piece's test program where a task's commit edited one piece alone: that piece's share of the crate's lines,
# times the seconds logged (`free`), and the same less FIXED seconds a compile that shrinking a crate does not take away (`net`),
# less the lower piece's lines at LIB seconds each 1,000 where the upper piece must be compiled over it or it is a crate more.
import collections, datetime, glob, json, os, re, subprocess, sys
tree, git, since, until = sys.argv[1:5]
most = int(sys.argv[5]) if len(sys.argv) > 5 else 10
top = int(sys.argv[6]) if len(sys.argv) > 6 else 20
FIXED, LIB = 1.0, 0.15

def sh(*a):
    return subprocess.run(a, capture_output=True, text=True, errors="replace").stdout

# crate name -> its directory
dirs = {}
for p in sh("git", "-C", tree, "ls-files", "rust").split("\n"):
    if p.endswith("Cargo.toml"):
        m = re.search(r'^name = "(l7r[\w-]*)"', open(os.path.join(tree, p)).read(), re.M)
        if m:
            dirs[m[1].replace("-", "_")] = os.path.dirname(p)

# each task's files edited and its code lines
log = sh("git", "--git-dir", git, "log", "staging", "develop", "--no-merges", "--since", since, "--until", until,
         "--format=%x01%s", "-p", "-U0", "--", "rust")
tasks = {}
for part in log.split("\x01")[1:]:
    head, _, diff = part.partition("\n")
    m = re.match(r"(?:standalone )?(?:(\d{3}) (T\d+)|(S\d+))\b", head)
    if not m:
        continue
    row = tasks.setdefault(m[3] or m[1] + " " + m[2], {"n": [0, 0], "files": set()})
    test, path = False, ""
    for line in diff.split("\n"):
        if line.startswith("diff --git"):
            path = line.split(" b/")[-1]
            test = "test" in path or not path.endswith(".rs")
            if path.endswith(".rs"):
                row["files"].add(path)
        elif line[:1] in "+-" and line[:3] not in ("+++", "---") and not test:
            body = line[1:].strip()
            if body and not body.startswith("//"):
                row["n"][line[0] == "+"] += 1

# (crate, task) -> compiles of its test program
spent, seen = collections.defaultdict(list), set()
allmin = 0.0
for p in glob.glob(git + "/l7r-events/*.jsonl"):
    for line in open(p, errors="replace"):
        if '"units"' not in line or '"step":"build"' not in line or line in seen:
            continue
        seen.add(line)
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if "/.worktrees/b" not in (e.get("clone") or "") or not since <= e["t0"] < until:
            continue
        t = e.get("task", "")
        t = t if re.match(r"S\d+$", t) else os.path.basename(p)[:3] + " " + t
        for u in e["units"]:
            if u.get("served") or not u.get("secs"):
                continue
            allmin += u["secs"] / 60
            c = u["crate"].replace("-", "_")
            if u["kind"].startswith("test-lib"):
                spent[c, t].append(u["secs"])

def graph(c):
    src = os.path.join(tree, dirs[c], "src")
    text, tests = {}, collections.Counter()
    for d, _, fs in os.walk(src):
        for f in fs:
            if f.endswith(".rs"):
                rel = os.path.relpath(os.path.join(d, f), src)[:-3]
                mod = tuple(x for x in rel.split("/") if x not in ("lib", "main"))
                body = open(os.path.join(d, f)).read()
                cut = next((i for i, x in enumerate(mod) if "test" in x), None)
                if cut is None:
                    text[mod] = re.sub(r"//.*", "", body)
                    tests[mod] += body.count("\n")
                else:
                    tests[mod[:cut]] += body.count("\n")
    def flat(prefix, rest):
        m = re.match(r"\s*\{(.*)\}\s*$", rest, re.S)
        if m:
            depth, cur, out = 0, "", []
            for ch in m[1] + ",":
                if ch == "," and depth == 0:
                    out += flat(prefix, cur) if cur.strip() else []
                    cur = ""
                else:
                    depth += (ch == "{") - (ch == "}")
                    cur += ch
            return out
        head, sep, tail = rest.strip().partition("::")
        if sep:
            return flat(prefix + (head.strip(),), tail)
        return [prefix + (head.split(" as ")[0].strip(),)]
    def absolute(mod, segs):
        if segs[0] == "crate":
            return segs[1:]
        if segs[0] == "self":
            return mod + segs[1:]
        n = 0
        while n < len(segs) and segs[n] == "super":
            n += 1
        if n:
            return mod[:len(mod) - n] + segs[n:]
        return mod + segs if mod + segs[:1] in text else None
    names, refs = {}, {m: set() for m in text}
    for mod, body in text.items():
        for vis in re.finditer(r"\buse\s+([^;]+);", body):
            for segs in flat((), vis[1]):
                a = absolute(mod, segs)
                if a:
                    names[mod, segs[-1]] = a
                    refs[mod].add(a)
        for m in re.finditer(r"\b[a-z_]\w*(?:::\w+)+", re.sub(r"\buse\s+[^;]+;", "", body)):
            segs = tuple(m[0].split("::"))
            a = absolute(mod, segs)
            if a:
                refs[mod].add(a)
    def home(a, depth=0):
        k = len(a)
        while k and a[:k] not in text:
            k -= 1
        mod = a[:k]
        if depth < 6 and k < len(a) and (mod, a[k]) in names:
            return home(names[mod, a[k]] + a[k + 1:], depth + 1)
        return mod
    return {m: {home(a) for a in r} - {m} for m, r in refs.items()}, {m: tests[m] for m in text}

def closures(g):
    out = {}
    for m in g:
        done, todo = {m}, [m]
        while todo:
            for n in g[todo.pop()]:
                if n in g and n not in done:
                    done.add(n)
                    todo.append(n)
        out[m] = frozenset(done)
    return out

cost = collections.Counter()
small_cost = collections.Counter()
for (c, t), s in spent.items():
    if t in tasks and any(f.startswith(dirs.get(c, "?") + "/src/") for f in tasks[t]["files"]):
        cost[c] += sum(s)
        small_cost[c] += sum(s) if 1 <= max(tasks[t]["n"]) <= most else 0
print(f"{since} to {until}: builders' compiles {allmin:.0f} crate-minutes; the changed crates' test programs {sum(cost.values()) / 60:.0f}, in small changes {sum(small_cost.values()) / 60:.0f}")
print("minutes: all changes, small ones; the crate's lines and its largest knot; the best cut's lower piece, lines; spared free and net, all and small")
for c, _ in cost.most_common(top):
    g, lines = graph(c)
    total = sum(lines.values()) or 1
    cl = closures(g)
    knot = max(sum(lines[n] for n in cl[m] if m in cl[n]) for m in g)
    src = dirs[c] + "/src/"
    runs = []
    for (k, t), s in spent.items():
        if k != c or t not in tasks:
            continue
        touched = set()
        for f in tasks[t]["files"]:
            if f.startswith(src):
                mod = tuple(x for x in f[len(src):-3].split("/") if x not in ("lib", "main"))
                cut = next((i for i, x in enumerate(mod) if "test" in x), len(mod))
                mod = mod[:cut]
                while mod and mod not in g:
                    mod = mod[:-1]
                touched.add(mod)
        if touched:
            runs.append((touched, s, 1 <= max(tasks[t]["n"]) <= most))
    def spared(low, only_small, net):
        share = sum(lines[m] for m in low) / total
        got = 0.0
        for touched, s, small in runs:
            if only_small and not small:
                continue
            inlow, inhigh = touched & low, touched - low
            for x in s:
                body = max(x - FIXED, 0) if net else x
                if inlow and inhigh:
                    got -= FIXED if net else 0
                elif inlow:
                    got += body * (1 - share)
                else:
                    got += body * share - (total * share / 1000 * LIB if net else 0)
        return got / 60
    best = frozenset()
    options = set(cl.values())
    while True:
        cand = max((best | o for o in options if len(best | o) < len(g)), key=lambda l: spared(l, False, False), default=best)
        if spared(cand, False, False) <= spared(best, False, False) + 1e-9:
            break
        best = cand
    low = sum(lines[m] for m in best)
    print(f"{cost[c] / 60:6.1f} {small_cost[c] / 60:6.1f}  {total:6d} {knot:6d}  {low:6d}  free {spared(best, False, False):5.1f} {spared(best, True, False):5.1f}  net {spared(best, False, True):5.1f} {spared(best, True, True):5.1f}  {c}: "
          + " ".join(sorted("::".join(m) or "lib" for m in best)))
