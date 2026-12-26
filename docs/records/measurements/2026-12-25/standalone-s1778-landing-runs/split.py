"""Split each landing run of two windows by its steps: python3 split.py <git common dir> <rows.tsv>.

A run is a `run` line of l7r-lane/lane.jsonl with no tier; its steps are the `Phase` lines of l7r-events whose clone is the
landing tree and which start inside it. A line that is no JSON object, or lacks a field read here, is counted and skipped.
"""
import collections, glob, json, os, statistics as st, sys
from datetime import datetime as D

GIT, OUT = sys.argv[1:3]
WINDOWS = {"then": ("2026-11-28", "2026-12-02"), "now": ("2026-12-18", "2026-12-26")}
TREES = ("/diagram/.clones/diagram-backlog-land", "/diagram/.worktrees/land")
ts = lambda s: D.fromisoformat(s).timestamp()

def side(utc):
    return next((n for n, (a, b) in WINDOWS.items() if a <= utc < b), None)

def merge(iv):
    out = []
    for a, b in sorted(iv):
        if out and a <= out[-1][1]: out[-1][1] = max(out[-1][1], b)
        else: out.append([a, b])
    return out

def length(iv): return sum(b - a for a, b in merge(iv))

def both(x, y):
    return [(max(a, c), min(b, d)) for a, b in merge(x) for c, d in merge(y) if max(a, c) < min(b, d)]

runs, bad = [], 0
for line in open(f"{GIT}/l7r-lane/lane.jsonl"):
    r = json.loads(line)
    if r["event"] == "run" and r.get("tier") is None and side(r["utc"]):
        end = ts(r["utc"])
        runs.append(dict(name=os.path.basename(r["attempt"])[:-4], side=side(r["utc"]), day=r["utc"][:10], code=r["code"],
                         minutes=r["minutes"], a=end - 60 * r["minutes"], b=end, ph=collections.defaultdict(list)))
runs.sort(key=lambda r: r["a"])
seen = set()
for f in glob.glob(f"{GIT}/l7r-events/*.jsonl"):
    for line in open(f, errors="replace"):
        if '"ev":"Phase"' not in line or not any(t in line for t in TREES): continue
        try:
            d = json.loads(line)
            if d["ev"] != "Phase" or d["clone"] not in TREES or d["src"] == "map": continue
            a, b = ts(d["t0"]), ts(d["t1"])
            key = (d["src"], d["step"], d["t0"], d["t1"], d.get("name"), str(d.get("crates")))
        except (ValueError, KeyError, TypeError):
            bad += 1
            continue
        if key in seen: continue
        seen.add(key)
        # 5 s of slack: a gate step's own times are whole seconds.
        for r in runs:
            if r["a"] - 5 <= a <= r["b"] + 5:
                r["ph"][d["src"] + "/" + d["step"]].append((a, min(b, r["b"] + 5), d))
                break

COLS = ("name side day code minutes gated static lint cover lint_alone cover_alone last lint_n cover_n lint_wait cover_wait hooks inert "
        "preflight tools_out wait_out cheap push covered lint_crates cover_crates lint_units cover_units").split()
def row(r):
    g = lambda k: [(a, b) for a, b, _ in r["ph"][k]]
    static = g("gate/static")
    lint, cov = g("rust/lint"), g("rust/cover-build") + g("rust/cover-run")
    waits = g("rust/slot-wait")
    lint, cov = both(lint, static), both(cov, static)
    gate = [iv for k in r["ph"] if k.startswith("gate/") for iv in g(k)]
    crates = lambda k: {c for _, _, d in r["ph"][k] for c in d.get("crates", [])}
    units = lambda k: sum(d.get("compiled") or 0 for _, _, d in r["ph"][k])
    everything = [iv for k in r["ph"] for iv in g(k)]
    both_lc = length(both(lint, cov))
    lw = [w for w in waits if both([w], lint) and not both([w], cov)]
    cw = [w for w in waits if both([w], cov) and not both([w], lint)]
    out = dict(name=r["name"], side=r["side"], day=r["day"], code=r["code"], minutes=r["minutes"], gated=int(bool(static)),
        static=length(static), lint=length(lint), cover=length(cov), lint_alone=length(lint) - both_lc, cover_alone=length(cov) - both_lc,
        last="-" if not lint or not cov else "lint" if max(b for _, b in lint) > max(b for _, b in cov) else "cover",
        lint_n=len(g("rust/lint")), cover_n=len(g("rust/cover-build")), lint_wait=length(lw), cover_wait=length(cw),
        hooks=length(g("gate/hooks-test")), inert=length(g("gate/counters-inert")), preflight=length(g("gate/preflight")),
        tools_out=length(g("rust/tool-build")) - length(both(g("rust/tool-build"), gate)),
        wait_out=length(waits) - length(both(waits, gate)),
        cheap=length(g("land/cheap")), push=length(g("land/push")), covered=length(both(everything, [(r["a"], r["b"])])),
        lint_crates=len(crates("rust/lint")), cover_crates=len(crates("rust/cover-build")),
        lint_units=units("rust/lint"), cover_units=units("rust/cover-build"))
    return {k: round(v, 1) if isinstance(v, float) else v for k, v in out.items()}

