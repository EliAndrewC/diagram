# How long promotion's runs of the rust tests took, before and after its fill (S1811): python3 promotion.py <events dir>
# A run is the `run` of the check-tier lines in the promotion tree: first start to last end; `fill` is its shared-fill line.
import collections, datetime, json, statistics as st, sys
when = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
R = collections.defaultdict(lambda: [1e18, 0, 0, 0])
for l in open(sys.argv[1] + '/_unassigned.jsonl', errors='replace'):
    if '"check-tier"' not in l or '/.worktrees/check"' not in l: continue
    try: d = json.loads(l)
    except ValueError: continue
    if d.get('ev') != 'Phase' or d['t0'] < '2026-12-25T17:43': continue
    r = R[d['run'], 0]; a, b = when(d['t0']), when(d['t1'])
    r[0] = min(r[0], a); r[1] = max(r[1], b)
    if d['step'] == 'shared-fill': r[2] += b - a
    if d['step'] == 'build': r[3] += d.get('compiled', 0)
def show(name, a, b):
    X = [r for r in R.values() if when(a) <= r[1] < when(b) and r[3]]
    for what, f in (('whole run', lambda r: r[1] - r[0]), ('without its fill', lambda r: r[1] - r[0] - r[2])):
        s = sorted(map(f, X))
        print(f'{name}, {what}: {len(s)} runs that compiled, median {st.median(s)/60:.1f} min, mean {st.mean(s)/60:.1f}, slowest tenth from {s[int(.9*len(s))]/60:.1f}, longest {s[-1]/60:.1f}, sum {sum(s)/60:.0f}')
show('before', '2026-12-25T17:43:05Z', '2026-12-26T17:07:27Z'); show('after', '2026-12-26T17:43:06Z', '2026-12-27T17:43:05Z')
