"""470 T69: the handout line's REFUSE_FRAC recalibrated on the samples taken after 470 T48 (landed 2026-12-02T10:44:43Z).

Reads the sampler's rows (a sample every 10 s): `shared.used` (the containers' shared slice, anon + kernel - the figure the
handout line and memguard read, GiB here), `held` (the pool trees held) and `mem_use.reserve` (the bytes the handout line took
off for the two runners at that sample, 470 T38/T41). Prints:

  1. the peaks per trees held (p50 / p99 / max, samples over 8.6 GiB);
  2. the cost of one more held tree: the median shared reading's slope over the held count (least squares on the medians);
  3. per candidate REFUSE_FRAC f, with the line 10 GiB * f less the sample's own reserve:
       open   - the share of samples at which the line would hand a tree out (reading at or under the line),
       step   - the share whose trailing 180 s all read past it (the sampler's step-down, MEM_LINE_DOWN_S),
       worst  - over every sample at which the line would hand out, the highest reading in the following W s plus ONE
                more tree's cost (item 2): the peak a handout at that moment could lead to. The largest f whose worst stays
                under the 9.3 GiB design ceiling (470 T40: memguard killed only above the sampler's 9.33) is the answer.

Usage: python3 -I price.py <samples.jsonl>... [FROM] [TO]   (UTC prefixes)
"""
import datetime as dt
import json
import sys

G = 2**30
CEIL = 9.3
W = 900  # the window after a handout over which its peak is read: a fresh tree's pre-warm and first check run, a GUESS
args = sys.argv[1:]
lo, hi = "2026-12-02T10:45", "2026-12-03"
if len(args) >= 2 and not args[-1].endswith(".jsonl"):
    lo, hi, args = args[-2], args[-1], args[:-2]


def ts(u):
    return dt.datetime.strptime(u[:19], "%Y-%m-%dT%H:%M:%S").replace(tzinfo=dt.timezone.utc).timestamp()


rows = []
for f in args:
    for line in open(f):
        try:
            r = json.loads(line)
        except ValueError:
            continue
        if not (lo <= r.get("utc", "") <= hi) or not r.get("shared", {}).get("used") or "reserve" not in r.get("mem_use", {}):
            continue
        rows.append(dict(u=r["utc"], t=ts(r["utc"]), sh=r["shared"]["used"] / G, held=len(r["held"]),
                         res=r["mem_use"]["reserve"] / G, cap=r["shared"]["max"] / G, rustc=r["rustc"]))
rows.sort(key=lambda x: x["t"])


def q(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(p * len(v)))]


print(f"rows {len(rows)} {rows[0]['u']} .. {rows[-1]['u']}; cap {rows[-1]['cap']:.2f} GiB")
print("\n1. PEAKS BY TREES HELD: samples | shared p50 / p99 / max GiB (samples over 8.6) | at the max")
meds = []
for k in range(0, 8):
    v = [x for x in rows if x["held"] == k]
    if not v:
        continue
    s = [x["sh"] for x in v]
    top = max(v, key=lambda x: x["sh"])
    meds.append((k, q(s, 0.5), len(v)))
    print(f"  held {k}: {len(v)} | {q(s, .5):.2f} / {q(s, .99):.2f} / {max(s):.2f} ({sum(1 for y in s if y > 8.6)}) | "
          f"{top['u']} rustc {top['rustc']}")
pts = [(k, m) for k, m, n in meds if n >= 50]
mk = sum(k for k, _ in pts) / len(pts)
mm = sum(m for _, m in pts) / len(pts)
slope = sum((k - mk) * (m - mm) for k, m in pts) / sum((k - mk) ** 2 for k, _ in pts)
tree = max(slope, 0.3)  # never under T40's 0.2-0.3 GiB a held tree
print(f"\n2. ONE MORE TREE: the medians' slope over held (counts with 50+ samples) {slope:.2f} GiB; priced at {tree:.2f}")

print(f"\n3. REFUSE_FRAC PRICED (line = cap * f - the sample's reserve; worst = a handout's next {W} s peak + {tree:.2f})")
print("  f | line, both idle (reserve 1.80) | open | step (180 s past) | worst after a handout | at | near the line (0.5 under) | shifted to the line")
nxt = []
j = 0
for i, x in enumerate(rows):  # the highest reading in (t, t + W]
    j = max(j, i)
    while j + 1 < len(rows) and rows[j + 1]["t"] - x["t"] <= W:
        j += 1
    nxt.append(max(y["sh"] for y in rows[i:j + 1]))
for f in (0.6, 0.62, 0.65, 0.68, 0.7, 0.72, 0.75, 0.8, 0.85):
    line = lambda x: x["cap"] * f - x["res"]
    opn = [i for i, x in enumerate(rows) if x["sh"] <= line(x)]
    step = 0
    n = 0
    for i, x in enumerate(rows):
        win = [y for y in rows[max(0, i - 25):i + 1] if x["t"] - y["t"] <= 180]
        if x["t"] - win[0]["t"] < 170:
            continue
        n += 1
        step += all(y["sh"] > line(y) for y in win)
    wi = max(opn, key=lambda i: nxt[i])
    near = [nxt[i] + tree for i in opn if rows[i]["sh"] > line(rows[i]) - 0.5]
    shift = max(line(x) + nxt[i] - x["sh"] + tree for i, x in enumerate(rows))
    print(f"  {f:.2f} | {10 * f - 1.8:.2f} | {100 * len(opn) / len(rows):.1f}% | {100 * step / n:.1f}% | "
          f"{nxt[wi] + tree:.2f} | {rows[wi]['u']} (read {rows[wi]['sh']:.2f}, held {rows[wi]['held']}) | "
          f"{max(near):.2f} ({len(near)} samples) | {shift:.2f}")

rise = sorted(nxt[i] - x["sh"] for i, x in enumerate(rows))
print(f"\n4. THE RISE: a sample's next {W} s peak less its reading, p50 {q(rise, .5):.2f} p99 {q(rise, .99):.2f} max {rise[-1]:.2f} GiB;"
      f" the line a handout at it can reach the ceiling from: {CEIL} - max rise - one tree = {CEIL - rise[-1] - tree:.2f} GiB,"
      f" i.e. f = {(CEIL - rise[-1] - tree + 1.8) / 10:.3f} with both runners idle (reserve 1.80)")

print(f"\n5. THE RISE BY THE READING IT STARTS FROM (a handout at a reading sees the rise that follows such readings):")
print("  reading band GiB | samples | rise p50 / p99 / max | reading + max rise + one tree")
for a in (3.0, 3.5, 4.0, 4.5, 5.0, 5.5, 6.0, 6.5, 7.0, 7.5):
    v = [(nxt[i] - x["sh"], x["sh"]) for i, x in enumerate(rows) if a <= x["sh"] < a + 0.5]
    if v:
        r = sorted(d for d, _ in v)
        print(f"  {a:.1f}-{a + 0.5:.1f} | {len(v)} | {q(r, .5):.2f} / {q(r, .99):.2f} / {r[-1]:.2f} | "
              f"{max(d + s for d, s in v) + tree:.2f}")
