#!/usr/bin/env python3
"""461 T35: the number of builders, read from what is already recorded. Reads only; builds nothing.

    python3 dev/measurements/2026-11-28/t35-builders/t35-analyze.py [<the clone's git dir>] > tables.txt

Sources (all under the session clone's git dir, default /diagram/.clones/diagram-backlog/.git):
  l7r-events/samples/mem-samples*.jsonl  the sampler, a line every 10 s (anon, load1, rustc, oom_kill, stall counters, held)
  builder-pool.log                       take / brief (its kind) / done / release, a line each
  l7r-events/46[12]-*.jsonl, 451-*.jsonl Phase lines (slot-wait, the builders' checks, the landing's gate); NUL bytes dropped

Units: GiB = 2**30 bytes; the cap is memory.max, 10.00 GiB (10.74 GB). A sample stands for 10 s.
"""
import collections
import datetime as D
import glob
import json
import statistics as st
import sys

GIT = sys.argv[1] if len(sys.argv) > 1 else "/diagram/.clones/diagram-backlog/.git"
G = 2**30
LANE_TREE = "diagram-backlog-land"
CLONE = "diagram-backlog"


def ts(s):
    return D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


def iso(t):
    return D.datetime.fromtimestamp(t, D.timezone.utc).strftime("%m-%dT%H:%MZ")


def q(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(p * len(v)))] if v else float("nan")


def dist(v, unit=""):
    if not v:
        return "none"
    return f"n {len(v)}, median {st.median(v):.1f}, 25th-75th {q(v, .25):.1f}-{q(v, .75):.1f}, 90th {q(v, .9):.1f}, largest {max(v):.1f}, sum {sum(v):.1f}{unit}"


# ---- the regimes: what was going on (FR-010) ------------------------------------------------------------------------------------
# A  before the container's rebuild: caches warm, no rust-analyzer; the coordinator integrating until the lane (05:49Z on the 28th)
# B  after the rebuild (sampler restarted 13:44:40Z), caches cold: until the builders' build steps are back at their A median (see
#    the hourly table this script prints; the boundary is read from it, 16:00Z)
# C  after it, caches warm again; a rust-analyzer (the session's LSP plugin, started 14:11:16Z) holding 1.4 -> 3.2 GiB throughout B, C
import os

# the B/C boundary is a judgment (section 0 of results.md): T35_BOUNDARY=2026-11-28T15:00:00Z re-reads every table with the other
# candidate; T35_UNTIL freezes the window (the record's tables were read to 2026-11-28T20:19:10Z)
BOUNDARY = os.environ.get("T35_BOUNDARY", "2026-11-28T16:00:00Z")
UNTIL = os.environ.get("T35_UNTIL", "2026-11-29T00:00:00Z")
REG = [("A pre-rebuild, warm", ts("2026-11-26T20:52:00Z"), ts("2026-11-28T09:53:00Z")),
       ("A2 11:34-13:14Z, pre-rebuild", ts("2026-11-28T11:33:00Z"), ts("2026-11-28T13:14:00Z")),
       ("B post-rebuild, cold", ts("2026-11-28T13:44:00Z"), ts(BOUNDARY)),
       ("C post-rebuild, warm", ts(BOUNDARY), ts(UNTIL))]
T101 = ts("2026-11-28T19:27:00Z")


def regime(t):
    for name, a, b in REG:
        if a <= t < b:
            return name
    return None


# ---- samples ----------------------------------------------------------------------------------------------------------------------
samples = []
for f in sorted(glob.glob(GIT + "/l7r-events/samples/mem-samples*.jsonl")):
    for line in open(f):
        try:
            r = json.loads(line)
            r["t"] = ts(r["utc"])
            samples.append(r)
        except (ValueError, KeyError):
            pass
