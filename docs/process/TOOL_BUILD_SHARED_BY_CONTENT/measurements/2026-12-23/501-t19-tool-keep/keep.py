# usage: python3 -I keep.py <asks.log> <holds.jsonl> <store dir> [499's secs.out: seconds the rotated holds log lost]
# 501 T19: replays the store's log under each keep rule: rebuilds of a key kept before, those a rule avoids, their seconds, the disk held
import json, sys, os, glob, collections
from datetime import datetime, timezone
def ts(s): return datetime.strptime(s[:19], '%Y-%m-%dT%H:%M:%S').replace(tzinfo=timezone.utc).timestamp()
holds = collections.defaultdict(list)
for l in open(sys.argv[2]):
    try: d = json.loads(l)
    except ValueError: continue
    if d.get('ev') == 'Hold' and d.get('step') == 'tool-build': holds[(d['clone'].split('/')[-1], d['name'])].append(ts(d['t0']))
rows = [l.rstrip('\n').split('\t') for l in open(sys.argv[1])]
rows = [(ts(p[0]), p[0], p[1].split('/')[-1], p[2], p[3], p[4]) for p in rows if len(p) >= 5]
size = {}
for b in {r[3] for r in rows}:
    s = [int(open(f).read()) for f in glob.glob(f'{sys.argv[3]}/{b}.*/size')]
    size[b] = max(s) if s else 0
old = {}
if len(sys.argv) > 4:
    for l in open(sys.argv[4]):
        p = l.split()
        if len(p) == 5 and p[4].isdigit(): old[tuple(p[:3])] = int(p[4])
def secs(t, tr, b, iso):
    if (iso, tr, b) in old: return old[(iso, tr, b)]
    trees, names = ((tr, 'coordinator'), (b, 'l7r-tools')) if tr == 'src' else ((tr,), (b,))
    h = [x for a in trees for n in names for x in holds[(a, n)] if x <= t and t - x < 3600]
    return t - max(h) if h else 0
last = collections.defaultdict(dict); reps = []
for i, (t, iso, tr, b, k, o) in enumerate(rows):
    L = last[b]
    if o == 'built' and k in L:
        reps.append((iso, tr, b, sum(1 for x in L.values() if x > L[k]), (t - rows[L[k]][0]) / 3600, secs(t, tr, b, iso)))
    if o in ('built', 'served', 'waited'): L[k] = i
days = (rows[-1][0] - rows[0][0]) / 86400
print(f'{rows[0][1]} to {rows[-1][1]}, {days:.2f} days, {sum(r[5]=="built" for r in rows)} built')
print('repeats of a kept key', len(reps), round(sum(r[5] for r in reps)), 's; no hold found', sum(r[5] == 0 for r in reps))
byb = collections.defaultdict(lambda: [0, 0]); byd = collections.defaultdict(lambda: [0, 0]); byt = collections.defaultdict(lambda: [0, 0])
for r in reps:
    for g, key in ((byb, r[2]), (byd, r[0][:10]), (byt, r[1])): g[key][0] += 1; g[key][1] += round(r[5])
for n, g in (('program', byb), ('day', byd), ('tree', byt)): print(n, dict(sorted(g.items(), key=lambda x: -x[1][1])))
def disk(rule):  # rule(rank, age_h) -> kept; peak and mean bytes over the log's last 24 h, pruned at every put
    L = collections.defaultdict(dict); cur = []; 
    for t, iso, tr, b, k, o in rows:
        if o in ('built', 'served', 'waited'): L[b].pop(k, None); L[b][k] = t
        if o == 'built':
            ks = list(L[b].items())[::-1]
            L[b] = dict([(q, u) for n, (q, u) in enumerate(ks) if rule(n, (t - u) / 3600)][::-1])
            if t > rows[-1][0] - 86400: cur.append(sum(size[x] * len(y) for x, y in L.items()))
    return max(cur) / 1e9, sum(cur) / len(cur) / 1e9
rules = [(f'keep {n}', lambda r, a, n=n: r < n) for n in (12, 18, 24, 36, 48, 73, 100)]
rules += [(f'12 or used in {h} h', lambda r, a, h=h: r < 12 or a < h) for h in (2, 4, 6, 8, 12, 24)]
rules += [(f'{f} or used in {h} h, at most 64', lambda r, a, h=h, f=f: r < f or (a < h and r < 64)) for f in (4, 6, 12) for h in (7, 8, 10)]
rules += [(f'used in {h} h', lambda r, a, h=h: r < 1 or a < h) for h in (2, 4, 6, 12, 24)]
print('rule | avoided | seconds | min/day | GB peak last day | GB mean')
for n, f in rules:
    a = [r for r in reps if f(r[3], r[4])]; s = sum(r[5] for r in a); p, m = disk(f)
    print(f'{n} | {len(a)} | {s:.0f} | {s/60/days:.1f} | {p:.1f} | {m:.1f}')
for r in sorted(reps, key=lambda r: -r[5])[:200]: print('%s %s %s rank %d age %.1fh %ds' % r)
# a floor's own worth: the copies served today that a rule would have built instead
last = collections.defaultdict(dict); serv = []
for i, (t, iso, tr, b, k, o) in enumerate(rows):
    L = last[b]
    if o in ('served', 'waited') and k in L: serv.append((sum(1 for x in L.values() if x > L[k]), (t - rows[L[k]][0]) / 3600, iso, tr, b))
    if o in ('built', 'served', 'waited'): L[k] = i
print('served', len(serv), 'lost under each floor beside 8 h:', {f: sum(r >= f and a >= 8 for r, a, *_ in serv) for f in (1, 2, 4, 6, 8, 12)})
for x in serv:
    if x[0] >= 1 and x[1] >= 8: print('served rank %d age %.1fh %s %s %s' % x)
