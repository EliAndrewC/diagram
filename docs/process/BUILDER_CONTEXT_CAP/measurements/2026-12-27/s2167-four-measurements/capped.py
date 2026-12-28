# Are the records why builders reach the 300,000-token cap? And a second way to the carried figure: bytes at 2.27 a token.
import json, sys
sys.argv = ['x']; src = open('carried.py').read().split("S = defaultdict")[0]; exec(src)
med = lambda x: sorted(x)[len(x) // 2] if x else 0
G = {'cap': [], 'under': []}; alt = [0, 0, 0]
for l in open('sessions.jsonl'):
    s = json.loads(l)
    if not s['first'].startswith('BUILDER-BRIEF'): continue
    C = [e for e in s['ev'] if isinstance(e, dict)]
    if len(C) < 5: continue
    ctx = [sum(c['u'][:4]) for c in C]; pk = max(range(len(C)), key=lambda i: ctx[i])
    by = defaultdict(float)
    for i, c in enumerate(C[:pk]):
        for t in c['tools']: by[cls(t)] += t[4][0] / 2.27
    for i, c in enumerate(C):
        for t in c['tools']:
            if cls(t) == 'feature and task records': alt[0] += t[4][0] / 2.27; alt[1] += t[4][0] / 2.27 * max(0, len(C) - i - 2)
    alt[2] += sum(ctx)
    G['cap' if ctx[pk] >= 300000 else 'under'].append((ctx[pk], by, ctx[0], sum(c['u'][4] for c in C[:pk])))
print('second way: records %.1fM tokens, carried %.0fM, share of input %.3f' % (alt[0] / 1e6, alt[1] / 1e6, (alt[0] + alt[1]) / alt[2]))
for k, g in G.items():
    print(k, 'sessions', len(g), 'median peak', med([x[0] for x in g]), 'first call', med([x[2] for x in g]), 'output to the peak', med([x[3] for x in g]))
    for c in ('code', 'feature and task records', 'process documents', 'other calls', 'handoff files'):
        v = [x[1][c] for x in g]; print('  %-26s median %.0f mean %.0f, mean share of the peak %.3f' % (c, med(v), sum(v) / len(v), sum(a / x[0] for a, x in zip(v, g)) / len(v)))
g = G['cap']
for c in ('code', 'feature and task records', 'process documents'):
    print('of the capped, would have peaked under 300k without', c, sum(x[0] - x[1][c] < 300000 for x in g), 'of', len(g), '; holding it to the median of those under the cap:', sum(x[0] - max(0, x[1][c] - med([y[1][c] for y in G['under']])) < 300000 for x in g))
