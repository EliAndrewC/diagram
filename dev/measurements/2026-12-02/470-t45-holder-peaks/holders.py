"""470 T45: each build-slot holder kind's memory peak, against slot.rs's 2.0 GiB a wide build.

Reads every `Phase` line of the event logs (l7r-events/*.jsonl) whose step compiles or runs tests - build, cover-build,
tool-build, prewarm, lint, test, cover-run, suite - and the sampler's rows (one every 10 s; `shared.used`, the figure memguard
and the handout line read). A holder's span is [t0, t1], its start moved past its own `slot-wait` / `slot-small` wait (same
clone and make, inside the span). A `build` or `lint` whose `slot-small` line has code 0 took the small lane; every other
build, cover-build, tool-build and prewarm a wide slot; test, cover-run and suite take none (461 T252).

A holder is CLEAN when no other such span, from any tree, overlaps its own and the sample before it shows no rustc. Its peak is
the highest `shared.used` inside its span less its BASE (the lowest sample in the 30 s before it starts) - the memory it added
alone. Holders under 20 s are left out (two samples at the most).

Usage: python3 -I holders.py <events dir> <samples.jsonl>... [FROM] [TO]   (UTC prefixes)
"""
import collections
import datetime as dt
import glob
import json
import statistics
import sys

G = 2**30
args = sys.argv[1:]
# --at FROM TO: print each sample in [FROM, TO] with every span live at it, and stop (the kill bursts)
at = None
if args[:1] == ["--at"]:
    at, args = (args[1], args[2]), args[3:]
lo, hi = "2026-12-01T02:37", "2026-12-03"
if len(args) >= 3 and args[-1][:2] == "20" and not args[-1].endswith(".jsonl"):
    lo, hi, args = args[-2], args[-1], args[:-2]
events_dir, *samples = args


