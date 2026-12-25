# 489 T84: each `take-main` line since 2026-12-08, the commits main held that the staging side lacked read as COPIES (the same author,
# author time and subject stand on the staging side: a pick keeps all three) or main's OWN. Read-only git. Run: python3 classify.py
import collections
import json
import re
import subprocess

ROOT = "/diagram"


def g(*a):
    p = subprocess.run(["git", "-C", ROOT, *a], capture_output=True, text=True, errors="replace")
    return p.returncode, p.stdout


def commits(span):
    out = g("log", "--no-merges", "--format=%H%x00%an%x00%at%x00%s", span)[1]
    return [x.split("\0") for x in out.splitlines()]


def lines(name):
    return [json.loads(x) for x in open(f"{ROOT}/.git/l7r-lane/{name}")]


repairs = {v["repair"]: v for v in lines("repairs.jsonl") if v.get("repair") and "attempt" in v and v["utc"] >= "2026-12-08"}
lane = lines("lane.jsonl")
rows = []
last_out = []
for v in lane:
    if v["event"] == "push" and v.get("code") == 0:
        last_out.append((v["utc"], v["batch"]))
    if v["event"] != "take-main" or v["utc"] < "2026-12-08":
        continue
    main, conflict = v["main"], "conflict" in v
    if conflict:
        m = re.search(r"into staging ([0-9a-f]+)", repairs.get(v["repair"], {}).get("attempt", ""))
        side = m.group(1) if m else ""
    else:
        side = v["to"] + "^1"
    if not side or g("cat-file", "-e", side + "^{commit}")[0] or g("cat-file", "-e", main + "^{commit}")[0]:
        rows.append((v["utc"], conflict, v.get("repair"), "gone", 0, 0, []))
        continue
    mains = commits(f"{side}..{main}")
    sides = {tuple(x[1:]) for x in commits(f"{main}..{side}")}
    own = [x for x in mains if tuple(x[1:]) not in sides]
    n, twins = len(mains), len(mains) - len(own)
    kind = "nothing" if not n else "no copies" if not twins else "all copies" if not own else "copies and own"
    rows.append((v["utc"], conflict, v.get("repair"), kind, n, twins, [(x[0][:10], x[3][:130]) for x in own]))
for (c, k), n in sorted(collections.Counter((r[1], r[3]) for r in rows).items()):
    print("conflict" if c else "clean   ", k, n)
for r in rows:
    if r[1]:
        print(r[0], r[2], r[3], f"{r[5]} of {r[4]} copies")
        for u in r[6][:8]:
            print("     own", *u)
