import json, statistics as st, bisect
from datetime import datetime, timezone
B = [d for d in json.load(open('/tmp/499-t69-work/builds.json')) if d['t0'].startswith('2026-12-20')]
S = []
for l in open('/tmp/499-t69-logs/samples.jsonl', errors='replace'):
    if '"2026-12-20' not in l[:30]: continue
    try: s = json.loads(l)
    except Exception: continue
    S.append((datetime.strptime(s['utc'], '%Y-%m-%dT%H:%M:%SZ').replace(tzinfo=timezone.utc).timestamp(), s.get('load1'), s.get('rustc')))
S.sort(); T = [x[0] for x in S]
def during(d):
    i, j = bisect.bisect_left(T, d['a']), bisect.bisect_right(T, d['b'])
    xs = S[i:j]
    return (st.median([x[1] for x in xs]) if xs else None, st.median([x[2] for x in xs]) if xs else None)
TOTAL = 368754
for d in B:
    d['load'], d['rustc_all'] = during(d)
    d['wall'] = d['b'] - d['a']
    w = d.get('wide') or ''
    if d.get('code') != 0: c = 'failed'
    elif "another tree's" in w: c = 'served before'
    elif d['rebuild'] is None: c = 'unknown base'
    elif d['rebuild_lines'] == 0: c = 'same base'
    elif d['rebuild_lines'] < 0.25 * TOTAL: c = 'base moved <25%'
    elif d['rebuild_lines'] < 0.75 * TOTAL: c = 'base moved 25-75%'
    else: c = 'base moved >75%'
    d['cls'] = c
json.dump(B, open('/tmp/499-t69-work/day.json', 'w'), indent=0)
order = ['same base', 'base moved <25%', 'base moved 25-75%', 'base moved >75%', 'served before', 'unknown base', 'failed']
print('%-20s %5s %8s %7s %6s %6s %6s %6s %6s' % ('class', 'n', 'sum s', 'median', 'p25', 'p75', 'wait', 'load', 'rustc'))
for c in order:
    xs = [d for d in B if d['cls'] == c]
    if not xs: continue
    w = sorted(d['wall'] for d in xs)
    q = lambda p: w[min(len(w) - 1, int(p * len(w)))]
    print('%-20s %5d %8.0f %7.0f %6.0f %6.0f %6.0f %6.1f %6.1f' % (c, len(xs), sum(w), st.median(w), q(.25), q(.75),
          sum(d['wait'] or 0 for d in xs), st.median([d['load'] for d in xs if d['load']] or [0]), st.median([d['rustc_all'] for d in xs if d['rustc_all'] is not None] or [0])))
w = [d['wall'] for d in B]; print('all', len(B), round(sum(w)), round(st.median(w)), 'wait', round(sum(d['wait'] or 0 for d in B)))
