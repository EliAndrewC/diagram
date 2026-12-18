# What is replayed: python3 -I pairs.py <scratch dir>, from the tree's root. Writes runs.tsv (each whole-crate test run of the window, its
# call's crates and its task's commit), reds-changes.tsv (each red's change and failing tests: B a builder's, from reds.tsv; T a tier's
# ejection) and <scratch>/todo.tsv (the distinct commit and crates pairs of both, replay.py's input).
import collections, glob, json, os, re, subprocess, sys
from datetime import datetime as D

R = os.path.dirname(os.path.abspath(__file__))
git = lambda *a: subprocess.run(["git", *a], capture_output=True, text=True).stdout
log = [l.split("\t") for l in git("log", "--all", "--no-merges", "--since=2026-12-13", "--format=%h\t%ct\t%s", "--", "rust/*.rs").splitlines()]
log = [x for x in log if not re.match(r"eject:|lane: (clippy|format)|chore", x[2])]
ts = lambda t: D.fromisoformat(t[:16] + ":00+00:00").timestamp()
wall = lambda e: (D.fromisoformat(e["t1"][:-1]) - D.fromisoformat(e["t0"][:-1])).total_seconds()


def commit(f, t, at):  # the task's first commit after the run, else its last before
    if not t:
        return ""
    c = [x for x in log if re.search(rf"\b{f}\b[^:]*\b{t}\b|\({f} {t}\)", x[2])]
    after = [x for x in c if int(x[1]) >= ts(at)]
    if after:
        return min(after, key=lambda x: int(x[1]))[0]
    return max(c, key=lambda x: int(x[1]))[0] if c else ""


calls, seen = collections.defaultdict(list), set()
for p in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    for l in open(p, errors="replace"):
        if '"builder-checks"' not in l or '"step":"test"' not in l:
            continue
        e = json.loads(l)
        k = (e["t0"], str(e["crates"]), e["clone"])
        if e.get("only") or not ("2026-12-17T21:00" <= e["t0"] < "2026-12-18T15:17") or "/.worktrees/b" not in e["clone"] or k in seen:
            continue
        seen.add(k)
        calls[(os.path.basename(p)[:3], e.get("task") or "", e["clone"][-2:], e["t0"])].append(e)
todo = set()
with open(f"{R}/runs.tsv", "w") as o:
    for (f, t, b, t0), v in sorted(calls.items(), key=lambda x: x[0][3]):
        cs, c = ",".join(sorted({c for e in v for c in e["crates"]})), commit(f, t, t0)
        todo.add((c, cs))
        for e in v:
            print(t0, f, t, b, e["crates"][0], round(wall(e), 2), e["code"], c, cs, sep="\t", file=o)
with open(f"{R}/reds-changes.tsv", "w") as o:
    for l in open(f"{R}/reds.tsv"):
        at, f, t, b, cr, how, n = l.rstrip("\n").split("\t")
        if n:
            c = commit(f, t, at)
            todo.add((c, cr))
            print("B", f"{at} {f} {t}", c, cr, n, sep="\t", file=o)
    ej = collections.defaultdict(set)
    for l in open("/diagram/.git/l7r-lane/lane.jsonl", errors="replace"):
        if '"event":"eject"' in l and '"why":"red"' in l:
            e = json.loads(l)
            ej[e["batch"]].add(e["change"][:10])
    for b, cs in ej.items():
        t = set()
        for p in glob.glob(f"/diagram/.git/l7r-lane/attempts/{b}*.log"):
            if re.fullmatch(rf"{b}([-.].*)?\.log", os.path.basename(p)):
                t |= set(re.findall(r"^---- (\S+) stdout ----", open(p, errors="replace").read(), re.M))
        for c in cs:
            if t and git("cat-file", "-t", c).strip() == "commit":
                todo.add((c, ""))
                print("T", b, c, "", ",".join(sorted(t)), sep="\t", file=o)
with open(f"{sys.argv[1]}/todo.tsv", "w") as o:
    for c, cs in sorted(todo):
        if c:
            print(c, cs, sep="\t", file=o)
