# S2588: the first plan review of each task on Sonnet, of any type, by price. usage: sonnet.py <the lines of s2568-after/runs.py>
import sys, re, json, random, statistics as st
one = {}
for r in sorted(map(json.loads, open(sys.argv[1])), key=lambda r: r['t0']):
    m = re.search(r'feature (\S+), task ([ST]\d+)', r['first'])
    if r['who'] == 'plan-review' and 'sonnet' in r['model'] and m: one.setdefault(m[0], r)
p = [r['price'] / 1e3 for r in one.values()]; random.seed(2588)
b = sorted(st.mean(random.choices(p, k=len(p))) for _ in range(4000))
print(len(p), 'first rounds, mean %.0f k (%.0f to %.0f by chance), middle %.0f k' % (st.mean(p), b[100], b[3899], st.median(p)), 'from', min(r['t0'] for r in one.values()))