def ts(u):
    return dt.datetime.strptime(u[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp() + float(
        "0" + u[19:23] if u[19:20] == "." else 0)


WORK = {"build", "cover-build", "tool-build", "prewarm", "lint", "test", "cover-run", "suite"}
WAIT = {"slot-wait", "slot-small"}
work, waits = [], collections.defaultdict(list)
seen = set()
for f in glob.glob(events_dir + "/*.jsonl"):
    for line in open(f, errors="replace"):
        if '"Phase"' not in line:
            continue
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if r.get("ev") != "Phase" or "t0" not in r or not (lo <= r.get("t1", "") <= hi) or r.get("scratch"):
            continue
        key = (r["step"], r["t0"], r.get("clone"), r.get("make"))
        if key in seen:  # one line copied into two logs
            continue
        seen.add(key)
        if r["step"] in WAIT:
            waits[(r.get("clone"), r.get("make"))].append((ts(r["t0"]), ts(r["t1"]), r["step"], r.get("code")))
        elif r["step"] in WORK:
            work.append(r)


def kind(r):
    s, m = r["step"], r.get("make") or ""
    if s == "build":
        return "test build (%s)" % ("tier" if m == "check-tier" else "lane gate" if m == "done" else "builder")
    if s == "cover-build":
        n = len(r.get("crates") or [])
        return "coverage build %s (%s)" % ("workspace" if n >= 10 else "1-9 crates", "lane gate" if m in ("done", "land") else "builder")
    if s == "tool-build":
        return "tool build (%s)" % (r.get("name") or "?")
    if s == "suite":
        return "hooks suite (%s)" % ("tier" if m == "check-tier" else "lane gate" if m == "done" else "other")
    return {"prewarm": "pre-warm", "lint": "lint", "test": "test run", "cover-run": "coverage run"}[s]


import bisect

for v in waits.values():
    v.sort()
# A WAIT'S OWNER: the step of its tree and make that holds it inside its span and began last before it - a lane gate's make runs
# its steps side by side, so a wait inside a long step (a coverage build) is often a later step's
owner = {}
by_tm = collections.defaultdict(list)
for idx, r in enumerate(work):
    by_tm[(r.get("clone"), r.get("make"))].append((ts(r["t0"]), ts(r["t1"]), idx))
for key, ws in waits.items():
    cand = sorted(by_tm.get(key, []))
    for wa, wb, step, code in ws:
        best = None
        for a, b, idx in cand[:bisect.bisect_right(cand, (wa + 0.05, float("inf"), 0))]:
            if a <= wa + 0.05 and wb <= b + 0.05:
                best = idx
        if best is not None:
            owner.setdefault(best, []).append((wa, wb, step, code))
spans = []
for idx, r in enumerate(work):
    a, b = ts(r["t0"]), ts(r["t1"])
    lane = None
    for wa, wb, step, code in owner.get(idx, []):
        if step == "slot-small":
            lane = code
        if wb > a:
            a = wb
    k = kind(r)
    if r["step"] in ("build", "lint"):
        slot = "small" if lane == 0 else "wide"
    elif r["step"] in ("cover-build", "tool-build", "prewarm"):
        slot = "wide"
    else:
        slot = "none"
    spans.append(dict(a=a, b=b, kind=k, slot=slot, clone=r.get("clone"), crates=r.get("crates") or [r.get("name")],
                      t0=r["t0"]))

rows = []
for f in samples:
    for line in open(f, errors="replace"):
        try:
            s = json.loads(line)
        except ValueError:
            continue
        u = s.get("utc") or s.get("t") or ""
        if not (lo <= u <= hi) or "shared" not in s:
            continue
        rows.append((ts(u), s["shared"]["used"] / G, s.get("rustc", 0), u[:19]))
rows.sort()
times = [x[0] for x in rows]

import bisect

spans.sort(key=lambda x: x["a"])
starts = [x["a"] for x in spans]
if at:
    for t, used, rustc, u in rows:
        if at[0] <= u <= at[1]:
            live = [h for h in spans if h["a"] <= t <= h["b"]]
            print("%s %5.2f rustc %2d  %s" % (u[11:], used, rustc, "; ".join(
                "%s %s %s [%s] %+ds" % (h["kind"], h["slot"], (h["clone"] or "?").split("diagram-backlog")[-1] or "clone",
                                         ",".join(c.split("/")[-1] for c in h["crates"] if c), t - h["a"]) for h in live)))
    sys.exit(0)
# THREE READINGS of the memory a holder adds: its span's highest sample less its BASE (the lowest sample in the 30 s before it
# holds), counted only where the span overlaps no other span of the class named:
#   ALONE   - no other compile (any slot) and no test run, coverage run or hooks suite, from any tree;
#   NO-WIDE - no other wide holder (the small lane's builds and lints, and unslotted runs, may run beside it): the reading that
#             matters to the wide slot's 2.0 GiB, since the lane has its own 1.42 GiB share;
#   ANY     - every span, whatever ran beside it: an UPPER bound, the neighbors' growth counted in.
READS = {
    "ALONE": lambda o: True,
    "NO-WIDE": lambda o: o["slot"] == "wide",
    "ANY": lambda o: False,
}
res_ = {r: collections.defaultdict(list) for r in READS}
for i, h in enumerate(spans):
    if h["b"] - h["a"] < 20:
        continue
    j0, j1 = bisect.bisect_left(times, h["a"]), bisect.bisect_right(times, h["b"])
    inside = rows[j0:j1]
    before = rows[bisect.bisect_left(times, h["a"] - 30):j0]
    if not inside or not before:
        continue
    base = min(x[1] for x in before)
    top = max(inside, key=lambda x: x[1])
    near = [o for o in spans[max(0, i - 600):i + 600] if o is not h and o["a"] < h["b"] and o["b"] > h["a"]]
    for name, counts in READS.items():
        if not any(counts(o) for o in near):
            res_[name][h["kind"]].append((top[1] - base, top[1], max(x[2] for x in inside), h["b"] - h["a"], top[3], h["slot"],
                                          ",".join(c.split("/")[-1] for c in h["crates"] if c)[:40], base))

alls = collections.Counter(h["kind"] for h in spans if h["b"] - h["a"] >= 20)
slotof = collections.defaultdict(collections.Counter)
for h in spans:
    if h["b"] - h["a"] >= 20:
        slotof[h["kind"]][h["slot"]] += 1
print("window %s .. %s; %d samples; %d spans of 20 s or more" % (lo, hi, len(rows), sum(alls.values())))
for name in READS:
    print()
    print("%s: GiB added over the span's base" % name)
    print("%-28s %5s %-18s %5s %24s %5s %5s %5s  %s" % ("kind", "spans", "slots", "n", "added p50 / p90 / max", "rustc", "base",
                                                     "top", "the max's span"))
    for k in sorted(alls, key=lambda k: -max([x[0] for x in res_[name][k]] or [-9])):
        v = res_[name][k]
        sl = " ".join("%s %d" % kv for kv in slotof[k].most_common())
        if not v:
            print("%-28s %5d %-18s %5d" % (k, alls[k], sl, 0))
            continue
        inc = sorted(x[0] for x in v)
        q = lambda p: inc[min(len(inc) - 1, int(p * len(inc)))]
        w = max(v)
        print("%-28s %5d %-18s %5d %7.2f %7.2f %7.2f %5d %5.2f %5.2f  %s %ds %s [%s]" % (
            k, alls[k], sl, len(v), q(0.5), q(0.9), w[0], w[2], w[7], w[1], w[4], w[3], w[5], w[6]))

# THE REGRESSION: shared.used at each sample = floor + sum over groups of (the group's live spans x its mean cost). Ordinary least
# squares, solved by Gauss-Jordan on the normal equations (no numpy here). A group's coefficient is the MEAN memory one live span of
# it adds - not its peak; it is the cross-check of the census's peaks over the whole window, where no span ran alone.
def group(k):
    return k.split(" (")[0]


groups = sorted({group(h["kind"]) for h in spans})
cols = ["floor"] + groups
X, Y = [], []
live_by = sorted(spans, key=lambda x: x["a"])
for t, used, rustc, u in rows:
    x = [1.0] + [0.0] * len(groups)
    for h in live_by[max(0, bisect.bisect_left(starts, t - 4000) ):bisect.bisect_right(starts, t)]:
        if h["a"] <= t <= h["b"]:
            x[1 + groups.index(group(h["kind"]))] += 1
    X.append(x)
    Y.append(used)
n = len(cols)
A = [[sum(X[r][i] * X[r][j] for r in range(len(X))) for j in range(n)] + [sum(X[r][i] * Y[r] for r in range(len(X)))]
     for i in range(n)]
for c in range(n):
    p = max(range(c, n), key=lambda r: abs(A[r][c]))
    A[c], A[p] = A[p], A[c]
    for r in range(n):
        if r != c and A[c][c]:
            f = A[r][c] / A[c][c]
            A[r] = [a - f * b for a, b in zip(A[r], A[c])]
beta = [A[i][n] / A[i][i] if A[i][i] else 0.0 for i in range(n)]
res = [Y[r] - sum(b * x for b, x in zip(beta, X[r])) for r in range(len(X))]
print()
print("REGRESSION over %d samples (residual sd %.2f GiB): GiB a live span adds, on the mean" % (
    len(X), statistics.pstdev(res)))
for c, b in zip(cols, beta):
    m = sum(x[cols.index(c)] for x in X) / len(X)
    print("  %-16s %6.2f   (live on the mean %.2f, at most %d)" % (c, b, m, max(x[cols.index(c)] for x in X)))


# THE HIGH SAMPLES BY WHAT RAN: each sample's live coverage builds and the count of other wide holders; the highest sample with no
# coverage build live is the peak the other holders reach together
def cov(t):
    return [h for h in spans if h["a"] <= t <= h["b"] and h["kind"].startswith("coverage build")]


print()
print("THE HIGH SAMPLES: with a coverage build live, or none")
for edge in (8.0, 8.6, 9.0, 9.3):
    hi_rows = [r for r in rows if r[1] >= edge]
    with_cov = [r for r in hi_rows if cov(r[0])]
    print("  >= %.1f GiB: %4d samples, %4d with a coverage build live (%.0f%%)" % (
        edge, len(hi_rows), len(with_cov), 100.0 * len(with_cov) / max(1, len(hi_rows))))
no_cov = sorted((r for r in rows if not cov(r[0])), key=lambda r: -r[1])[:8]
print("  the highest with none live:")
for t, used, rustc, u in no_cov:
    live = [h for h in spans if h["a"] <= t <= h["b"] and h["slot"] != "none"]
    print("    %s %5.2f rustc %2d  %s" % (u, used, rustc, "; ".join("%s %s %s" % (
        h["kind"], h["slot"], (h["clone"] or "?").split("diagram-backlog")[-1] or "clone") for h in live) or "-"))
wsz = collections.Counter()
for h in spans:
    if h["kind"].startswith("coverage build"):
        wsz[(h["kind"], "workspace" if len(h["crates"]) >= 20 else "%d crates" % len(h["crates"]))] += 1
print("  coverage builds by size: " + "; ".join("%s %s %d" % (k[0], k[1], v) for k, v in sorted(wsz.items())))
