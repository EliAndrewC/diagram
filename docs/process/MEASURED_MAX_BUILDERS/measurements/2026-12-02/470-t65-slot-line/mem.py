# 470 T65: the containers' shared memory in use by pool trees held, 2026-12-01..02 (memguard kills at about 9.3 GiB).
# argv: the sampler's samples files (mem-samples.1.jsonl mem-samples.jsonl)
import json, sys, collections
G = 1073741824; by = collections.defaultdict(list)
for fn in sys.argv[1:]:
    for l in open(fn):
        try: r = json.loads(l)
        except Exception: continue
        u = r.get('utc', '')
        if not u.startswith(('2026-12-01', '2026-12-02')): continue
        sh = r.get('shared') or {}
        if 'used' in sh: by[len(r.get('held') or [])].append((sh['used'] / G, u))
print('shared used GiB by pool trees held, 2026-12-01..02 (memguard kills at about 9.3):')
for k in sorted(by):
    xs = sorted(by[k]); n = len(xs)
    print(f'  {k} trees: {n:5} samples, p50 {xs[n//2][0]:.2f}, p99 {xs[int(n*.99)][0]:.2f}, max {xs[-1][0]:.2f} at {xs[-1][1]}, past 9.3: {sum(x>9.3 for x,_ in xs)}')
