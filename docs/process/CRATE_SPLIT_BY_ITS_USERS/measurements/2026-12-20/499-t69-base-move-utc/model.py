import json, statistics as st, collections
B = json.load(open('/tmp/499-t69-work/day.json'))
RATE = 51.1 / 300.966  # s a kline at -j 4, T32's core edit (whole binary, mean of 3)
def exp(lines): return 1.0 + RATE * lines / 1000
rows = collections.defaultdict(lambda: [0, 0.0, 0.0, 0.0, []])
for d in B:
    L = d['all_rebuild_lines'] if d['all_rebuild_lines'] is not None else (d['edit_rebuild_lines'] if d['task_commits'] else None)
    d['expect'] = exp(L) if L is not None else None
    d['expect_edit'] = exp(d['edit_rebuild_lines']) if d['task_commits'] else None
    k = d['cls']
    r = rows[k]; r[0] += 1; r[1] += d['wall']; r[2] += d['expect'] or 0; r[3] += d['expect_edit'] or 0
    if d['expect']: r[4].append(d['wall'] / d['expect'])
json.dump(B, open('/tmp/499-t69-work/day.json', 'w'), indent=0)
print('%-20s %4s %7s %9s %9s %7s' % ('class', 'n', 'wall', 'exp all', 'exp edit', 'x ratio'))
T = [0, 0, 0, 0]
for k, r in rows.items():
    print('%-20s %4d %7.0f %9.0f %9.0f %7.2f' % (k, r[0], r[1], r[2], r[3], st.median(r[4]) if r[4] else 0))
    for i in range(4): T[i] += r[i]
print('total', T[0], round(T[1]), round(T[2]), round(T[3]))
known = [d for d in B if d['expect']]
print('known', len(known), 'wall', round(sum(d['wall'] for d in known)), 'expected', round(sum(d['expect'] for d in known)),
      'edit-only', round(sum(d['expect_edit'] or 0 for d in known)))
# by make target
m = collections.defaultdict(lambda: [0, 0, 0])
for d in B:
    x = m[d.get('make') or '-']; x[0] += 1; x[1] += d['wall']; x[2] += d['wait'] or 0
for k, v in sorted(m.items(), key=lambda kv: -kv[1][1]): print(' make', k, v[0], round(v[1]), 'wait', round(v[2]))