rows = [row(r) for r in runs]
with open(OUT, "w") as f:
    f.write("\t".join(COLS) + "\n" + "".join("\t".join(str(x[c]) for c in COLS) + "\n" for x in rows))
q = lambda v, p: sorted(v)[min(len(v) - 1, int(p * len(v)))] if v else 0
print("lines skipped", bad)
for s in WINDOWS:
    for g in (0, 1):
        x = [r for r in rows if r["side"] == s and r["gated"] == g]
        print(f"\n== {s}, {'reached the gate' if g else 'ended before the gate'}: {len(x)} runs; minutes sum {sum(r['minutes'] for r in x):.0f}"
              f" median {st.median(r['minutes'] for r in x):.1f} p90 {q([r['minutes'] for r in x], .9):.1f}; last to end in static "
              f"{collections.Counter(r['last'] for r in x).most_common()}")
        for c in COLS[6:]:
            if c == "last": continue
            v = [r[c] for r in x]
            print(f"  {c:12} median {st.median(v):8.1f}  mean {sum(v)/len(v):8.1f}  p90 {q(v,.9):8.1f}  max {max(v):8.1f}  sum {sum(v):9.0f}  runs>0 {sum(a>0 for a in v)}")
    L = [(r, d, b - a) for r in runs if r["side"] == s for a, b, d in r["ph"]["rust/lint"]]
    C = [(r, d, b - a) for r in runs if r["side"] == s for a, b, d in r["ph"]["rust/cover-build"]]
    for n, z in (("lint call", L), ("cover-build call", C)):
        v = [t for *_, t in z]; k = sum(len(d.get("crates", [])) for _, d, _ in z)
        print(f"  {n}: {len(v)} calls, {k} crates, sum {sum(v):.0f} s, median {st.median(v):.1f}, seconds a crate {sum(v)/max(k,1):.1f}, "
              f"units {sum(d.get('compiled') or 0 for _, d, _ in z)}")

# Each run's seconds shared out once: a second goes to the first of these it lies in.
ORDER = (("the static checks", ["gate/static"]), ("hook suites, counters, seeds, format", ["gate/hooks-test", "gate/counters-inert", "gate/seeds", "gate/format", "gate/reference"]),
         ("wait for a build slot", ["rust/slot-wait"]), ("building the landing's own tools", ["rust/tool-build"]), ("the push", ["land/push"]),
         ("preflight", ["gate/preflight"]), ("the first pass, its rest", ["land/cheap"]), ("in `land`, no step named", ["land/end"]))
def shares(r):
    whole, taken, out = [(r["a"], r["b"])], [], {}
    for name, keys in ORDER:
        iv = both([(a, b) for k in keys for a, b, _ in r["ph"][k]], whole)
        out[name] = length(taken + iv) - length(taken)
        taken += iv
    out["outside `land`, no step named"] = r["b"] - r["a"] - length(taken)
    return out
print("\n== minutes a run, each second counted once (mean; the then side without its one 290.5-minute run)")
S = collections.defaultdict(dict)
for s in WINDOWS:
    for g in (0, 1):
        x = [shares(r) for r, z in zip(runs, rows) if r["side"] == s and z["gated"] == g and r["minutes"] < 200]
        for k in x[0]: S[k][s, g] = (sum(v[k] for v in x) / len(x) / 60, st.median(v[k] for v in x) / 60)
        S["a run whole"][s, g] = (sum(sum(v.values()) for v in x) / len(x) / 60, st.median(sum(v.values()) for v in x) / 60)
for k, v in S.items():
    print(f"  {k:40}" + "".join(f" | {s} {'gate' if g else 'early'} {v[s, g][0]:5.2f} (med {v[s, g][1]:5.2f})" for g in (1, 0) for s in WINDOWS))
print("\n== the landing's own tools built, a tool: builds, runs, seconds, median")
for s in WINDOWS:
    t = collections.defaultdict(list); who = collections.defaultdict(set)
    for r in runs:
        if r["side"] == s:
            for a, b, d in r["ph"]["rust/tool-build"]: t[d.get("name")].append(b - a); who[d.get("name")].add(r["name"])
    for k, v in sorted(t.items(), key=lambda kv: -sum(kv[1]))[:9]:
        long = [x for x in v if x >= 5]
        print(f"  {s:5} {k:14} {len(v):4} asks ({len(long)} of 5 s or more, median {st.median(long or [0]):.0f} s) in {len(who[k])} runs, {sum(v):.0f} s")

