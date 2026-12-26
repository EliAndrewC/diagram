#!/usr/bin/env python3
"""461 T162: the census's tables. python3 -I t162-census-report.py <census.jsonl>

By origin: looks seen, rustc-looks, the most at once, whether under a slot, and the episodes (runs of looks with that origin in
one tree, a gap of 6 s bridged) with their length; then the looks where unslotted compiles ran beside slotted ones; then each
`l7r-gate lane` process's RSS over the census (the tier runner's growth) and every other `l7r-*` process over 200 MB.
"""
import collections, datetime as D, json, sys

ts = lambda s: D.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()
looks = [json.loads(l) for l in open(sys.argv[1])]
print(f"looks: {len(looks)}, {looks[0]['t']} to {looks[-1]['t']}")
kind = lambda p: p["origin"].split(":")[0] if not p["origin"].startswith("checks") else p["origin"]
c, mx, slot = collections.Counter(), collections.Counter(), collections.defaultdict(set)
rssmx = collections.Counter()  # origin -> the most RSS its compiler processes held at one look, KiB
eps = collections.defaultdict(list)  # (origin, tree) -> [[t0, t1, max]]
mixed, unslot_peak = 0, (0, "", 0)
for j in looks:
    t = ts(j["t"])
    per = collections.Counter()
    for p in j["procs"]:
        k = (kind(p), p["tree"].replace("diagram-backlog", "") or "clone")
        per[k] += 1; c[kind(p)] += 1; slot[kind(p)].add(p["slot"])
    rs_by = collections.Counter()
    for p in j["procs"]:
        rs_by[kind(p)] += p["rss_kb"]
    for o, r in rs_by.items():
        rssmx[o] = max(rssmx[o], r)
    by = collections.Counter()
    for (o, tr), n in per.items():
        by[o] += n
        e = eps[(o, tr)]
        if e and t - e[-1][1] <= 6:
            e[-1][1] = t; e[-1][2] = max(e[-1][2], n)
        else:
            e.append([t, t, n])
    for o, n in by.items():
        mx[o] = max(mx[o], n)
    un = sum(1 for p in j["procs"] if not p["slot"])
    if un and any(p["slot"] for p in j["procs"]):
        mixed += 1
    if un > unslot_peak[0]:
        unslot_peak = (un, j["t"], len(j["procs"]))
print("\norigin              rustc-looks  most at once  RSS max GiB  under a slot  episodes (tree: count, seconds each)")
for o, n in c.most_common():
    trees = sorted((tr, e) for (oo, tr), e in eps.items() if oo == o)
    desc = "; ".join(f"{tr}: {len(e)}, " + ",".join(f"{e1 - e0 + 2:.0f}" for e0, e1, _ in e) for tr, e in trees)
    print(f"{o:20} {n:10}  {mx[o]:12}  {rssmx[o] / 2**20:11.2f}  {sorted(slot[o])!s:12}  {desc}")
print(f"\nlooks with an unslotted compile beside a slotted one: {mixed} of {len(looks)}; the most unslotted at once: {unslot_peak[0]} at {unslot_peak[1]} ({unslot_peak[2]} compiler processes in all)")
lanes = collections.defaultdict(list)
for j in looks:
    for x in j["lanes"]:
        lanes[(x["pid"], x.get("comm", "l7r-gate"), x["args"][:50])].append((j["t"], x["rss_kb"]))
print("\nl7r-* processes (every `lane` one, any other over 200 MB): pid, first and last look, RSS MiB first / max / last")
for (pid, comm, a), v in sorted(lanes.items(), key=lambda kv: kv[1][0][0]):
    rs = [r for _, r in v]
    if "lane" in a or len(v) > 1 or max(rs) > 600_000:
        print(f"  {pid:8} {comm:15} {a:50} {v[0][0]} - {v[-1][0]} ({len(v)} looks)  {rs[0] / 1024:.0f} / {max(rs) / 1024:.0f} / {rs[-1] / 1024:.0f}")
big = [rs for (pid, comm, a), v in lanes.items() if "lane" not in a for rs in [[r for _, r in v]]]
print(f"  other l7r-* over 200 MB: {len(big)} processes, RSS max {max((max(r) for r in big), default=0) / 1024:.0f} MiB, median of their maxima {sorted(max(r) for r in big)[len(big) // 2] / 1024 if big else 0:.0f} MiB")
# the guard's hook processes (`l7r-guard.good`, over 200 MB): the most alive at one look, and their RSS together then
best = (0, 0, "")
for j in looks:
    g = [x["rss_kb"] for x in j["lanes"] if x.get("comm") == "l7r-guard.good"]
    if (len(g), sum(g)) > best[:2]:
        best = (len(g), sum(g), j["t"])
print(f"  guard hook processes over 200 MB: at most {best[0]} at one look ({best[2]}), {best[1] / 2**20:.2f} GiB together; looks with any: "
      f"{sum(1 for j in looks if any(x.get('comm') == 'l7r-guard.good' for x in j['lanes']))} of {len(looks)}")
