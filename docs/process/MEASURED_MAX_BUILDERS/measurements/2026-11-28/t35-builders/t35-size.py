#!/usr/bin/env python3
"""461 T35 (FR-007): the size of what each hand-in carried, beside the per-task figures - the done commit's changed lines
(added + removed, `git show --numstat`), test lines (a path under tests/ or a tests.rs or test-*.sh) apart from the rest and from
prose (.md, .txt, .json under specs/ dev/ docs/), by the same rows as t35-analyze.py's brief-to-hand-in table.
    T35_UNTIL=2026-11-28T20:19:10Z python3 t35-size.py > size.txt"""
import datetime as D, json, os, statistics as st, subprocess
GIT = "/diagram/.clones/diagram-backlog/.git"
UNTIL = os.environ.get("T35_UNTIL", "2026-11-29T00:00:00Z")
ts = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
REG = [("A", ts("2026-11-26T20:52:00Z"), ts("2026-11-28T09:53:00Z")), ("C", ts("2026-11-28T16:00:00Z"), ts(UNTIL))]
holds, open_ = [], {}
for l in open(GIT + "/builder-pool.log"):
    e = json.loads(l); tree = e.get("tree", "").split("/")[-1]; t = ts(e["utc"]); ev = e["event"]
    if t >= ts(UNTIL) or ev == "lane" or tree.endswith("-land"):
        continue
    if ev in ("take", "make") or (ev == "adopt" and e.get("detail") != "free"):
        if tree in open_: open_[tree]["t1"] = t
        open_[tree] = dict(t0=t, t1=None, kind=None, done=None, commit=None); holds.append(open_[tree])
    elif ev == "brief" and tree in open_: open_[tree]["kind"] = e.get("kind")
    elif ev == "done" and tree in open_: open_[tree]["done"] = t; open_[tree]["commit"] = e.get("commit")
    elif ev in ("release", "landed", "discard") and tree in open_: open_[tree]["t1"] = t; del open_[tree]
for h in holds:
    if h["t1"] is None: h["t1"] = ts(UNTIL)
held = lambda t: sum(1 for h in holds if h["t0"] <= t < h["t1"])
def size(c):
    r = subprocess.run(["git", "--git-dir", GIT, "show", "--numstat", "--format=", c], capture_output=True, text=True)
    if r.returncode: return None
    test = code = prose = 0
    for line in r.stdout.splitlines():
        p = line.split("\t")
        if len(p) != 3 or p[0] == "-": continue
        n = int(p[0]) + int(p[1]); f = p[2]
        if f.endswith((".md", ".txt")) or f.startswith(("specs/", "dev/", "docs/")): prose += n
        elif "/tests/" in f or f.startswith("tests/") or f.endswith("tests.rs") or "/test-" in f: test += n
        else: code += n
    return test, code, prose
q = lambda v, p: sorted(v)[min(len(v) - 1, int(p * len(v)))]
d = lambda v: f"median {st.median(v):.0f}, 25th-75th {q(v, .25)}-{q(v, .75)}, largest {max(v)}" if v else "none"
print("regime | mean trees over the task's span | code tasks with a done commit readable | brief-to-hand-in min, median | non-test code lines | test lines | prose lines (specs, dev, docs)")
for name, a, b in REG:
    for lo, hi, lab in ((0, 2.5, "<=2.5"), (2.5, 3.5, "2.5-3.5"), (3.5, 9, ">3.5")):
        rows = []
        for h in holds:
            if not h["done"] or not h["commit"] or not (a <= h["t0"] < b) or h["kind"] in ("measurement", None): continue
            m = sum(held(h["t0"] + i * (h["done"] - h["t0"]) / 20) for i in range(20)) / 20
            if lo < m <= hi:
                s = size(h["commit"])
                if s: rows.append(((h["done"] - h["t0"]) / 60, s))
        if rows:
            print(f"{name} | {lab} | {len(rows)} | {st.median(r[0] for r in rows):.1f} | {d([r[1][1] for r in rows])} | {d([r[1][0] for r in rows])} | {d([r[1][2] for r in rows])}")
print("fix tasks only, every regime's warm hours (A and C): brief-to-hand-in minutes by non-test code lines of the hand-in")
rows = []
for h in holds:
    if h["done"] and h["commit"] and h["kind"] == "fix" and any(a <= h["t0"] < b for _, a, b in REG):
        s = size(h["commit"])
        if s: rows.append(((h["done"] - h["t0"]) / 60, s[1] + s[0]))
for lo, hi in ((0, 50), (50, 200), (200, 600), (600, 10**9)):
    v = [m for m, n in rows if lo <= n < hi]
    if v: print(f"  code + test lines {lo}-{hi if hi < 10**9 else 'up'}: n {len(v)}, median {st.median(v):.1f} min, 25th-75th {q(v, .25):.1f}-{q(v, .75):.1f}, largest {max(v):.1f}")
