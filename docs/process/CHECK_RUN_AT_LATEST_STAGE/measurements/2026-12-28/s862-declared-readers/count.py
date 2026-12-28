# The faults a run of the declared readers of a changed file would have caught, and what it would cost builders.
# python3 -I count.py <tree> <since, reds> <since, commits>
import collections, json, re, subprocess, sys, tomllib

T, SINCE, COMMITS = sys.argv[1:4]


def g(*a):
    return subprocess.run(["git", "-C", T, *a], capture_output=True, text=True).stdout


cr = {}
for m in g("ls-files", "rust/**Cargo.toml").split():
    if "fixture" in m:
        continue
    t = tomllib.load(open(f"{T}/{m}", "rb"))
    if "package" in t:
        l = t["package"].get("metadata", {}).get("l7r", {})
        cr[m[:-10]] = (l.get("reads", []), l.get("readers", []))
dirs = sorted(cr, key=len, reverse=True)


def own(f):
    return next((d for d in dirs if f.startswith(d)), None)


def hit(r, f):
    return r == "." or f == r or (r.endswith("/") and f.startswith(r))


print("== reds: repair, the change put out or named, the red crate it did not touch, the read files it moved")
n = 0
for line in open("/diagram/.git/l7r-lane/repairs.jsonl"):
    r = json.loads(line)
    if r["utc"] < SINCE or not r.get("ejected"):
        continue
    n += 1
    try:
        log = open(re.sub(r" .*", "", r.get("attempt", "")), errors="replace").read()
    except OSError:
        log = ""
    red = {c + "/" for c in re.findall(r'AGAIN \{"crate":"([^"]+)"', log)}
    red |= {c + "/" for c in re.findall(r"rust-checks: test on (\S+?): test result: FAILED", log)}
    red |= {u.split()[0] + "/" for u in r["units"] if u.endswith(" test") and not u.split()[0].endswith(".rs")}
    tests = sorted(set(re.findall(r'"failed":\["([^"]+)"', log)) | set(re.findall(r"^test (\S+) \.\.\. FAILED", log, re.M)))
    for e in r["ejected"]:
        fs = [f for f in g("show", "--format=", "--name-only", "--no-renames", "-m", "--first-parent", e).split("\n") if f and not f.startswith("specs/")]
        mine = {own(f) for f in fs if f.startswith("rust/")} - {None}
        for c in sorted(red - mine):
            w = sorted({f for f in fs for x in cr.get(c, ([], []))[0] if hit(x, f)})
            if w:
                print(r["utc"][:16], r["repair"], r["batch"], e[:8], ",".join(r["tasks"]), c, "whole-tree" if "." in cr[c][0] else "named", w[:4], "own crates", len(mine), tests[:4])
print(n, "repairs naming a change")

print("== cost: commits of tasks that changed a crate, the crates they did not touch that declare a named read they moved")
N = 0
G = collections.defaultdict(lambda: [0, 0, collections.Counter()])
for c in g("log", "--no-merges", "--since=" + COMMITS, "--format=@%h %s", "--name-only", "refs/heads/develop").split("\n@"):
    h, *fs = c.lstrip("@").split("\n")
    fs = [f for f in fs if f and not f.startswith("specs/")]
    if not re.match(r"\w+ (S\d+|\d+ T\d+)", h) or "filed from" in h or not fs:
        continue
    N += 1
    mine = {own(f) for f in fs if f.startswith("rust/")} - {None}
    if not mine:
        continue
    owed = {}
    for d, (reads, _) in cr.items():
        if d in mine:
            continue
        w = {f for f in fs for r in reads if r != "." and hit(r, f)}
        if w:
            owed[d] = w
    for k, keep in (("any file", lambda f: True), ("any but documents and settings", lambda f: not f.startswith((".", "docs/", "map-data/", "research/")))):
        add = {d for d, w in owed.items() if any(keep(f) for f in w)}
        if add:
            G[k][0] += 1
            G[k][1] += len(add)
            G[k][2].update(add)
print(N, "commits")
for k, (a, b, c) in G.items():
    print(k, "- commits owing:", a, "crate runs:", b)
    print("   ", [(x, n, len(cr[x][1])) for x, n in c.most_common(20)])
