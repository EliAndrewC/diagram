"""470 T118: is the host-io step-down's line (adjust.rs HOST_DOWN_PCT 5.0 on io full avg300) a real, important number?

python3 -I io.py EVENTS_DIR SAMPLES... POOL_LOG LANE_LOG FROM TO > out.txt
(EVENTS_DIR the git common dir's l7r-events; SAMPLES its samples/mem-samples*.jsonl; POOL_LOG builder-pool.log;
LANE_LOG l7r-lane/lane.jsonl; FROM/TO ISO UTC.)

1. What drives io full: each 10 s sample's host io full avg10 against the Phase spans (the event logs) live over its last 10 s,
   each span put in one category by its clone and make (the lane's land tree, the correctness tier, pre-warm, a pool builder's
   checks, its hand-in, the coordinator, render-sync, other).
2. Do builders' runs slow as io rises: each pool builder's build/test/lint/cover span (make builder-checks, rust-test,
   crate-checks) as a ratio to the median of its own (make, step, crates, compiled) group of 3 or more, binned by the mean host
   avg10 over its span; the lane's and the tier's spans the same; and each task's take-to-done minutes against its mean avg300.
3. Did a host-io step-down lower io: avg300 after each such step of builders-auto, and avg10 by builder trees at work.
"""
import bisect, collections, datetime as dt, glob, json, os, re, statistics as st, sys

def ep(s):
    return dt.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()

def jl(path):
    out = []
    for line in open(path, errors="replace"):
        try:
            out.append(json.loads(line))
        except ValueError:
            pass
    return out

events, *rest = sys.argv[1:]
samples_files, pool_log, lane_log, lo_s, hi_s = rest[:-4], rest[-4], rest[-3], rest[-2], rest[-1]
lo, hi = ep(lo_s), ep(hi_s)

S = []
for f in samples_files:
    for s in jl(f):
        if "host" not in s or "utc" not in s:
            continue
        t = ep(s["utc"])
        if lo <= t <= hi:
            h, o = s["host"]["io_full"], s["own"]["io_full"]
            S.append(dict(t=t, utc=s["utc"], h10=h[0], h60=h[1], h300=h[2], o300=o[2], rustc=s.get("rustc", 0),
                          held=len(s.get("held") or [])))
S.sort(key=lambda s: s["t"])
ts = [s["t"] for s in S]
dts = [b - a for a, b in zip(ts, ts[1:])]
step = st.median(dts)
hours = sum(d for d in dts if d <= 60) / 3600

SKIP = {"slot-tell", "slot-small", "slot-wait", "found", "ready", "end", "cached"}
def cat(r):
    clone, make, stp = r.get("clone") or "", r.get("make") or "", r.get("step", "")
    if clone.endswith("/land"):
        return "lane cover" if stp in ("cover-run", "cover-build") else "lane gate (not cover)"
    if make == "check-tier":
        return "tier check"
    if make == "prewarm":
        return "pre-warm"
    if re.search(r"/\.worktrees/b\d+$", clone):
        return "builder hand-in" if make == "builder-done" else "builder checks"
    if make == "render-sync":
        return "render-sync"
    if clone.endswith("/coordinator"):
        return "coordinator"
    return "other"

spans = []
for f in glob.glob(os.path.join(events, "*.jsonl")):
    for line in open(f, errors="replace"):
        if '"Phase"' not in line:
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("ev") != "Phase" or "t1" not in r or "t0" not in r or r.get("step") in SKIP:
            continue
        a, b = ep(r["t0"]), ep(r["t1"])
        if b < lo - 3600 or a > hi or b - a < 1:
            continue
        spans.append((a, b, cat(r), r))
spans.sort(key=lambda x: x[0])
starts = [x[0] for x in spans]
maxlen = max(b - a for a, b, _, _ in spans)

def live(t, back=10):
    i = bisect.bisect_right(starts, t)
    j = bisect.bisect_left(starts, t - back - maxlen)
    return [spans[k] for k in range(j, i) if spans[k][1] >= t - back]

for s in S:
    lv = live(s["t"])
    s["cats"] = frozenset(c for _, _, c, _ in lv)
    s["btrees"] = len({r["clone"] for _, _, c, r in lv if c == "builder checks"
                       and r.get("step") in ("build", "test", "lint", "cover-run", "cover-build", "format")})

def pct(xs, q):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(q * len(xs)))] if xs else float("nan")

def mean(xs):
    xs = list(xs)
    return sum(xs) / len(xs) if xs else float("nan")

print(f"window {lo_s} .. {hi_s}: {len(S)} samples, {hours:.1f} h sampled (median step {step:.0f} s); {len(spans)} Phase spans")
print(f"host io full avg300: median {pct([s['h300'] for s in S], .5):.2f}%, 90th {pct([s['h300'] for s in S], .9):.2f}%, "
      f"99th {pct([s['h300'] for s in S], .99):.2f}%, max {max(s['h300'] for s in S):.2f}%; own share of host avg300 when host > 5%: "
      f"{mean(s['o300'] / s['h300'] for s in S if s['h300'] > 5):.2f}")
