"""Who held the wide build slots, and how busy the machine was while they did (feature 461 T249, measured 2026-11-30, read-only).

Extends dev/measurements/2026-11-26/builder-count/slot-coincide.py: that one counts compiling STEPS at once, whose lint, build and
test lines span their own slot wait; this one rebuilds each wide slot HOLD from the Phase lines - the step a non-scratch
`slot-wait` line belongs to (the line of the same tree that spans it, or for a coverage build the one that starts as it ends), the
hold being that step less its wait; a step with a `slot-small` line of code 0 inside it holds the lane, code 2 a wide slot -
then reads each sampler sample (10 s) against the holds: wide holders, waiters, rustc, load, CPU pressure, anonymous memory.

    python3 holders.py EVENTS_DIR[,EVENTS_DIR...] SAMPLES.jsonl FROM TO

CORRECTED by 461 T259 (2026-11-30): T249's run booked every compiling step with no `slot-wait` inside it as a wide hold of its
whole span, since a call that did not wait writes no line. Two steps were wrongly so booked: `cover-run` holds NO slot (`cover.rs`
`build()` drops its slot before `cover-build`'s line is written, and `run_once` runs the binaries and llvm-cov through
`run_seen`/`run_in`, which take none; checked on the window's lines: 260 `cover-run` lines, 0 with a `slot-wait` or `slot-small`
inside, 0 overlapping a `cover-build` of their tree), 51.2 min; and `link-heal` lies inside its own `build` line's span
(`stale.rs`), so its 1.3 min were counted twice. `NOSLOT` drops both; `T249=1` in the environment reproduces T249's figures.
"""
import bisect, collections, glob, json, os, statistics, sys
from datetime import datetime

EVENTS, SAMPLES, FROM, TO = sys.argv[1:5]


