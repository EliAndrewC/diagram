"""470 T100: do compiles run outside the build slots, and what do the tree-level memory lines cost?

python3 -I bypass.py HOLDS EVENTS_DIR SAMPLES... POOL_LOG LANE_LOG FROM TO > out.txt
(HOLDS ~/.cache/l7r-build-slots/holds.jsonl; EVENTS_DIR the git common dir's l7r-events; POOL_LOG builder-pool.log;
LANE_LOG l7r-lane/lane.jsonl; FROM/TO ISO UTC.)

1. Each build-slot start mark (slot/mark.rs) is joined to the first Phase line of its step and crates (a tool build's name)
   whose t1 is at or after its t0, in its clone or naming none (measure holders' loose join, 470 T75); an unclosed mark is given
   60 s. A sample with rustc > 0 is COVERED where any slot span, widened by TOL s each side, contains it.
2. The tree-level memory lines' cost: the handout's memory-refused lines (builder_tree/memuse.rs) and the count-refused lines,
   each joined to the builders-auto knob move before it and the task's next take.
"""
import bisect, collections, datetime as dt, glob, json, os, sys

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

def key(r):
    c = r.get("crates") or ([r["name"]] if r.get("name") else [])
    return (r.get("step", ""), tuple(c))

holds, events, *rest = sys.argv[1:]
samples_files, pool_log, lane_log, lo_s, hi_s = rest[:-4], rest[-4], rest[-3], rest[-2], rest[-1]
lo, hi = ep(lo_s), ep(hi_s)
GIB = 2**30

marks = jl(holds)
closes = collections.defaultdict(list)
for f in glob.glob(os.path.join(events, "*.jsonl")):
    for line in open(f, errors="replace"):
        if '"Phase"' not in line:
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("ev") == "Phase" and "t1" in r:
            closes[key(r)].append((ep(r["t1"]), r.get("clone", "")))
for k in closes:
    closes[k].sort()
spans, unclosed = [], 0
for m in marks:
    t0 = ep(m["t0"])
    cs = closes.get(key(m), [])
    t1 = None
    for t, clone in cs[bisect.bisect_left(cs, (t0,)):][:50]:
        if not clone or clone == m.get("clone"):
            t1 = t
            break
    if t1 is None or t1 - t0 > 3600:
        unclosed += 1
        t1 = t0 + 60
    spans.append((t0, t1, m))
spans.sort(key=lambda s: s[0])
starts = [s[0] for s in spans]
samples = [s for f in samples_files for s in jl(f) if lo <= ep(s["utc"]) <= hi]
print(f"1. slot marks {len(marks)} ({marks[0]['t0']} .. {marks[-1]['t0']}), {unclosed} unclosed; samples in window {len(samples)}")

def live(t, tol):
    i = bisect.bisect_right(starts, t + tol)
    return [spans[j] for j in range(max(0, i - 400), i) if spans[j][0] - tol <= t <= spans[j][1] + tol]

comp = [s for s in samples if s.get("rustc", 0) > 0]
for tol in (5, 20):
    unc = [s for s in comp if not live(ep(s["utc"]), tol)]
    print(f"   tol {tol:>2} s: rustc>0 samples {len(comp)}, outside every slot span {len(unc)}"
          f" (max rustc {max((s['rustc'] for s in unc), default=0)}, max used {max((s['mem_use']['used'] for s in unc), default=0)/GIB:.2f} GiB)")
    if tol == 20:
        for s in unc:
            print(f"     {s['utc']} rustc {s['rustc']} used {s['mem_use']['used']/GIB:.2f} top {[p['comm'] for p in s['pid_top']][:5]}")
notree = [s for s in comp if not s.get("held")]
print(f"   rustc>0 with no pool tree held (the sampler's `held`, pool trees): {len(notree)};"
      f" of them outside every slot span at 20 s: {sum(1 for s in notree if not live(ep(s['utc']), 20))}")
top = sorted(samples, key=lambda s: -s["mem_use"]["used"])
seen = []
for s in top:
    t = ep(s["utc"])
    if any(abs(t - u) < 900 for u in seen):
        continue
    seen.append(t)
    print(f"   peak {s['utc']} {s['mem_use']['used']/GIB:.2f} GiB rustc {s['rustc']} trees {s['held']}")
    for a, b, m in live(t, 0):
        print(f"      {m.get('slot'):5} {m.get('clone')} {m.get('make')} {m.get('step')} {len(m.get('crates') or [])} crates {m.get('name','')}")
    if len(seen) == 3:
        break

pool = [r for r in jl(pool_log) if "utc" in r]
knobs = [r for r in jl(lane_log) if r.get("event") == "knob" and r.get("knob") == "builders-auto"]
def took(r):
    tk = [p for p in pool if p.get("event") == "take" and p.get("detail") == r["detail"] and p["utc"] >= r["utc"]]
    return (ep(tk[0]["utc"]) - ep(r["utc"])) / 60 if tk else float("nan")
print("2. handout memory refusals (memory-refused) in window, and the minutes to the task's take:")
for r in pool:
    if r.get("event") == "memory-refused" and lo <= ep(r["utc"]) <= hi:
        mu = r["mem_use"]
        print(f"   {r['utc']} {r['detail']:10} {r['why']:5} used {mu['used']/GIB:.2f} line {mu['line']/GIB:.2f}  took after {took(r):.1f} min")
print("   count refusals (count-refused), the builders-auto move before each, and the minutes to the take:")
for r in pool:
    if r.get("event") == "count-refused" and lo <= ep(r["utc"]) <= hi:
        k = [k for k in knobs if k["utc"] <= r["utc"]][-1]
        print(f"   {r['utc']} {r['detail']:10} held {r['held']} count {k['to']} ({k['utc'][11:19]}: {k['why'][:58]})  took after {took(r):.1f} min")
inwin = [k for k in knobs if lo <= ep(k["utc"]) <= hi]
prev = [k for k in knobs if ep(k["utc"]) < lo]
cur, t, hours = (prev[-1]["to"] if prev else "?"), lo, collections.Counter()
for k in inwin:
    hours[cur] += (ep(k["utc"]) - t) / 3600
    cur, t = k["to"], ep(k["utc"])
hours[cur] += (hi - t) / 3600
downs = collections.Counter(("memory" if "memory" in k["why"][:40] else k["why"][:24]) for k in inwin if int(k["to"]) < int(k["from"]))
print(f"   builders-auto hours at each count: {dict((c, round(h, 2)) for c, h in sorted(hours.items()))}; step-downs by reason {dict(downs)}")