for line in (3, 5, 10):
    n = sum(1 for s in S if s["h300"] > line)
    print(f"  samples over {line:>2}% avg300: {n} ({n * step / 3600:.2f} h, {100 * n / len(S):.1f}% of samples)")

# episodes of avg300 over 5%
print("\n1. EPISODES with host avg300 over 5% (gap of 120 s or more ends one), and the categories live in them (share of samples):")
eps, cur = [], []
for s in S:
    if s["h300"] > 5:
        if cur and s["t"] - cur[-1]["t"] > 120:
            eps.append(cur); cur = []
        cur.append(s)
if cur:
    eps.append(cur)
CATS = ["lane cover", "lane gate (not cover)", "tier check", "pre-warm", "builder checks", "builder hand-in", "coordinator",
        "render-sync", "other"]
for e in eps:
    sh = {c: sum(1 for s in e if c in s["cats"]) / len(e) for c in CATS}
    print(f"  {e[0]['utc']} .. {e[-1]['utc'][11:]} {(e[-1]['t'] - e[0]['t']) / 60:5.1f} min, avg300 max {max(s['h300'] for s in e):5.1f}, "
          f"avg10 mean {mean(s['h10'] for s in e):5.1f}, builder trees at work mean {mean(s['btrees'] for s in e):.2f} | "
          + ", ".join(f"{c} {v:.0%}" for c, v in sh.items() if v >= .05))

print("\n1. ATTRIBUTION by category: samples with it live, host avg10 mean when live / not live, the share of high-io samples "
      "(avg10 over 20%) with it live, and the samples where it alone is live (avg10 mean, 90th):")
hot = [s for s in S if s["h10"] > 20]
print(f"  high-io samples (avg10 > 20%): {len(hot)} of {len(S)}; with nothing live: {sum(1 for s in hot if not s['cats'])}"
      f"; avg10 mean with nothing live {mean(s['h10'] for s in S if not s['cats']):.2f} ({sum(1 for s in S if not s['cats'])} samples)")
for c in CATS:
    on = [s for s in S if c in s["cats"]]
    off = [s for s in S if c not in s["cats"]]
    alone = [s["h10"] for s in S if s["cats"] == {c}]
    print(f"  {c:22} live {len(on):6} | avg10 live {mean(s['h10'] for s in on):6.2f} not {mean(s['h10'] for s in off):5.2f} | "
          f"in hot {sum(1 for s in hot if c in s['cats']) / max(1, len(hot)):4.0%} | alone {len(alone):5} mean {mean(alone):6.2f} 90th {pct(alone, .9):6.2f}")
# combos in hot samples
cc = collections.Counter(tuple(sorted(s["cats"])) for s in hot)
print("  the commonest category sets among the high-io samples:")
for k, v in cc.most_common(8):
    print(f"    {v:5} {', '.join(k) or '(nothing live)'}")
# lane cover sub-steps
print("  the lane tree's steps, avg10 mean where that step alone of the land tree is live:")
for stp in ("cover-build", "cover-run", "build", "test", "lint", "suite", "static", "tool-build", "format", "quick"):
    xs = []
    for s in S:
        lv = [r for _, _, c, r in live(s["t"]) if c.startswith("lane")]
        if lv and {r.get("step") for r in lv} == {stp}:
            xs.append(s["h10"])
    if xs:
        print(f"    {stp:12} {len(xs):6} samples, avg10 mean {mean(xs):6.2f}, 90th {pct(xs, .9):6.2f}")

def by_io(spans_sel, label):
    groups = collections.defaultdict(list)
    for a, b, c, r in spans_sel:
        groups[(r.get("make"), r.get("step"), tuple(r.get("crates") or []), r.get("compiled"))].append((a, b, r))
    rows = []
    for g, xs in groups.items():
        if len(xs) < 3:
            continue
        med = st.median(b - a for a, b, _ in xs)
        if med < 3:
            continue
        for a, b, r in xs:
            i, j = bisect.bisect_left(ts, a), bisect.bisect_right(ts, b + step)
            inside = S[i:j] or S[max(0, i - 1):i + 1]
            if not inside:
                continue
            rows.append(((b - a) / med, mean(s["h10"] for s in inside), mean(s["rustc"] for s in inside), b - a))
    print(f"\n2. {label}: {len(rows)} spans in groups of 3+ (median 3 s+); duration over its group's median, by the host avg10 mean over the span:")
    for lo_b, hi_b in ((0, 1), (1, 5), (5, 10), (10, 20), (20, 40), (40, 1000)):
        sel = [x for x in rows if lo_b <= x[1] < hi_b]
        if sel:
            print(f"  avg10 {lo_b:>2}-{hi_b:<4}% {len(sel):5} spans | ratio median {pct([x[0] for x in sel], .5):5.2f} p75 {pct([x[0] for x in sel], .75):5.2f} "
                  f"mean {mean(x[0] for x in sel):5.2f} | rustc mean {mean(x[2] for x in sel):5.1f} | seconds summed {sum(x[3] for x in sel) / 60:7.1f} min")
    for rlo, rhi in ((0, 6), (6, 15), (15, 1000)):
        sub = [x for x in rows if rlo <= x[2] < rhi]
        lo_io = [x[0] for x in sub if x[1] < 5]
        hi_io = [x[0] for x in sub if x[1] >= 5]
        print(f"   at rustc {rlo}-{rhi}: io < 5% {len(lo_io)} spans median {pct(lo_io, .5):.2f} | io >= 5% {len(hi_io)} spans median {pct(hi_io, .5):.2f}")
    return rows

