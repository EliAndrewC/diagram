"""470 T40: the memory peaks of one builder, the correctness tier, the lane gate, and their worst coincident sum.

Reads the sampler's rows (a sample every 10 s; `shared.used` = the containers' shared slice, anon + kernel, the figure
memguard and the handout line read) and the lane's `run` events (a tier run: `tier: check`; a lane gate run: `batch`; each
with `minutes`, so its interval is [utc - minutes, utc]) and its `beside` events (a lane gate run, t0..t1). A window is attributed to one party when only it runs:
  builder: exactly one pool tree held (`held`), no tier run and no lane gate run in progress, the tier's runner not resident;
  tier:    a tier run in progress, no pool tree held, no lane gate run;
  lane:    a lane gate run in progress, no pool tree held, no tier run, the tier's runner not resident.
Each party's peak is the window's `shared.used` less the IDLE FLOOR (the median over samples with nothing held, no run, no
rustc and the tier's runner not resident: the coordinating claude, the other containers, kernel).

Usage: python3 -I peaks.py <samples.jsonl>... <lane.jsonl> [FROM] [TO]   (UTC prefixes; default 2026-12-01 .. 2026-12-03)
"""
import datetime as dt
import json
import sys

G = 2**30
args = sys.argv[1:]
lo, hi = "2026-12-01", "2026-12-03"
if len(args) >= 2 and args[-1][:2] == "20" and not args[-1].endswith(".jsonl"):
    lo, hi, args = args[-2], args[-1], args[:-2]
*samples, lane = args