samples = sorted((r for r in samples if r["t"] < ts(UNTIL)), key=lambda r: r["t"])
for a, b in zip(samples, samples[1:]):  # stall per sample: the counters' rise, none across a gap or a counter that fell
    dt = b["t"] - a["t"]
    ok = 0 < dt <= 30
    for k in ("mem_full_us", "mem_some_us", "cpu_some_us"):
        d = b[k] - a[k]
        b["d_" + k] = d / 1e6 if ok and d >= 0 else None

# ---- the pool's log: each holding of a tree, with its kind -------------------------------------------------------------------------
holds = []  # dict(tree, task, t0, t1, kind, done, handed_in)
open_ = {}
lane_events = []
for line in open(GIT + "/builder-pool.log"):
    try:
        e = json.loads(line)
    except ValueError:
        continue
    tree = e.get("tree", "").split("/")[-1]
    t = ts(e["utc"])
    if t >= ts(UNTIL):
        continue
    ev = e["event"]
    if ev == "lane":
        lane_events.append(t)
        continue
    if tree == LANE_TREE:
        continue
    if ev in ("take", "make") or (ev == "adopt" and e.get("detail") != "free"):
        if tree in open_:
            open_[tree]["t1"] = t
        open_[tree] = dict(tree=tree, task=e.get("detail", ""), t0=t, t1=None, kind=None, done=None, handed_in=False)
        holds.append(open_[tree])
    elif ev == "brief" and tree in open_:
        open_[tree]["kind"] = e.get("kind")
    elif ev == "done" and tree in open_:
        open_[tree]["done"] = t
        open_[tree]["handed_in"] = bool(e.get("handed_in"))
    elif ev in ("release", "landed", "discard") and tree in open_:
        open_[tree]["t1"] = t
        del open_[tree]
NOW = samples[-1]["t"] + 1
for h in holds:
    if h["t1"] is None:
        h["t1"] = NOW


def held_at(t, code_only=False):
    return sum(1 for h in holds if h["t0"] <= t < h["t1"] and not (code_only and h["kind"] == "measurement"))


# ---- Phase lines -------------------------------------------------------------------------------------------------------------------
phases = []
for f in glob.glob(GIT + "/l7r-events/46[123]-*.jsonl") + glob.glob(GIT + "/l7r-events/451-*.jsonl") + glob.glob(GIT + "/l7r-events/_unassigned.jsonl"):
    for raw in open(f, "rb"):
        if b'"Phase"' not in raw:
            continue
        try:
            j = json.loads(raw.replace(b"\0", b""))
            if j.get("ev") != "Phase":
                continue
            j["a"], j["b"] = ts(j["t0"]), ts(j["t1"])
            if j["a"] >= ts(UNTIL):
                continue
            j["tree"] = j.get("clone", "").split("/")[-1]
            phases.append(j)
        except (ValueError, KeyError):
            pass