WORK = ("build", "test", "lint", "cover-run", "cover-build")
by_io([x for x in spans if x[2] == "builder checks" and x[3].get("step") in WORK
       and x[3].get("make") in ("builder-checks", "rust-test", "crate-checks") and lo <= x[0] <= hi], "POOL BUILDERS' check spans")
by_io([x for x in spans if x[2].startswith("lane") and x[3].get("step") in WORK + ("suite", "static") and lo <= x[0] <= hi], "THE LANE'S gate spans")
by_io([x for x in spans if x[2] == "tier check" and x[3].get("step") in WORK + ("suite",) and lo <= x[0] <= hi], "THE TIER CHECK's spans")

pool = [r for r in jl(pool_log) if "utc" in r]
takes = {}
tasks = []
for r in pool:
    if r.get("event") == "take":
        takes[(r.get("tree"), r.get("detail"))] = ep(r["utc"])
    elif r.get("event") == "done" and (r.get("tree"), r.get("detail")) in takes:
        a, b = takes.pop((r.get("tree"), r.get("detail"))), ep(r["utc"])
        if lo <= a and b <= hi:
            i, j = bisect.bisect_left(ts, a), bisect.bisect_right(ts, b)
            if j > i:
                tasks.append(((b - a) / 60, mean(s["h300"] for s in S[i:j]), max(s["h300"] for s in S[i:j]), r["detail"]))
print(f"\n2. TASKS take to done in the window: {len(tasks)}; minutes by the mean host avg300 over the task:")
for lo_b, hi_b in ((0, 1), (1, 3), (3, 5), (5, 1000)):
    sel = [x[0] for x in tasks if lo_b <= x[1] < hi_b]
    if sel:
        print(f"  avg300 {lo_b}-{hi_b:<4}% {len(sel):4} tasks, minutes median {pct(sel, .5):6.1f} p75 {pct(sel, .75):6.1f}")
def rank(xs):
    o = sorted(range(len(xs)), key=lambda i: xs[i]); r = [0] * len(xs)
    for k, i in enumerate(o):
        r[i] = k
    return r
if len(tasks) > 3:
    a, b = rank([x[0] for x in tasks]), rank([x[1] for x in tasks])
    n = len(a); ma, mb = mean(a), mean(b)
    cov = sum((x - ma) * (y - mb) for x, y in zip(a, b))
    sa = sum((x - ma) ** 2 for x in a) ** .5; sb = sum((y - mb) ** 2 for y in b) ** .5
    print(f"  Spearman rho (minutes, mean avg300) {cov / sa / sb:.2f} over {n} tasks")
over = [x for x in tasks if x[2] > 5]
print(f"  tasks that met avg300 over 5% at some sample: {len(over)}: " + "; ".join(f"{x[3]} {x[0]:.0f} min (mean {x[1]:.1f}, max {x[2]:.1f})" for x in over))

print("\n3. HOST-IO STEP-DOWNS of builders-auto and host avg300 after each (and builder trees at work, mean, 10 min before / 10-30 min after):")
knobs = [r for r in jl(lane_log) if r.get("event") == "knob" and r.get("knob") == "builders-auto"]
for k in knobs:
    if "host io" not in k["why"][:12]:
        continue
    t = ep(k["utc"])
    row = []
    for m in (0, 5, 10, 20, 30, 45, 60):
        i = bisect.bisect_left(ts, t + 60 * m)
        row.append(f"+{m}m {S[i]['h300']:.1f}" if i < len(S) and S[i]["t"] - (t + 60 * m) < 60 else f"+{m}m -")
    bef = [s["btrees"] for s in S if t - 600 <= s["t"] < t]
    aft = [s["btrees"] for s in S if t + 600 <= s["t"] < t + 1800]
    print(f"  {k['utc']} {k['from']}->{k['to']}: " + ", ".join(row) + f" | at work {mean(bef):.2f} / {mean(aft):.2f}")
print("  host avg10 by pool builder trees at work (build/test/lint/cover/format span live), with and without a lane cover span live:")
for n in range(0, 6):
    a = [s["h10"] for s in S if s["btrees"] == n and "lane cover" not in s["cats"]]
    b = [s["h10"] for s in S if s["btrees"] == n and "lane cover" in s["cats"]]
    if a or b:
        print(f"    {n} trees: no lane cover {len(a):6} samples mean {mean(a):6.2f} 90th {pct(a, .9):6.2f} | lane cover {len(b):5} samples mean {mean(b):6.2f} 90th {pct(b, .9):6.2f}")