# The first pass's rest against the batch's size (the `set` of the run's line, the changes it holds).
sizes = {}
for line in open(f"{GIT}/l7r-lane/lane.jsonl"):
    d = json.loads(line)
    if d["event"] == "run" and d.get("tier") is None:
        sizes[os.path.basename(d["attempt"])[:-4]] = len(d.get("set") or [])
print("\n== the first pass's rest, seconds, by the changes in the batch (runs that reached the first pass)")
for s in WINDOWS:
    for lo, hi in ((0, 1), (2, 5), (6, 12), (13, 30), (31, 999)):
        v = [shares(r)["the first pass, its rest"] for r in runs if r["side"] == s and r["ph"]["land/cheap"] and lo <= sizes[r["name"]] <= hi]
        if v: print(f"  {s:5} {lo:3}-{hi:<3} changes: {len(v):3} runs, median {st.median(v):5.0f}, mean {sum(v)/len(v):5.0f}")
print("\n== the lint and the coverage build, one call's seconds, gated runs")
for s in WINDOWS:
    for k in ("rust/lint", "rust/cover-build"):
        z = [(a, b, d, r) for r, w in zip(runs, rows) if r["side"] == s and w["gated"] and r["minutes"] < 200 for a, b, d in r["ph"][k]]
        n = sum(len(d.get("crates", [])) for _, _, d, _ in z); u = sum(d.get("compiled") or 0 for _, _, d, _ in z)
        wait = sum(length(both([(a, b)], [(p, q_) for p, q_, _ in r["ph"]["rust/slot-wait"]])) for a, b, _, r in z)
        sec = sum(b - a for a, b, _, _ in z)
        print(f"  {s:5} {k:17} {len(z)} calls, {n} crates, {u} units, {sec:.0f} s, {sec/n:.1f} s a crate, {sec/max(u,1):.1f} s a unit, "
              f"of it beside a slot wait {wait:.0f} s ({wait/sec:.0%}), so {(sec-wait)/n:.1f} s a crate without")

# WHICH STEP GREW MOST, a run: each step's minutes over the then side's median for the same kind of run (reached the gate or not),
# the largest named. Runs with no Phase line at all are left out: nothing says where their time went.
import re
logged = [(r, w, shares(r)) for r, w in zip(runs, rows) if w["covered"] > 0]
base = {g: {k: st.median(s[k] for r, w, s in logged if w["side"] == "then" and w["gated"] == g) for k in logged[0][2]} for g in (0, 1)}
print(f"\n== runs with no step logged, left out from here on: {collections.Counter(w['side'] for w in rows if w['covered'] == 0)}")
def largest(w, s):
    over = {k: v - base[w["gated"]][k] for k, v in s.items()}
    k = max(over, key=over.get)
    return k if over[k] >= 60 else "no step a minute over"
now = [(r, w, s) for r, w, s in logged if w["side"] == "now"]
print("  the step furthest over the then side's median, now's runs:", collections.Counter(largest(w, s) for _, w, s in now).most_common())
slow = sorted(now, key=lambda x: -x[1]["minutes"])[:len(now) // 10]
print(f"  the same, the slowest tenth ({len(slow)} runs):", collections.Counter(largest(w, s) for _, w, s in slow).most_common())
print("  minutes a run, every run (mean, then its median; without runs over 200 minutes):")
for k in list(base[0]):
    line = f"    {k:40}"
    for sd in WINDOWS:
        v = [s[k] / 60 for r, w, s in logged if w["side"] == sd and r["minutes"] < 200]
        line += f" | {sd} {sum(v)/len(v):5.2f} (med {st.median(v):5.2f}), a minute or more in {sum(x >= 1 for x in v)} of {len(v)}"
    print(line)
gaps = []
for r, w, _ in now:
    t = re.sub(r"\x1b\[[0-9;]*m", "", open(f"{GIT}/l7r-lane/attempts/{r['name']}.log", errors="replace").read())
    m = re.search(r"rust lint --own origin/main == (?:green|RED) ([\d.]+) s", t)
    if m and w["lint"] >= 30: gaps.append(w["lint"] / float(m[1]))
print(f"\n== the lint's seconds here over the seconds the run's own log prints: {len(gaps)} runs, median {st.median(gaps):.2f}, least {min(gaps):.2f}, most {max(gaps):.2f}")