phases.sort(key=lambda j: j["a"])
POOL = {h["tree"] for h in holds}
# the landing's gate at work: any compiling or testing Phase line written from the clone or the lane's tree
GATE_STEPS = {"gate", "static", "suite", "cover-run", "cover-build", "lint", "build", "hooks-test", "test", "counters-inert", "seeds"}
gate_iv = sorted((j["a"], j["b"]) for j in phases if j["tree"] in (CLONE, LANE_TREE) and j.get("make") in ("land", "rust-cover", "done", "closing-checks", "static", "hooks-test") and j.get("step") in GATE_STEPS)
gate_bins = set()
for a, b in gate_iv:
    for k in range(int(a // 10), int(b // 10) + 1):
        gate_bins.add(k)


def gate_at(t):
    return int(t // 10) in gate_bins


for r in samples:
    r["k"] = len([h for h in r["held"] if h != "lane"])
    r["code"] = held_at(r["t"], code_only=True)
    r["gate"] = gate_at(r["t"])
    r["reg"] = regime(r["t"])

print("== 0. what is read ==")
print(f"samples: {len(samples)}, {samples[0]['utc']} to {samples[-1]['utc']}; memory.max values {sorted({r['max'] / G for r in samples})} GiB; oom_kill values {sorted({r['oom_kill'] for r in samples})}")
print(f"holdings of a pool tree: {len(holds)} ({collections.Counter(h['kind'] for h in holds)}); Phase lines: {len(phases)}")
agree = sum(1 for r in samples if r["k"] == held_at(r["t"]))
la = [t for t in lane_events if regime(t) == REG[0][0]]
print(f"the pool log's lane events: {len(lane_events)}, the first {iso(lane_events[0]) if lane_events else '-'}; inside regime A {len(la)}, from {iso(la[0]) if la else '-'} to {iso(la[-1]) if la else '-'}")
print(f"the sampler's held (less the lane's) agrees with the pool log's take/release at {agree} of {len(samples)} samples")

print("\n== 1. the cold/warm boundary: a builder tree's test-build and lint steps by hour, 2026-11-28 (seconds; A's medians first) ==")
for step in ("build", "lint"):
    v = [j["b"] - j["a"] for j in phases if j["tree"] in POOL and j.get("make") == "builder-checks" and j.get("step") == step and regime(j["a"]) == REG[0][0]]
    print(f"  regime A {step}: {dist(v, ' s')}")
byh = collections.defaultdict(lambda: collections.defaultdict(list))
for j in phases:
    if j["tree"] in POOL and j.get("make") == "builder-checks" and j.get("step") in ("build", "lint") and j["a"] >= ts("2026-11-28T11:00:00Z"):
        byh[iso(j["a"])[:8]][j["step"]].append(j["b"] - j["a"])
for h in sorted(byh):
    print(f"  {h}Z  " + "; ".join(f"{s}: n {len(v)} median {st.median(v):.1f} 90th {q(v, .9):.1f} max {max(v):.0f}" for s, v in sorted(byh[h].items())))
print("  anonymous memory's floor by hour (min / 10th percentile GiB), 2026-11-28 from 11Z: the rust-analyzer's growth")
fl = collections.defaultdict(list)
for r in samples:
    if r["t"] >= ts("2026-11-28T11:00:00Z"):
        fl[r["utc"][11:13]].append(r["anon"] / G)
print("  " + "; ".join(f"{h}Z {min(v):.2f}/{q(v, .1):.2f}" for h, v in sorted(fl.items())))


def table(key, label, rows):
    print(f"  {label} | hours | anon GiB median / 90th / max | within 1 GiB of cap (anon>9) | over 7 GiB | load1 median / 90th / max | rustc median / 90th / max | mem stall (full) s per hour | cpu stall s per sample, median | gate running, share")
    by = collections.defaultdict(list)
    for r in rows:
        by[r[key]].append(r)
    for k in sorted(by):
        v = by[k]
        an = [r["anon"] / G for r in v]
        ld = [r["load1"] for r in v]
        rc = [r["rustc"] for r in v]
        mf = [r["d_mem_full_us"] for r in v if r.get("d_mem_full_us") is not None]
        cs = [r["d_cpu_some_us"] for r in v if r.get("d_cpu_some_us") is not None]
        hrs = len(v) / 360
        print(f"  {k:>5} | {hrs:5.1f} | {st.median(an):.2f} / {q(an, .9):.2f} / {max(an):.2f} | {sum(a > 9 for a in an)} | {sum(a > 7 for a in an)} | {st.median(ld):.1f} / {q(ld, .9):.1f} / {max(ld):.1f} | {st.median(rc):.0f} / {q(rc, .9):.0f} / {max(rc)} | {sum(mf) / hrs if hrs else 0:.0f} | {st.median(cs) if cs else 0:.1f} | {sum(r['gate'] for r in v) / len(v):.0%}")


print("\n== 2. the sampler by pool trees held, each regime (a held tree's builder may be idle or a measurement: at most that many compile) ==")
for name, _, _ in REG:
    rows = [r for r in samples if r["reg"] == name]
    if not rows:
        continue
    print(f" {name}: {len(rows)} samples, {len(rows) / 360:.1f} h")
    table("k", "trees", rows)
print("\n== 2b. the same by CODE builders held (trees whose brief is not a measurement) ==")
for name, _, _ in REG:
    rows = [r for r in samples if r["reg"] == name]
    if rows:
        print(f" {name}")
        table("code", " code", rows)
print("\n== 2c. regime C, by trees held and whether the landing's gate was at work ==")
for g in (False, True):
    rows = [r for r in samples if r["reg"] == REG[3][0] and r["gate"] == g]
    if rows:
        print(f" gate running: {g}")
        table("k", "trees", rows)
print("\n== 2d. since 461 T101 landed (19:27Z): the lane a batch of every waiting hand-in ==")
table("k", "trees", [r for r in samples if r["t"] >= T101])

print("\n== 3. is the memory tail the trees' or the slots'? anon (GiB) by rustc processes at the sample, regimes A and C ==")
for name in (REG[0][0], REG[3][0]):
    rows = [r for r in samples if r["reg"] == name]
    print(f" {name}")
    for lo, hi in ((0, 0), (1, 4), (5, 12), (13, 24), (25, 99)):
        v = [r["anon"] / G for r in rows if lo <= r["rustc"] <= hi]
        if v:
            print(f"  rustc {lo}-{hi}: n {len(v)}, anon median {st.median(v):.2f}, 90th {q(v, .9):.2f}, max {max(v):.2f}")
    for k in (2, 3, 4, 5):
        for lo, hi in ((0, 0), (5, 12), (13, 24)):
            v = [r["anon"] / G for r in rows if r["k"] == k and lo <= r["rustc"] <= hi]
            if len(v) >= 20:
                print(f"  trees {k}, rustc {lo}-{hi}: n {len(v)}, anon median {st.median(v):.2f}, 90th {q(v, .9):.2f}, max {max(v):.2f}")
print(" the 40 highest anon samples, grouped into episodes (samples within 5 min of each other)")
top = sorted(samples, key=lambda r: -r["anon"])[:40]
top.sort(key=lambda r: r["t"])
ep = []
for r in top:
    if ep and r["t"] - ep[-1][-1]["t"] < 300:
        ep[-1].append(r)
    else:
        ep.append([r])
for e in ep:
    r = max(e, key=lambda x: x["anon"])
    print(f"  {iso(e[0]['t'])}: {len(e)} of the 40, max {r['anon'] / G:.2f} GiB, trees {r['k']} (code {r['code']}), rustc {r['rustc']}, load {r['load1']:.0f}, gate {r['gate']}, regime {r['reg']}, held {r['held']}")
print(" the load maxima: the 5 highest load1 episodes")
topl = sorted(samples, key=lambda r: -r["load1"])[:60]
topl.sort(key=lambda r: r["t"])
ep = []
for r in topl:
    if ep and r["t"] - ep[-1][-1]["t"] < 600:
        ep[-1].append(r)
    else:
        ep.append([r])
for e in sorted(ep, key=lambda e: -max(x["load1"] for x in e))[:5]:
    r = max(e, key=lambda x: x["load1"])
    print(f"  {iso(e[0]['t'])}: load1 max {r['load1']:.0f}, {len(e)} of the top 60 samples, trees {r['k']}, rustc {r['rustc']}, anon {r['anon'] / G:.2f}, gate {r['gate']}, held {r['held']}")

# ---- throughput -------------------------------------------------------------------------------------------------------------------
print("\n== 4. throughput by trees held ==")
# exact hours at each count from the pool log, per regime; a done is counted at the count held the instant before it
edges = sorted({h["t0"] for h in holds} | {h["t1"] for h in holds})
hours = collections.defaultdict(float)
for a, b in zip(edges, edges[1:]):
    reg = regime(a)
    if reg:
        hours[(reg, held_at(a))] += (b - a) / 3600
        if a >= T101:
            hours[("since T101 (19:27Z)", held_at(a))] += (b - a) / 3600
dones = collections.defaultdict(list)
for h in holds:
    if h["done"]:
        reg = regime(h["done"])
        k = held_at(h["done"] - 1)
        if reg:
            dones[(reg, k)].append(h)
        if h["done"] >= T101:
            dones[("since T101 (19:27Z)", k)].append(h)
print("  regime | trees | hours at that count | hand-ins (done lines) | per wall hour | per tree-hour | of them measurement / halves")
for (reg, k) in sorted(hours):
    d = dones.get((reg, k), [])
    hr = hours[(reg, k)]
    if hr < 0.05:
        continue
    kinds = collections.Counter(h["kind"] for h in d)
    print(f"  {reg} | {k} | {hr:.2f} | {len(d)} | {len(d) / hr:.2f} | {len(d) / hr / k if k else 0:.2f} | {dict(kinds)}")
print("  a task's brief-to-hand-in minutes (take to done), by the mean count of trees held over its span, code kinds only")
for name, _, _ in REG:
    for lo, hi, lab in ((0, 2.5, "<=2.5"), (2.5, 3.5, "2.5-3.5"), (3.5, 9, ">3.5")):
        v = []
        for h in holds:
            if not h["done"] or regime(h["t0"]) != name or h["kind"] in ("measurement", None):
                continue
            pts = [held_at(h["t0"] + i * (h["done"] - h["t0"]) / 20) for i in range(20)]
            if lo < sum(pts) / 20 <= hi:
                v.append((h["done"] - h["t0"]) / 60)
        if v:
            print(f"  {name}, mean trees {lab}: {dist(v, ' min')}")
print("  the gap from a tree's release to its next handout (min): the coordinator's turnaround, by trees held at the release")
by_tree = collections.defaultdict(list)
for h in holds:
    by_tree[h["tree"]].append(h)
gaps = collections.defaultdict(list)
for tree, hs in by_tree.items():
    hs.sort(key=lambda h: h["t0"])
    for a, b in zip(hs, hs[1:]):
        reg = regime(a["t1"])
        if reg:
            gaps[(reg, held_at(a["t1"] + 0.5))].append((b["t0"] - a["t1"]) / 60)
for key in sorted(gaps):
    print(f"  {key[0]}, {key[1]} still held: {dist(gaps[key], ' min')}")

# ---- the build slots ----------------------------------------------------------------------------------------------------------------
print("\n== 5. the build slots: slot-wait Phase lines written from a builder's tree (scratch waits left out) ==")
sw = [j for j in phases if j.get("step") == "slot-wait" and not j.get("scratch")]
print("  regime | trees held at the wait's start | tree-hours at that count | waits | minutes waited | per tree-hour (min) | one wait (s): median / 90th / largest")
for name, _, _ in REG + [("since T101 (19:27Z)", T101, 9e12)]:
    for k in (1, 2, 3, 4, 5):
        hr = hours.get((name, k), 0) * k
        v = [j["b"] - j["a"] for j in sw if j["tree"] in POOL and (regime(j["a"]) == name or (name.startswith("since") and j["a"] >= T101)) and held_at(j["a"]) == k]
        if hr > 0.2:
            print(f"  {name} | {k} | {hr:.1f} | {len(v)} | {sum(v) / 60:.1f} | {sum(v) / 60 / hr:.2f} | " + (f"{st.median(v):.1f} / {q(v, .9):.1f} / {max(v):.1f}" if v else "-"))
print("  the builders' check minutes (builder-checks, rust-test, hooks-test, crate-checks lines from pool trees: build, lint, test, suite, format, cover-*) against their slot waits")
CHECK_MAKES = ("builder-checks", "rust-test", "hooks-test", "crate-checks", "under-load")
for name, _, _ in REG:
    for k in (2, 3, 4, 5):
        work = [j["b"] - j["a"] for j in phases if j["tree"] in POOL and j.get("make") in CHECK_MAKES and j.get("step") not in ("slot-wait", "slot-small", "slot-tell", "end", "under-load") and regime(j["a"]) == name and held_at(j["a"]) == k]
        wait = [j["b"] - j["a"] for j in sw if j["tree"] in POOL and regime(j["a"]) == name and held_at(j["a"]) == k]
        hr = hours.get((name, k), 0) * k
        if work and hr > 0.2:
            print(f"  {name}, {k} held: check steps {sum(work) / 60:.1f} min ({sum(work) / 60 / hr:.1f} a tree-hour), slot waits {sum(wait) / 60:.1f} min = {sum(wait) / (sum(work) + sum(wait)):.1%} of checks+waits")
print("  the landing's own slot waits (lines from the clone or the lane's tree), by regime")
for name, _, _ in REG:
    v = [j["b"] - j["a"] for j in sw if j["tree"] in (CLONE, LANE_TREE) and regime(j["a"]) == name]
    if v:
        print(f"  {name}: {dist(v, ' s')}")
print("  how often both wide slots could be busy: share of samples with rustc > 0, and with rustc >= 13 (more than one wide build's 12), by trees held, regime C")
for k in (2, 3, 4, 5):
    v = [r for r in samples if r["reg"] == REG[3][0] and r["k"] == k]
    if v:
        print(f"  {k} held: rustc>0 {sum(r['rustc'] > 0 for r in v) / len(v):.0%}, rustc>=13 {sum(r['rustc'] >= 13 for r in v) / len(v):.0%}, load1 > 22 cores {sum(r['load1'] > 22 for r in v) / len(v):.0%}, load1 > 44 {sum(r['load1'] > 44 for r in v) / len(v):.0%}")

print("\n== 6. the fifth tree, live: samples with five pool trees held ==")
v = [r for r in samples if r["k"] == 5 and r["t"] > ts("2026-11-28T20:00:00Z")]
if v:
    print(f"  {v[0]['utc']} to {v[-1]['utc']}, {len(v)} samples ({len(v) / 6:.0f} min); code builders {sorted({r['code'] for r in v})}")
    table("k", "trees", v)

print("\n== 7. the builders' slot waits by the command that waited (make under-load is a LOAD=1 task's own run, several waits at once) ==")
for name, _, _ in REG:
    for k in (3, 4, 5):
        by = collections.defaultdict(list)
        for j in sw:
            if j["tree"] in POOL and regime(j["a"]) == name and held_at(j["a"]) == k:
                by[j.get("make")].append(j["b"] - j["a"])
        hr = hours.get((name, k), 0) * k
        if by and hr > 0.2:
            rest = [x for m, v in by.items() if m != "under-load" for x in v]
            print(f"  {name}, {k} held: " + "; ".join(f"{m} n {len(v)} {sum(v) / 60:.1f} min" for m, v in sorted(by.items())) + f" | without under-load: {sum(rest) / 60:.1f} min, {sum(rest) / 60 / hr:.2f} a tree-hour, largest {max(rest) if rest else 0:.0f} s")
print("\n== 8. hand-ins per hour in whole clock hours, by the hour's mean trees held (the pool log; an hour needs 55 min inside one regime) ==")
hh = collections.defaultdict(lambda: [0.0, 0])
for a, b in zip(edges, edges[1:]):
    k = held_at(a)
    x = a
    while x < b:
        nx = min(b, (x // 3600 + 1) * 3600)
        hh[x // 3600][0] += k * (nx - x) / 3600
        x = nx
for h in holds:
    if h["done"]:
        hh[h["done"] // 3600][1] += 1
for name, r0, r1 in REG:
    for lo, hi in ((1.5, 2.5), (2.5, 3.5), (3.5, 4.5)):
        v = [n for hr, (m, n) in hh.items() if r0 <= hr * 3600 and hr * 3600 + 3600 <= r1 + 300 and lo < m <= hi]
        if v:
            print(f"  {name}, mean trees {lo}-{hi}: hours {len(v)}, hand-ins an hour: median {st.median(v):.1f}, 25th-75th {q(v, .25)}-{q(v, .75)}, least {min(v)}, most {max(v)}, mean {sum(v) / len(v):.2f}")