def ts(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


lo, hi = ts(FROM), ts(TO)
P = collections.defaultdict(list)  # tree -> phases
for f in [g for e in EVENTS.split(",") for g in glob.glob(os.path.join(e, "*.jsonl"))]:
    for l in open(f, errors="replace"):
        if '"Phase"' not in l or '"rust"' not in l:
            continue
        try:
            r = json.loads(l)
        except ValueError:
            continue
        if r.get("ev") != "Phase" or r.get("src") != "rust":
            continue
        a, b = ts(r["t0"]), ts(r["t1"])
        if b < lo - 3600 or a > hi + 600:
            continue
        P[r.get("clone", "")].append(dict(a=a, b=b, step=r["step"], code=r.get("code"), scratch=r.get("scratch", False),
                                          make=r.get("make"), crates=r.get("crates", [])))
COMPILING = {"build", "lint", "test", "cover-build", "cover-run", "prewarm", "link-heal", "tool-build"}
BEFORE = {"cover-build", "tool-build"}  # steps whose slot is taken before their clock starts
NOSLOT = set() if os.environ.get("T249") == "1" else {"cover-run", "link-heal"}  # 461 T259: steps that hold no slot of their own
holds, waits, lane = [], [], []  # (a, b, step, tree)
owner_steps = collections.Counter()
for tree, ps in P.items():
    ps.sort(key=lambda p: p["a"])
    sw = [p for p in ps if p["step"] == "slot-wait" and not p["scratch"]]
    small = [p for p in ps if p["step"] == "slot-small" and not p["scratch"]]
    for p in ps:
        if p["step"] not in COMPILING or p["step"] == "prewarm" or p["step"] in NOSLOT:
            continue
        if p["step"] in BEFORE:
            pre = [w for w in sw if abs(w["b"] - p["a"]) < 1.0]
            holds.append((p["a"], p["b"], p["step"], tree))
            owner_steps[p["step"]] += len(pre)
            continue
        inner = [w for w in sw if p["a"] - 0.05 <= w["a"] and w["b"] <= p["b"] + 0.05]
        sm = [s for s in small if p["a"] - 0.05 <= s["a"] and s["b"] <= p["b"] + 0.05]
        start = max([w["b"] for w in inner], default=p["a"])
        if sm and all(s["code"] == 0 for s in sm):
            lane.append((start, p["b"], p["step"], tree))
            continue
        holds.append((start, p["b"], p["step"], tree))
        for w in inner:
            owner_steps[p["step"]] += 1
    for w in sw:
        waits.append((w["a"], w["b"], tree, bool(small and any(abs(s["a"] - w["b"]) < 0.05 for s in small))))
holds = [h for h in holds if h[1] > lo and h[0] < hi]
waits = [w for w in waits if w[1] > lo and w[0] < hi]
print(f"window {FROM} to {TO}: {len(holds)} wide holds, {len(lane)} lane holds, {len(waits)} waits ({sum(w[1]-w[0] for w in waits)/60:.1f} min)")
print("waits owned by step:", dict(owner_steps))
hs = collections.Counter()
for a, b, s, t in holds:
    hs[s] += min(b, hi) - max(a, lo)
print("wide hold minutes by step:", {k: round(v / 60, 1) for k, v in hs.most_common()})
hn = collections.Counter(s for *_, s, t in holds)
for s in hn:
    d = sorted(b - a for a, b, st, t in holds if st == s)
    print(f"  {s:12} n={hn[s]:4} median {d[len(d)//2]:6.1f} s  90th {d[int(len(d)*.9)]:6.1f} s  max {d[-1]:6.1f} s")


def at(t, ivs, k=2):
    return [x for x in ivs if x[0] <= t <= x[1]]


# seconds at each count of wide holders, and of waiters while they did
pts = []
for a, b, *_ in holds:
    pts += [(max(a, lo), 1, 0), (min(b, hi), -1, 0)]
for a, b, *_ in waits:
    pts += [(max(a, lo), 0, 1), (min(b, hi), 0, -1)]
pts.sort()
cur_h = cur_w = 0
last = lo
sec = collections.Counter()
for t, dh, dw in pts:
    sec[(cur_h, min(cur_w, 9))] += t - last
    last = t
    cur_h += dh
    cur_w += dw
sec[(cur_h, cur_w)] += hi - last
print("seconds by (wide holders, waiters):")
for k in sorted(sec):
    if sec[k] > 30:
        print(f"  {k}: {sec[k]:7.0f} s")

S = []
prev = None
for l in open(SAMPLES):
    if not l.startswith("{"):
        continue
    r = json.loads(l)
    t = ts(r["utc"])
    if not lo <= t <= hi:
        continue
    cpu = None
    if prev and t - prev[0] > 0:
        cpu = (r["cpu_some_us"] - prev[1]) / ((t - prev[0]) * 1e6)  # the fraction of the interval some task waited on a core
    prev = (t, r["cpu_some_us"])
    S.append(dict(t=t, anon=r["anon"] / 2**30, load=r["load1"], rustc=r["rustc"], cpu=cpu,
                  host_cpu=(r.get("host") or {}).get("cpu_some", [None])[0], held=len(r.get("held", []))))
print(f"{len(S)} samples")
by = collections.defaultdict(list)
for s in S:
    h = at(s["t"], holds)
    w = at(s["t"], waits)
    s["h"] = len(h)
    s["w"] = len(w)
    s["steps"] = tuple(sorted(x[2] for x in h))
    by[(min(len(h), 4), min(len(w), 1))].append(s)


def q(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(len(v) * p))] if v else float("nan")


print("by (wide holders, any waiter): samples | rustc median / 90th | load1 median | cpu-wait share median | anon GiB median / 90th / max")
for k in sorted(by):
    v = by[k]
    cp = [s["cpu"] for s in v if s["cpu"] is not None]
    print(f"  {k}: {len(v):5} | {q([s['rustc'] for s in v], .5):3} / {q([s['rustc'] for s in v], .9):3} | {statistics.median(s['load'] for s in v):5.1f}"
          f" | {statistics.median(cp) if cp else float('nan'):4.2f} | {q([s['anon'] for s in v], .5):4.2f} / {q([s['anon'] for s in v], .9):4.2f} / {max(s['anon'] for s in v):4.2f}")
print("two wide holders and a waiter, by the holders' steps: samples, rustc median, rustc <= 2 share")
two = collections.defaultdict(list)
for s in by.get((2, 1), []):
    two[s["steps"]].append(s["rustc"])
for k, v in sorted(two.items(), key=lambda kv: -len(kv[1])):
    print(f"  {k}: {len(v)}, {statistics.median(v)}, {sum(1 for x in v if x <= 2) / len(v):.2f}")
print("anon by wide holders (all samples): max per holder count")
for n in range(0, 5):
    v = [s["anon"] for s in S if s["h"] == n]
    if v:
        print(f"  {n}: n={len(v)} median {q(v,.5):.2f} 90th {q(v,.9):.2f} 99th {q(v,.99):.2f} max {max(v):.2f}")
