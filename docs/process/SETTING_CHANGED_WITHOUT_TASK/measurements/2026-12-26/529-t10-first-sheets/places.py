"""Compares the hours at each count of documentation places: memory, stalls, load, hand-ins, from the kept samples and the pool's log."""
import json, re, statistics as st, subprocess, sys
from datetime import datetime as D

f = lambda s: D.fromisoformat(s.replace("Z", "+00:00")).timestamp()
SPANS = [  # count, from, to
    (9, "2026-12-24T22:47:00Z", "2026-12-25T04:47:46Z"),
    (17, "2026-12-25T04:47:46Z", "2026-12-25T04:54:20Z"),
    (25, "2026-12-25T04:54:20Z", "2026-12-25T05:24:34Z"),
    (15, "2026-12-25T05:54:34Z", "2026-12-25T11:24:34Z"),
]
if len(sys.argv) > 1:
    SPANS = [(int(a.split("=")[0]), *a.split("=")[1].split("..")) for a in sys.argv[1:]]
rows = []
for n in (".2", ".1", ""):
    for l in open(f"/diagram/.git/l7r-events/samples/mem-samples{n}.jsonl"):
        try:
            r = json.loads(l)
        except ValueError:
            continue
        rows.append(r)
done = []
for l in open("/diagram/.git/builder-pool.log", errors="replace"):
    if '"event":"done"' in l:
        e = json.loads(l)
        done.append((f(e["utc"]), "light" in e.get("tree", ""), e.get("commit")))
q = lambda v, p: sorted(v)[int((len(v) - 1) * p)] if v else float("nan")
G = 2**30
for count, a, b in SPANS:
    A, B = f(a), f(b)
    w = [r for r in rows if A <= f(r["utc"]) < B]
    if len(w) < 2:
        print(count, a, "no samples")
        continue
    secs = f(w[-1]["utc"]) - f(w[0]["utc"])
    up = lambda k: 100 * sum(max(0, y[k] - x[k]) for x, y in zip(w, w[1:])) / 1e6 / secs
    lights = [{k: v for k, v in r.get("tree_pss", {}).items() if k not in r["held"]} for r in w]
    codes = [{k: v for k, v in r.get("tree_pss", {}).items() if k in r["held"]} for r in w]
    each = [v / G for x in lights for v in x.values()]
    cpu = [r["own"]["cpu_some"][0] for r in w if "own" in r]
    io = [r["own"]["io_full"][0] for r in w if "own" in r]
    h = (B - A) / 3600
    print(f"count {count} {a[5:16]}..{b[5:16]} {h:.1f}h samples {len(w)} limit {w[-1]['max']/G:.0f} GiB")
    print(f"  light trees seen median {q([len(x) for x in lights],.5)} max {max(len(x) for x in lights)}; code trees {q([len(x) for x in codes],.5)}; rustc median {q([r['rustc'] for r in w],.5)}")
    print(f"  a light tree GiB median {q(each,.5):.2f} p90 {q(each,.9):.2f}; all light median {q([sum(x.values())/G for x in lights],.5):.2f} max {max(sum(x.values())/G for x in lights):.2f}; all code median {q([sum(x.values())/G for x in codes],.5):.2f}")
    print(f"  anon GiB median {q([r['anon']/G for r in w],.5):.2f} p90 {q([r['anon']/G for r in w],.9):.2f} peak {max(r['anon']/G for r in w):.2f}; current median {q([r['cur']/G for r in w],.5):.2f}")
    print(f"  mem stall some {up('mem_some_us'):.1f}% full {up('mem_full_us'):.1f}%; cpu stall {up('cpu_some_us'):.1f}% (own avg60 median {q(cpu,.5):.0f}%); load median {q([r['load1'] for r in w],.5):.0f} p90 {q([r['load1'] for r in w],.9):.0f}; disk full avg60 median {q(io,.5):.1f}%; oom {w[-1]['oom_kill']-w[0]['oom_kill']}")
    d = [x for x in done if A <= x[0] < B]
    print(f"  hand-ins an hour: all {len(d)/h:.1f}, from light trees {sum(x[1] for x in d)/h:.1f}, others {sum(not x[1] for x in d)/h:.1f}")
