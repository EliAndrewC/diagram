"""Does the processor's speed, set beside its stall, tell better how long an unchanged step takes (S2306)?

Usage: python3 -I speed.py <l7r-events directory> [<until, UTC> [<seconds of a span, 300>]]
The four steps of ../time-beside-load/steps.py, each green run of any make target since the sampler first wrote `cpu_ghz`. A run's load is that of
the samples within 6 s of it, as steps.py read it. The scatter is the 90th percentile over the 10th of a run's seconds over what a form makes
of its load, 1.00 where the form tells the time whole.
  stall         1 + stall / 12, as machine_load.rs has it
  stall/speed   the same over the speed
  stall/speed^p the same over the speed to a power fitted on the first half of the runs in time, and tried on the second half
Then the same by spans of five minutes (3600: whole hours), each step's median time in one held against the span before: how far the time is from what a form says,
since a look compares spans and never single runs.
"""
import bisect, datetime, glob, json, math, random, statistics as st, sys

STEPS = ("check:md-size", "check:spec-lint", "check:comment-form", "check:process-idents")
SPAN, FEWEST = int(sys.argv[3]) if len(sys.argv) > 3 else 300, 3
ts = lambda s: datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
root, until = sys.argv[1], ts(sys.argv[2]) if len(sys.argv) > 2 else math.inf

S = []
for path in glob.glob(root + "/samples/mem-samples*.jsonl"):
    for l in open(path, errors="replace"):
        if '"cpu_ghz"' in l:
            v = json.loads(l)
            if ts(v["utc"]) < until and v["cpu_ghz"]:
                S.append((ts(v["utc"]), v["own"]["cpu_some"][1], v["cpu_ghz"]))
S.sort()
at = [s[0] for s in S]


def load(a, b):
    part = S[bisect.bisect_left(at, a):bisect.bisect_right(at, b)]
    return (st.mean(p[1] for p in part), st.mean(p[2] for p in part)) if part else None


runs = {s: [] for s in STEPS}
for path in glob.glob(root + "/*.jsonl"):
    for l in open(path, errors="replace"):
        if '"Phase"' not in l or '"check:' not in l:
            continue
        try:
            v = json.loads(l)
        except ValueError:
            continue
        if v.get("step") not in runs or v.get("code"):
            continue
        a, b = ts(v["t0"]), ts(v["t1"])
        if a < at[0] or b > at[-1] or b <= a:
            continue
        q = load(a - 6, b + 6)
        if q:
            runs[v["step"]].append((a, b - a, *q))

p90 = lambda x: st.quantiles(x, n=10)[8] / st.quantiles(x, n=10)[0]
form = lambda p: lambda r: r[1] / ((1 + r[2] / 12) / r[3] ** p)
scatter = lambda rs, p: p90([form(p)(r) for r in rs])
POWERS = [i / 20 for i in range(-10, 31)]


def corr(x, y):
    rank = lambda z: [sorted(z).index(v) for v in z]
    return st.correlation(rank(x), rank(y))


def sure(rs, p):
    """The range, 95 in 100, of the scatter with the speed over that without, the runs drawn again 1,000 times."""
    rng = random.Random(1)
    got = []
    for _ in range(1000):
        d = rng.choices(rs, k=len(rs))
        got.append(scatter(d, p) / scatter(d, 0))
    got.sort()
    return f"{got[25]:.2f} to {got[974]:.2f}"


