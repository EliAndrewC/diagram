#!/usr/bin/env python3
# The speed-ups landed in a window, held to "how many crates are built on the crate changed or newly depended on" (S2393). Reads git and the
# task files alone; compiles nothing, writes nothing.
#   python3 crate_users.py <tree> <since UTC> <until UTC> [<line, default 25>]
import collections, re, subprocess, sys
tree, since, until = sys.argv[1:4]
LINE = int(sys.argv[4]) if len(sys.argv) > 4 else 25
def git(*a):
    return subprocess.run(["git", "-C", tree, *a], capture_output=True, text=True, errors="replace").stdout
def graph(rev):
    """dir -> name, name -> what its library names (optional too: a test build turns those on), name -> what its tests name"""
    dirs, on, tests = {}, collections.defaultdict(set), collections.defaultdict(set)
    table = ""
    for line in git("grep", "-E", r"^(\[|[A-Za-z0-9_-]+ *[=.])", rev, "--", "rust/**/Cargo.toml").splitlines():
        path, text = line[len(rev) + 1:].split(":", 1)
        d = path[: -len("Cargo.toml")]
        if text.startswith("["):
            table = text.strip(); continue
        key, _, val = re.match(r"([\w-]+)\s*([=.])(.*)", text).groups()
        if table == "[package]" and key == "name":
            dirs[d] = val.strip().strip('"')
        elif table in ("[dependencies]", "[dev-dependencies]") and d in dirs:
            (on if table == "[dependencies]" else tests)[dirs[d]].add(key)
    ours = set(dirs.values())
    for g in (on, tests):
        for c in g: g[c] &= ours
    return dirs, on, tests
def above(g, crate):
    """the crates compiled again for a change of `crate`: whose library stands on it, or whose tests do"""
    _, on, tests = g
    lib, todo = set(), [crate]
    while todo:
        x = todo.pop()
        for c, d in on.items():
            if x in d and c not in lib: lib.add(c); todo.append(c)
    return (lib | {c for c, d in tests.items() if d & (lib | {crate})}) - {crate}
memo = {}
def at(rev):
    tip = git("rev-parse", rev + ":rust").strip()
    if tip not in memo: memo[tip] = graph(rev)
    return memo[tip]
def home(dirs, f):
    held = [d for d in dirs if f.startswith(d)]
    return dirs[max(held, key=len)] if held else None
speed = {}
for f in git("grep", "-lE", "^(type:.*Speed-up|perf: yes)", "--", "specs").split():
    head = open(f"{tree}/{f}").read().split("\n---")[0]
    m = re.search(r"^id: (\S+)", head, re.M)
    if m and not re.search(r"^type:.*Measurement", head, re.M): speed[m[1]] = f
def ids(subject):
    got = set(re.findall(r"\bS\d+\b", subject))
    got |= {f"F{a}.T{b}" for a, b in re.findall(r"\bF?(\d{3})[ .-]T(\d+)\b", subject)}
    return got
rows = {}
for line in git("log", "--no-merges", "--since", since, "--until", until, "--format=%H %cI %s").splitlines():
    h, when, subject = line.split(" ", 2)
    if "filed from" in subject or subject.startswith("file-staged"): continue
    lead = ids(subject.split(":")[0]) or ids(subject)
    for t in lead & set(speed):
        files = [f for f in git("show", "--format=", "--name-only", h, "--", "rust").split() if f.endswith((".rs", "Cargo.toml"))]
        src = [f for f in files if f.endswith(".rs")]
        if not src: continue
        now, was = at(h), at(h + "^")
        # a file that tests alone read is compiled into no library
        lib = {home(now[0], f) for f in src if not re.search(r"/tests?(/|\.rs)|_tests?\.rs", f)} - {None}
        n = {c: len(above(now, c)) for c in lib}
        new = {}
        for c in set(now[0].values()):
            gained = above(now, c) - above(was, c) - (set(now[0].values()) - set(was[0].values()))
            if gained and c in was[0].values(): new[c] = len(gained)
        r = rows.setdefault(t, {"when": when, "edit": {}, "new": {}})
        r["edit"].update(n); r["new"].update(new)
top = lambda d: max(d.items(), key=lambda x: x[1]) if d else ("-", 0)
print(f"{len(rows)} speed-ups changed Rust from {since} to {until}; crates now: {len(set(at('HEAD')[0].values()))}")
for name in ("edit", "new"):
    v = sorted(top(r[name])[1] for r in rows.values())
    print(name, "past a line:", {k: sum(x >= k for x in v) for k in (1, 5, 10, 15, 20, 25, 30, 40, 50, 60)})
print("\ntask    crate changed, crates on it | crate newly stood on, crates that newly do")
for t, r in sorted(rows.items(), key=lambda x: -max(top(x[1]["edit"])[1], top(x[1]["new"])[1])):
    if max(top(r["edit"])[1], top(r["new"])[1]) >= LINE:
        more = sorted(r["edit"].items(), key=lambda x: -x[1])[:4]
        print(t, r["when"][:16], ", ".join(f"{c} {k}" for c, k in more), "|", ", ".join(f"{c} {k}" for c, k in sorted(r["new"].items(), key=lambda x: -x[1])[:3]) or "-")
