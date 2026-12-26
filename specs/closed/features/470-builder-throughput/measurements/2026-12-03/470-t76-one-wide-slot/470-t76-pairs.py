"""470 T76: the observed shared.used where two wide holders were live at one sample, by whether one was a workspace coverage
build, from `make holder-peaks AT="FROM TO"`'s per-sample listing (its first sample's date given; the clock's wrap moves the day)."""
import collections, re, sys, datetime as dt
path, day, t48 = sys.argv[1], sys.argv[2], sys.argv[3]  # t48: ISO when the lane tree held 470 T48 (-j 10)
d = dt.date.fromisoformat(day); prev = None
rows = []
for line in open(path):
    m = re.match(r"(\d\d:\d\d:\d\d)\s+([\d.]+) rustc\s+(\d+)\s*(.*)$", line.rstrip("\n"))
    if not m:
        continue
    if prev and m.group(1) < prev:
        d += dt.timedelta(days=1)
    prev = m.group(1)
    utc = "%sT%s" % (d.isoformat(), m.group(1))
    spans = []
    for s in filter(None, m.group(4).split("; ")):
        k = re.match(r"(.*?) (wide|small|none|overflow) ", s)
        if k:
            spans.append((k.group(1), k.group(2)))
    rows.append((utc, float(m.group(2)), int(m.group(3)), spans))
groups = collections.defaultdict(list)
for utc, used, rustc, spans in rows:
    wide = [k for k, s in spans if s == "wide"]
    ws = any("workspace" in k for k in wide)
    era = "post-T48 (-j 10)" if utc >= t48 else "pre-T48 (-j 22)"
    key = (era, "workspace + %d other wide" % (len(wide) - 1) if ws else "%d wide, no workspace" % len(wide))
    groups[key].append((used, utc, rustc, spans))
q = lambda v, p: v[min(len(v) - 1, int(p * len(v)))]
print("%-18s %-30s %6s %6s %6s %6s  %s" % ("era", "live wide holders", "n", "p50", "p90", "max", "the max's sample"))
for key in sorted(groups):
    v = sorted(groups[key])
    u = [x[0] for x in v]
    top = v[-1]
    print("%-18s %-30s %6d %6.2f %6.2f %6.2f  %s rustc %d [%s]" % (key[0], key[1], len(u), q(u, .5), q(u, .9), u[-1], top[1],
          top[2], "; ".join("%s %s" % s for s in top[3])[:160]))