g = sorted(s[2] for s in S)
clock = lambda t: datetime.datetime.fromtimestamp(t, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
print(f"{len(S)} samples, {clock(at[0])} to {clock(at[-1])}; speed at the 10th, 50th and 90th percentile",
      *(f"{g[int(len(g) * q)]:.2f}" for q in (.1, .5, .9)), "GHz;",
      f"stall against speed, rank correlation {corr([s[1] for s in S], [s[2] for s in S]):.2f}")
for s in STEPS:
    rs = sorted(runs[s])
    if len(rs) < 20:
        print(s, len(rs), "runs, too few")
        continue
    half = len(rs) // 2
    best = min(POWERS, key=lambda p: scatter(rs[:half], p))
    print(f"{s}: {len(rs)} runs, median {st.median(r[1] for r in rs):.2f} s; seconds alone {p90([r[1] for r in rs]):.2f}, "
          f"stall {scatter(rs, 0):.2f}, stall/speed {scatter(rs, 1):.2f} ({sure(rs, 1)} times), "
          f"stall/speed^0.5 {scatter(rs, .5):.2f} ({sure(rs, .5)} times)")
    print(f"  second half: stall {scatter(rs[half:], 0):.2f}, stall/speed^{best} (the first half's best) {scatter(rs[half:], best):.2f}; "
          f"time put right by stall against speed, rank correlation {corr([form(0)(r) for r in rs], [r[3] for r in rs]):.2f}")

# the four steps together, each run over the median of its step; the range by whole minutes drawn again, since the runs of one minute share a load
def pooled(rs_by_step, p):
    out = []
    for rs in rs_by_step.values():
        if len(rs) > 1:
            x = [form(p)(r) for r in rs]
            m = st.median(x)
            out += [v / m for v in x]
    return p90(out)


def pooled_sure(rs_by_step, p):
    minutes = {}
    for s, rs in rs_by_step.items():
        for r in rs:
            minutes.setdefault(int(r[0] // 60), []).append((s, r))
    rng, got, keys = random.Random(1), [], sorted(minutes)
    for _ in range(1000):
        d = {s: [] for s in STEPS}
        for k in rng.choices(keys, k=len(keys)):
            for s, r in minutes[k]:
                d[s].append(r)
        got.append(pooled(d, p) / pooled(d, 0))
    got.sort()
    return f"{got[25]:.2f} to {got[974]:.2f} times"


middle = st.median(r[0] for rs in runs.values() for r in rs)
first = {s: [r for r in rs if r[0] < middle] for s, rs in runs.items()}
second = {s: [r for r in rs if r[0] >= middle] for s, rs in runs.items()}
best = min(POWERS, key=lambda p: pooled(first, p))
print(f"the four together, {sum(map(len, runs.values()))} runs: stall {pooled(runs, 0):.2f}; "
      + "; ".join(f"stall/speed^{p} {pooled(runs, p):.2f} ({pooled_sure(runs, p)})" for p in (.25, .5, .75, 1)))
print(f"  second half: stall {pooled(second, 0):.2f}, stall/speed^{best} (the first half's best) {pooled(second, best):.2f} ({pooled_sure(second, best)})")

# the test set at 08:00Z before any later run was read: the power 0.5, midway between a walk through memory and a compile (S2300), kept only
# where the whole range is under 1
FRESH = ts("2026-12-28T08:00:00Z")
fresh = {s: [r for r in rs if r[0] >= FRESH] for s, rs in runs.items()}
if sum(map(len, fresh.values())) >= 40:
    print(f"THE TEST, runs from {clock(FRESH)} on, {sum(map(len, fresh.values()))} of them: stall {pooled(fresh, 0):.2f}, "
          f"stall/speed^0.5 {pooled(fresh, .5):.2f} ({pooled_sure(fresh, .5)})")

print(f"by spans of {SPAN} s, {FEWEST} runs or more in each, beside the span before:")
off = {0: [], .5: [], 1: []}
speeds = []
for s in STEPS:
    spans = {}
    for r in runs[s]:
        spans.setdefault(int(r[0] // SPAN), []).append(r)
    for h, now in spans.items():
        before = spans.get(h - 1, [])
        if min(len(now), len(before)) < FEWEST:
            continue
        (c0, g0), (c1, g1) = load((h - 1) * SPAN, h * SPAN), load(h * SPAN, (h + 1) * SPAN)
        x = st.median(r[1] for r in now) / st.median(r[1] for r in before)
        speeds.append(max(g0 / g1, g1 / g0))
        for p in off:
            times = (1 + c1 / 12) / (1 + c0 / 12) * (g0 / g1) ** p
            off[p].append(abs(math.log(x / times)))
if off[0]:
    print(f"  {len(off[0])} pairs, the speed of one span {st.median(speeds):.2f} times the other's at the median, {max(speeds):.2f} at the most")
    for p, o in off.items():
        print(f"  speed to the power {p}: off by {math.exp(st.median(o)):.2f} times at the median, {math.exp(st.quantiles(o, n=10)[8]):.2f} at the 90th percentile")