def ts(u):
    return dt.datetime.strptime(u[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp()


tier_runs, lane_runs = [], []
for line in open(lane):
    try:
        r = json.loads(line)
    except ValueError:
        continue
    if not (lo <= r.get("utc", "") <= hi):
        continue
    if r.get("event") == "beside" and "t0" in r:  # a lane gate run beside the batch's fix-up ("its gate still running")
        lane_runs.append((ts(r["t0"]), ts(r["t1"]), r["batch"] + " beside"))
    if r.get("event") != "run" or "minutes" not in r:
        continue
    end = ts(r["utc"])
    (tier_runs if r.get("tier") == "check" else lane_runs).append((end - 60 * r["minutes"], end, r.get("id") or r.get("batch")))
# THE KILLED TIER RUNS write no `run` event: each runs from the tier's previous run's end to memguard's kill (its history's
# epochs, ~/.claude/memwatch/events/280 and 282: 2026-12-02T01:40:20Z and 08:43:19Z)
for kill in ("2026-12-02T01:40:20", "2026-12-02T08:43:19"):
    k = ts(kill)
    if lo <= kill <= hi:
        prev = max((x[1] for x in tier_runs if x[1] < k), default=k - 600)
        tier_runs.append((prev, k, "killed " + kill[11:]))


def inside(t, runs):
    return next((x[2] for x in runs if x[0] <= t <= x[1]), None)


rows = []
for f in samples:
    for line in open(f):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if not (lo <= r["utc"] <= hi) or not r.get("shared", {}).get("used"):
            continue
        t = ts(r["utc"])
        rows.append(dict(u=r["utc"], sh=r["shared"]["used"] / G, rustc=r["rustc"], held=len(r["held"]),
                         resident="--tier check" in r.get("top_args", ""), rss=r["top_rss"] / G,
                         stall=r["host"]["mem_full"][0], tier=inside(t, tier_runs), lane=inside(t, lane_runs),
                         cargo={p["comm"]: p["procs"] for p in r["pid_top"]}.get("cargo") if r.get("pid_top") else None))
rows.sort(key=lambda x: x["u"])


def q(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(p * len(v)))]


idle = [x["sh"] for x in rows if not x["held"] and not x["tier"] and not x["lane"] and not x["rustc"] and not x["resident"]]
floor = q(idle, 0.5)
print(f"rows {len(rows)} {rows[0]['u']} .. {rows[-1]['u']}; tier runs {len(tier_runs)}, lane gate runs {len(lane_runs)}")
print(f"IDLE FLOOR: {len(idle)} samples, median {floor:.2f} GiB (p10 {q(idle, .1):.2f}, p90 {q(idle, .9):.2f})")
res = [x["rss"] for x in rows if x["resident"]]
print(f"tier runner's own RSS when it is the top process: {len(res)} samples, median {q(res, .5):.2f}, max {max(res):.2f} GiB")


def party(label, sel):
    v = [x for x in rows if sel(x)]
    if not v:
        print(f"\n{label}: no samples")
        return None
    inc = [x["sh"] - floor for x in v]
    top = max(v, key=lambda x: x["sh"])
    print(f"\n{label}: {len(v)} samples; over the floor median {q(inc, .5):.2f} p90 {q(inc, .9):.2f} p99 {q(inc, .99):.2f} "
          f"max {max(inc):.2f} GiB (at {top['u']}: shared {top['sh']:.2f}, rustc {top['rustc']}, cargo {top['cargo']}, "
          f"held {top['held']}, tier {top['tier']}, lane {top['lane']})")
    return max(inc), q(inc, 0.99)


b = party("ONE BUILDER (held 1, no run, tier runner not resident)",
          lambda x: x["held"] == 1 and not x["tier"] and not x["lane"] and not x["resident"])
for k in range(2, 7):
    party(f"{k} BUILDERS HELD (no run, tier runner not resident)",
          lambda x, k=k: x["held"] == k and not x["tier"] and not x["lane"] and not x["resident"])
t = party("TIER RUN ALONE (held 0, no lane gate run)", lambda x: x["tier"] and not x["held"] and not x["lane"])
party("TIER RUN, at most one tree held (no lane gate run)", lambda x: x["tier"] and x["held"] <= 1 and not x["lane"])
party("TIER RUNNER RESIDENT, no tier run (idle between runs)", lambda x: x["resident"] and not x["tier"] and not x["lane"] and not x["held"])
lg = party("LANE GATE RUN ALONE (held 0, no tier run, tier runner not resident)",
           lambda x: x["lane"] and not x["held"] and not x["tier"] and not x["resident"])
party("LANE GATE RUN, at most one tree held, no tier run", lambda x: x["lane"] and x["held"] <= 1 and not x["tier"])
party("TIER RUN AND LANE GATE RUN, no tree held", lambda x: x["lane"] and x["tier"] and not x["held"])

print("\nWORST COINCIDENT: the ten highest samples")
for x in sorted(rows, key=lambda x: -x["sh"])[:10]:
    print(f"  {x['u']} shared {x['sh']:.2f} GiB, stall avg10 {x['stall']:.2f}%, held {x['held']}, rustc {x['rustc']}, "
          f"cargo {x['cargo']}, tier run {x['tier']}, lane run {x['lane']}, tier runner resident {x['resident']}")
print("\nSTALL ONSET: the lowest shared figure at which the host's full memory stall avg10 passed 1%, 5%, 20%")
for s in (1, 5, 20):
    v = [x["sh"] for x in rows if x["stall"] > s]
    print(f"  >{s}%: {len(v)} samples, lowest shared {min(v):.2f} GiB" if v else f"  >{s}%: none")
print("\nHIGHEST SHARED WITHOUT A STALL (avg10 under 1%):", f"{max(x['sh'] for x in rows if x['stall'] < 1):.2f} GiB")

print("\nBY TREES HELD AND RUNS IN PROGRESS: samples | shared p50 / p99 / max GiB | samples over 8.6 GiB")
print("held | neither run | tier run only | lane gate run only | both runs")
for k in range(0, 8):
    cells = []
    for sel in (lambda x: not x["tier"] and not x["lane"], lambda x: x["tier"] and not x["lane"],
                lambda x: x["lane"] and not x["tier"], lambda x: x["tier"] and x["lane"]):
        v = [x["sh"] for x in rows if x["held"] == k and sel(x)]
        cells.append(f"{len(v)}: {q(v, .5):.2f} / {q(v, .99):.2f} / {max(v):.2f} ({sum(1 for s in v if s > 8.6)})" if v else "-")
    print(f"{k} | " + " | ".join(cells))

# THE LINE PRICED (470 T38's rule): the handout line is 0.6 of the 10 GiB cap (6.00 GiB) less, for each runner, R less the anon
# its session holds; the sampler steps the count down on a reading past the line for MEM_LINE_DOWN_S (180 s). Approximated here
# from the samples: the tier's session holds its runner's RSS while the runner is the top process (else none: it is not resident
# or holds under the top claude, ~0.8 GiB), the lane runner's session holds the run's median over the floor (0.35 GiB) while a
# lane gate run is in progress, else none.
print("\nTHE STEP DOWN PRICED: share of samples (by trees held) whose trailing 180 s all read past the line, per reserve R")
print("R GiB each | line both idle | held 2 | held 3 | held 4 | held 5")
LANE_HELD = 0.35
for R in (1.49, 1.2, 0.9, 0.6, 0.3, 0.0):  # 1.49 GiB = 470 T38's 1.6e9 bytes
    line_of = lambda x: 6.0 - max(0.0, R - (x["rss"] if x["resident"] else 0.0)) - max(0.0, R - (LANE_HELD if x["lane"] else 0.0))
    past = {}
    for i, x in enumerate(rows):
        t = ts(x["u"])
        win = [y for y in rows[max(0, i - 25):i + 1] if t - ts(y["u"]) <= 180]
        if t - ts(win[0]["u"]) < 170:
            continue
        past.setdefault(x["held"], []).append(all(y["sh"] > line_of(y) for y in win))
    cells = [f"{100 * sum(past.get(k, [])) / max(1, len(past.get(k, []))):.1f}%" for k in (2, 3, 4, 5)]
    print(f"{R:.2f} | {6.0 - 2 * R:.2f} | " + " | ".join(cells))
