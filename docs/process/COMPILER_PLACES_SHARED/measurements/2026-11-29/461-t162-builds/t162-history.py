#!/usr/bin/env python3
"""461 T162: over the recorded samples, how much of the compiling ran with no slot-bounded Phase line open.

T162_UNTIL=<ISO> python3 -I t162-history.py

For every 10 s sample of the clone's sampler, the `Phase` lines of the event logs that span it are sorted into three classes:
CHECKS (a build, test, lint, cover-build, cover-run or stage step of a builder's checks, a landing or the correctness tier - each
under a slot, a wide one or the small lane), PREWARM (a handout's pre-warm, step `prewarm`: under a slot taken only where two
are spare) and NONE. A sample's rustc count is booked to the highest class open. Rustc in a sample with NONE open ran outside
every slot-bounded step: a tool or guard rebuild (`l7r-gate.sh`, `l7r-guard.sh`: `cargo build --profile tool`, no slot, no
Phase line), a rust-analyzer's own `cargo check`, or a build a Phase line does not record. Each such episode is listed with
the pool log's events of the 10 minutes before it (a take, a pre-warm start, the lane) so its cause can be read.
"""
import bisect, collections, datetime as D, glob, json, os

GIT = "/diagram/.clones/diagram-backlog/.git"
ts = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
iso = lambda t: D.datetime.fromtimestamp(t, D.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
UNTIL = ts(os.environ.get("T162_UNTIL", "2026-11-29T20:00:00Z"))
WINDOWS = (("11-28", ts("2026-11-28T00:00:00Z"), ts("2026-11-29T00:00:00Z")),
           ("11-29 from 08:46Z", ts("2026-11-29T08:46:00Z"), UNTIL))
COMPILE = {"build", "test", "lint", "cover-build", "cover-run", "stage"}

samples = []
for f in sorted(glob.glob(GIT + "/l7r-events/samples/mem-samples*.jsonl")):
    for l in open(f):
        try:
            j = json.loads(l)
        except ValueError:
            continue
        samples.append((ts(j["utc"]), j))
samples.sort(key=lambda x: x[0])

ph = []
for f in glob.glob(GIT + "/l7r-events/*.jsonl"):
    for raw in open(f, "rb"):
        if b'"Phase"' not in raw or (b"2026-11-28" not in raw and b"2026-11-29" not in raw):
            continue
        try:
            j = json.loads(raw.replace(b"\0", b""))
            a, b = ts(j["t0"]), ts(j["t1"])
        except (ValueError, KeyError):
            continue
        if j.get("ev") != "Phase" or j.get("scratch"):
            continue
        step = j.get("step")
        cls = "prewarm" if step == "prewarm" else ("checks" if step in COMPILE else None)
        if cls:
            ph.append((a, b, cls, j.get("clone", "").split("/")[-1], j.get("make"), step,
                       ",".join(c.split("/")[-1] for c in j.get("crates", []))[:40]))
ph.sort()
starts = [p[0] for p in ph]
MAXSPAN = max((p[1] - p[0] for p in ph), default=0)


def open_at(t):
    i = bisect.bisect_right(starts, t)
    j = bisect.bisect_left(starts, t - MAXSPAN)
    return [p for p in ph[j:i] if p[1] >= t]


pool = []
for l in open(GIT + "/builder-pool.log"):
    try:
        j = json.loads(l)
        pool.append((ts(j["utc"]), j["event"], j.get("tree", "").split("/")[-1], j.get("detail", "")[:50]))
    except (ValueError, KeyError):
        pass
pool.sort()

for name, lo, hi in WINDOWS:
    rows = [(t, j) for t, j in samples if lo <= t < hi]
    print(f"\n==== window {name}: {iso(lo)} to {iso(hi)}, {len(rows)} samples of 10 s ====")
    rs = collections.Counter(); n = collections.Counter(); mx = collections.Counter(); anon_mx = collections.Counter()
    booked = []
    for t, j in rows:
        o = open_at(t)
        cls = "checks" if any(p[2] == "checks" for p in o) else ("prewarm" if o else "none")
        r = j.get("rustc", 0)
        rs[cls] += r; n[cls] += 1; mx[cls] = max(mx[cls], r); anon_mx[cls] = max(anon_mx[cls], j["anon"])
        booked.append((t, j, cls, o))
    # a lower bound on rustc outside every recorded step: one cargo call runs at most JOBS rustc (its default -j, the cores), so
    # a sample's rustc past JOBS x the compiling Phase lines open is a build no line records (assumes one cargo call a line)
    JOBS = 22
    over = [(t, j, max(0, j.get("rustc", 0) - JOBS * len(o))) for t, j, k, o in booked]
    print(f"rustc past {JOBS} x the open lines (a lower bound on unrecorded builds): {sum(1 for x in over if x[2] > 0)} samples, "
          f"{sum(x[2] for x in over)} rustc-samples, the largest {max((x[2] for x in over), default=0)} at "
          f"{iso(max(over, key=lambda x: x[2])[0]) if over else '-'}")
    tot = sum(rs.values()) or 1
    print("class    samples  rustc-samples  share   max rustc  max anon GiB   samples with rustc>=12")
    for c in ("checks", "prewarm", "none"):
        hi12 = sum(1 for t, j, k, o in booked if k == c and j.get("rustc", 0) >= 12)
        print(f"{c:8} {n[c]:7}  {rs[c]:13}  {100 * rs[c] / tot:5.1f}%  {mx[c]:9}  {anon_mx[c] / 2**30:12.2f}   {hi12}")
    # episodes: runs of consecutive NONE samples with rustc > 0 (a gap of one sample bridged)
    eps, cur = [], None
    for t, j, k, o in booked:
        if k == "none" and j.get("rustc", 0) > 0:
            if cur and t - cur["t1"] <= 20:
                cur["t1"] = t; cur["n"] += 1; cur["rs"] += j["rustc"]; cur["mx"] = max(cur["mx"], j["rustc"]); cur["anon"] = max(cur["anon"], j["anon"])
            else:
                cur = {"t0": t, "t1": t, "n": 1, "rs": j["rustc"], "mx": j["rustc"], "anon": j["anon"], "held": len(j.get("held", []))}
                eps.append(cur)
    big = [e for e in eps if e["mx"] >= 6 or e["n"] >= 3]
    print(f"\nrustc with no slot-bounded step open: {len(eps)} episodes, {sum(e['n'] for e in eps)} samples; {len(big)} of them of 6+ rustc or 30 s+:")
    near = collections.Counter()
    for e in sorted(big, key=lambda e: -e["rs"])[:25]:
        before = [p for p in pool if e["t0"] - 600 <= p[0] <= e["t1"] and p[1] in ("take", "prewarm", "lane", "release", "builds-on", "done")]
        kinds = sorted({p[1] for p in before})
        print(f"  {iso(e['t0'])} - {iso(e['t1'])}  {e['n']:3} samples  rustc max {e['mx']:2} sum {e['rs']:4}  anon max {e['anon'] / 2**30:.2f}  trees {e['held']}  pool events in the 10 min before: {kinds}")
        for p in before[-4:]:
            print(f"      {iso(p[0])} {p[1]:8} {p[2]:22} {p[3]}")
    for e in big:
        before = {p[1] for p in pool if e["t0"] - 600 <= p[0] <= e["t1"]}
        near["after a take/prewarm" if before & {"take", "prewarm"} else ("after a lane event only" if "lane" in before else "no pool event")] += 1
    print("  the big episodes by what came before:", dict(near))
    # the top samples by rustc, what was open
    print("\nthe 15 highest-rustc samples and what was open:")
    for t, j, k, o in sorted(booked, key=lambda x: -x[1].get("rustc", 0))[:15]:
        c = collections.Counter((p[3].replace("diagram-backlog", "") or "clone", p[4], p[5]) for p in o)
        print(f"  {iso(t)} rustc {j.get('rustc', 0):2} anon {j['anon'] / 2**30:.2f} held {len(j.get('held', []))} class {k}: {dict(c)}")
    print("\nthe 12 highest-anon samples: rustc, the compiling lines open, and rustc past 22 x those lines:")
    for t, j, k, o in sorted(booked, key=lambda x: -x[1]["anon"])[:12]:
        c = collections.Counter((p[3].replace("diagram-backlog", "") or "clone", p[4], p[5]) for p in o)
        print(f"  {iso(t)} anon {j['anon'] / 2**30:.2f} rustc {j.get('rustc', 0):2} past {max(0, j.get('rustc', 0) - 22 * len(o)):2} held {len(j.get('held', []))}: {dict(c)}")
    # pre-warm volume
    pw = [p for p in ph if p[2] == "prewarm" and lo <= p[0] < hi]
    takes = [p for p in pool if p[1] == "prewarm" and lo <= p[0] < hi]
    secs = sum(p[1] - p[0] for p in pw)
    print(f"\npre-warm: {len(takes)} pre-warms started, {len(pw)} crate builds, {secs / 60:.1f} build-minutes, {secs / max(1, len(takes)) / 60:.2f} minutes a handout")

# THE LAUNCHER'S LEAD: from a handout's `prewarm` pool line to its pre-warm's first Phase line (a `slot-tell`, written once the
# `l7r-rust` launcher is built and the moved crates are read) - an upper bound on the launcher's unslotted tool rebuild, since it
# also holds the reading of the moved crates and any wait for two spare slots before the first telling.
tell = collections.defaultdict(list)
for f in glob.glob(GIT + "/l7r-events/*.jsonl"):
    for raw in open(f, "rb"):
        if b'"make":"prewarm"' not in raw:
            continue
        try:
            j = json.loads(raw.replace(b"\0", b""))
            tell[j.get("clone", "").split("/")[-1]].append(ts(j["t0"]))
        except (ValueError, KeyError):
            pass
for v in tell.values():
    v.sort()
for name, lo, hi in WINDOWS:
    leads, none = [], 0
    for t, ev, tree, det in pool:
        if ev != "prewarm" or not lo <= t < hi:
            continue
        v = tell.get(tree, [])
        i = bisect.bisect_left(v, t)
        if i < len(v) and v[i] - t < 1800:
            leads.append(v[i] - t)
        else:
            none += 1
    leads.sort()
    q = lambda p: leads[min(len(leads) - 1, int(p * len(leads)))] if leads else float("nan")
    print(f"\n{name}: the launcher's lead, handout to its pre-warm's first line: n {len(leads)}, median {q(0.5):.1f} s, 90th {q(0.9):.1f} s, max {leads[-1] if leads else 0:.1f} s; {none} pre-warms wrote no line within 30 min (nothing moved, or ended first)")
