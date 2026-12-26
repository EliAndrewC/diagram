"""What the documentation trees take, from the sampler's `kinds`, by how many of them hold a process at both ends of the time between two samples."""
import json, statistics as st, sys
from datetime import datetime as D

f = lambda s: D.fromisoformat(s.replace("Z", "+00:00")).timestamp()
A, B = f(sys.argv[1]), f(sys.argv[2])
rows = {}
for n in (".1", ""):
    try:
        lines = open(f"/diagram/.git/l7r-events/samples/mem-samples{n}.jsonl")
    except FileNotFoundError:
        continue
    for l in lines:
        try:
            r = json.loads(l)
        except ValueError:
            continue
        if "kinds" in r and A <= f(r["utc"]) < B:
            rows[r["utc"]] = r
rows = [rows[k] for k in sorted(rows)]
G = 2**30
q = lambda v, p: sorted(v)[round((len(v) - 1) * p)] if v else float("nan")
kind = lambda r, k: r["kinds"].get(k, {})


def used(x, y, k):
    a, b = kind(x, k), kind(y, k)
    return sum(max(0, b[t][1] - a[t][1]) for t in b if t in a) / 100


pairs = [(x, y, f(y["utc"]) - f(x["utc"])) for x, y in zip(rows, rows[1:])]
pairs = [p for p in pairs if 0 < p[2] <= 120]
print(f"{rows[0]['utc']}..{rows[-1]['utc']} samples {len(rows)} hours {sum(p[2] for p in pairs)/3600:.2f}")
for k in ("light", "research"):
    each = [v[0] / G for r in rows for v in kind(r, k).values()]
    print(f"{k}: a tree GiB median {q(each,.5):.2f} p90 {q(each,.9):.2f} max {max(each, default=0):.2f}; tree-samples {len(each)}")
    work = [p for p in pairs if kind(p[1], k)]
    s = sum(p[2] for p in work)
    c = [used(x, y, k) for x, y, _ in work]
    th = sum(g * len(kind(y, k)) for _, y, g in work)
    if s:
        rate = [u / p[2] for u, p in zip(c, work)]
        print(f"  hours with one or more {s/3600:.2f}; tree-hours {th/3600:.2f}; processor seconds {sum(c):.0f}, the largest between two samples {max(c):.0f}; cores while at work {sum(c)/s:.2f}, a tree {sum(c)/th:.2f}; between two samples median {q(rate,.5):.2f} p90 {q(rate,.9):.2f} max {max(rate):.2f}")
        by = {}
        for (x, y, g), u in zip(work, c):
            for t in kind(y, k):
                held = [n for n in y["held"]]
                e = by.setdefault(t, [0, 0]); e[0] += g
                e[1] += max(0, kind(y, k)[t][1] - kind(x, k).get(t, kind(y, k)[t])[1]) / 100
        print("  by tree (hours, processor s):", {t: (round(a / 3600, 2), round(b)) for t, (a, b) in by.items()})
print("documentation trees at work | hours | their cores | compiled trees at the middle | compiled trees' own cores | rustc | processor stall | memory full stall | load, middle / 90th")
for n in sorted({len(kind(p[1], "light")) for p in pairs}):
    w = [p for p in pairs if len(kind(p[1], "light")) == n]
    s = sum(p[2] for p in w)
    up = lambda key: 100 * sum(max(0, y[key] - x[key]) for x, y, _ in w) / 1e6 / s
    L = [y["load1"] for _, y, _ in w]
    print(f"{n} | {s/3600:.2f} | {sum(used(x,y,'light') for x,y,_ in w)/s:.2f} | {q([len(kind(y,'code')) for _,y,_ in w],.5)} | {sum(used(x,y,'code') for x,y,_ in w)/s:.1f} | {st.mean(y['rustc'] for _,y,_ in w):.1f} | {up('cpu_some_us'):.0f}% | {up('mem_full_us'):.1f}% | {q(L,.5):.0f} / {q(L,.9):.0f}")
print("documentation task | tree | minutes with a process | processor s | cores | largest GiB")
takes = []
for l in open("/diagram/.git/builder-pool.log", errors="replace"):
    if '"event":"take"' in l and "/light" in l:
        e = json.loads(l)
        takes.append((f(e["utc"]), e["tree"].rsplit("/", 1)[1], e["detail"]))
by = {}
for x, y, g in pairs:
    for t, v in kind(y, "light").items():
        who = [d for at, tree, d in takes if tree == t and at <= f(y["utc"])]
        e = by.setdefault((who[-1] if who else "?", t), [0, 0, 0])
        e[0] += g
        e[1] += max(0, v[1] - kind(x, "light").get(t, v)[1]) / 100
        e[2] = max(e[2], v[0] / G)
for (who, t), (s, u, m) in by.items():
    print(f"{who} | {t} | {s/60:.1f} | {u:.0f} | {u/s:.2f} | {m:.2f}")
print(f"tasks {len(by)}, cores by task median {q([u/s for s,u,_ in by.values()],.5):.2f}")
for n in sorted({w for w, _ in by}):
    rest = [v for (w, _), v in by.items() if w != n]
    print(f"without {n}: tree-hours {sum(v[0] for v in rest)/3600:.2f}, cores a tree {sum(v[1] for v in rest)/sum(v[0] for v in rest):.2f}")
