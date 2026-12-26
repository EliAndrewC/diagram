import json, collections
import os
rows = json.load(open(os.path.dirname(os.path.abspath(__file__)) + '/rows.json'))
def grp(r): return 'builder' if r['tree'].startswith('b') else r['tree']
out = []
for g in ('builder', 'src', 'land', 'all'):
    rs = [r for r in rows if (g == 'all' or grp(r) == g) and r['out'] in ('built', 'failed') and (r['secs'] or 0) > 1]
    if not rs: continue
    kn = [r for r in rs if r['known']]
    b = sum(r['secs'] for r in rs)
    line = [g, len(rs), len(kn), round(b)]
    for v in ('cut', 'wired'):
        a = sum(r[v + '_secs_after'] for r in rs)
        served = sum(1 for r in kn if not r[v + '_build'])
        smaller = sum(1 for r in kn if r[v + '_build'] and r[v + '_secs_after'] < r['secs'])
        larger = sum(1 for r in kn if r[v + '_build'] and r[v + '_secs_after'] > r['secs'])
        line += [v, served, smaller, larger, round(a), round(b - a)]
    out.append(line)
print('group builds(secs>1) known before_s | variant served smaller larger after_s saved_s')
for l in out: print(*l)
# per area: how often each program would have been rebuilt among known builder builds
for v in ('cut', 'wired'):
    c = collections.Counter(p for r in rows if r['known'] and r['out'] in ('built','failed') for p in r[v + '_build'])
    n = collections.Counter(p for r in rows if r['known'] and r['out'] in ('built','failed') for p in r['need'])
    print(v, {p: f"{c[p]}/{n[p]}" for p in sorted(n)})
tasks = sorted({(r['tree'], r.get('task')) for r in rows if r['tree'].startswith('b')})
print(len(tasks), 'builder (tree, task) pairs with an l7r-gate ask:', tasks)
