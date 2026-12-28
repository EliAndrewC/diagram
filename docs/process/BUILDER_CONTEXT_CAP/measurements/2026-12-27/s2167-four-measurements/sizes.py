# Tokens and minutes a task against the size and age of the feature it stood in, from the usage log. One value a task: its hand-in line
# and its later `after` lines added. Size: the tasks the feature had handed in before it, in the log, and all the ids it holds in specs/.
import json, os, re, random, glob
from collections import defaultdict
ROOT = '/diagram/.worktrees/light12/specs/'
med = lambda x: sorted(x)[len(x) // 2] if x else 0
m = lambda x: sum(x) / len(x) if x else 0
ids, state, dirs = {}, {}, {}
for d in glob.glob(ROOT + 'open/features/*') + glob.glob(ROOT + 'closed/features/*'):
    f = os.path.basename(d).split('-')[0]
    if not f.isdigit(): continue
    t = {x[1] for p in glob.glob(d + '/tasks/**/*.md', recursive=True) for x in [re.search(r'(?:^|\.)(T\d+)', os.path.basename(p))] if x}
    for p in glob.glob(d + '/tasks*.md') + glob.glob(d + '/archive/**/*.md', recursive=True):
        if '/tasks' not in p[len(d):]: continue
        t |= set(re.findall(r'^- \[.\] (T\d+)', open(p, errors='replace').read(), re.M))
    n = 0
    for r, _, x in os.walk(d): n += sum(os.path.getsize(r + '/' + y) for y in x if 'measurements' not in r)
    ids[f] = len(t); state[f] = 'closed' if '/closed/' in d else 'open'; dirs[f] = n
A = {}; order = defaultdict(int); L = []
for l in open('/diagram/.git/l7r-events/usage/usage.jsonl'):
    r = json.loads(l)
    if 'tasks' in r: L.append(r)
L.sort(key=lambda r: r['utc'])
for r in L:
    if not isinstance(r.get('tokens'), dict) or not isinstance(r.get('minutes'), dict): continue
    k = (r['feature'], tuple(r['tasks']))
    if 'after' in r and k not in A: continue
    if k not in A:
        order[r['feature']] += len(r['tasks'])
        ty = [p.get('kind') for p in r['parts'] if p.get('type') == 'builder' and p.get('kind')]
        A[k] = dict(f=r['feature'], day=r['utc'][:10], at=order[r['feature']], n=len(r['tasks']), kind=ty[0] if ty else '?', code=False, tok=0, w=0, out=0, min=0, turns=0, model=(r['parts'] or [{}])[0].get('model'))
    a = A[k]; t = r['tokens']; a['code'] |= bool(r.get('builds'))
    a['tok'] += t['total']; a['out'] += t['output']; a['w'] += t['fresh'] + 2 * t['cache_write'] + .1 * t['cache_read'] + 5 * t['output']; a['min'] += r['minutes'].get('wall') or 0; a['turns'] += r['turns'] if isinstance(r['turns'], int) else 0
V = [a for a in A.values() if a['n'] == 1 and a['tok'] > 0 and a['kind'] not in ('fixup', '?') and a['f'] != 'main']
print('tasks', len(V), 'of', len(A), 'lines of a hand-in;', min(a['day'] for a in V), 'to', max(a['day'] for a in V))
import collections; print(collections.Counter(a['kind'] for a in V))
def row(n, g):
    if g: print('%-34s n %4d  tokens M median %.2f mean %.2f  weighted M median %.2f  minutes median %.1f  turns %.0f  output k %.0f  tokens/output %.0f' % (n, len(g), med([a['tok'] for a in g]) / 1e6, m([a['tok'] for a in g]) / 1e6, med([a['w'] for a in g]) / 1e6, med([a['min'] for a in g]), med([a['turns'] for a in g]), med([a['out'] for a in g]) / 1e3, med([a['tok'] / max(1, a['out']) for a in g])))
st = [a for a in V if a['f'] == 'standalone']; F = [a for a in V if a['f'] in ids]
size = lambda a: ids[a['f']]
B = [('under 30 tasks', 0, 30), ('30 to 59', 30, 60), ('60 to 99', 60, 100), ('100 or more', 100, 10**6)]
print('features by all the ids they hold:', sorted((ids[f], f, state[f], dirs[f] // 1000, sum(a['f'] == f for a in F)) for f in {a['f'] for a in F}))
print('\nby the feature\'s size, all kinds'); row('standalone (no feature)', st)
for n, a, b in B: row(n, [x for x in F if a <= size(x) < b])
print('\nfix builders alone'); row('standalone', [x for x in st if x['kind'] == 'fix'])
for n, a, b in B: row(n, [x for x in F if a <= size(x) < b and x['kind'] == 'fix'])
print('\nfeatures of under 30 against 100 or more'); row('under 30', [x for x in F if size(x) < 30]); row('100 or more', [x for x in F if size(x) >= 100])
print('\nwithin a feature: its earlier against its later half of hand-ins (features with 20 or more)')
d = []
def rank(v):
    o = sorted(range(len(v)), key=lambda i: v[i]); r = [0] * len(v)
    for i, j in enumerate(o): r[j] = i
    return r
def rho(x, y):
    x, y = rank(x), rank(y); a, b = m(x), m(y); return sum((p - a) * (q - b) for p, q in zip(x, y)) / (sum((p - a)**2 for p in x) * sum((q - b)**2 for q in y))**.5
for f in sorted({a['f'] for a in F}):
    g = sorted((a for a in F if a['f'] == f and a['kind'] == 'fix'), key=lambda a: a['at'])
    if len(g) < 20: continue
    h = len(g) // 2; x, y = med([a['tok'] for a in g[:h]]), med([a['tok'] for a in g[h:]]); d.append(y / x)
    print('  %s n %d first %.2fM later %.2fM' % (f, len(g), x / 1e6, y / 1e6))
print('  later over first, median %.2f, higher in %d of %d' % (med(d), sum(q > 1 for q in d), len(d)))
g = [a for a in F if a['kind'] == 'fix']
r0 = rho([size(a) for a in g], [a['tok'] for a in g]); fs = sorted({a['f'] for a in g}); by = {f: [a for a in g if a['f'] == f] for f in fs}; random.seed(1); z = []
for _ in range(1000):
    s = [a for f in random.choices(fs, k=len(fs)) for a in by[f]]; z.append(rho([size(a) for a in s], [a['tok'] for a in s]))
z.sort(); print('rank correlation of size and tokens, fix tasks %.3f (95%% %.3f to %.3f, features drawn again), %d tasks, %d features' % (r0, z[25], z[974], len(g), len(fs)))
r = [(by[f], ids[f]) for f in fs if len(by[f]) >= 5]; print('by feature medians, rank correlation %.3f over %d features' % (rho([x[1] for x in r], [med([a['tok'] for a in x[0]]) for x in r]), len(r)))
print('\nby day, fix tasks, median tokens M: standalone / feature under 100 / 100 or more')
for q in sorted({a['day'] for a in V}):
    c = [[a['tok'] for a in V if a['day'] == q and a['kind'] == 'fix' and w(a)] for w in (lambda a: a['f'] == 'standalone', lambda a: a['f'] in ids and size(a) < 100, lambda a: a['f'] in ids and size(a) >= 100)]
    print(' ', q, ' / '.join('%.2f (%d)' % (med(v) / 1e6, len(v)) for v in c))

print('\nsame day and same sort (a task that compiled, or one that did not), fix tasks: mean of the differences in log2 tokens, the side with fewer that day setting the weight')
import math
def strat(w1, w2, n):
    days = sorted({(a['day'], a['code']) for a in V}); G = {}
    for q in days:
        x = [a for a in V if (a['day'], a['code']) == q and a['kind'] == 'fix' and w1(a)]; y = [a for a in V if (a['day'], a['code']) == q and a['kind'] == 'fix' and w2(a)]
        if len(x) >= 3 and len(y) >= 3: G[q] = (x, y)
    def one(g):
        t = u = 0
        for x, y in g: k = min(len(x), len(y)); t += k * (m([math.log2(a['tok']) for a in x]) - m([math.log2(a['tok']) for a in y])); u += k
        return t / u
    z = sorted(one([(random.choices(x, k=len(x)), random.choices(y, k=len(y))) for x, y in G.values()]) for _ in range(1000)); r = one(G.values())
    print('  %s: ratio of tokens %.2f (95%% %.2f to %.2f), %d day-and-sort groups, %d against %d tasks' % (n, 2**r, 2**z[25], 2**z[974], len(G), sum(len(x) for x, _ in G.values()), sum(len(y) for _, y in G.values())))
fe = lambda a: a['f'] in ids
strat(lambda a: fe(a) and size(a) >= 100, lambda a: fe(a) and size(a) < 100, 'features of 100 or more against smaller')
strat(lambda a: fe(a) and 60 <= size(a) < 100, lambda a: fe(a) and size(a) < 60, 'features of 60 to 99 against under 60')
strat(lambda a: fe(a) and size(a) >= 60, lambda a: fe(a) and size(a) < 30, 'features of 60 or more against under 30')
span = {}
for a in F: x = span.setdefault(a['f'], [a['day'], a['day']]); x[1] = max(x[1], a['day'])
long = lambda a: int(span[a['f']][1][-2:]) - int(span[a['f']][0][-2:]) >= 4
print('  hand-ins over 5 days or more:', sorted(f for f in span if long(dict(f=f))))
strat(lambda a: fe(a) and long(a), lambda a: fe(a) and not long(a), 'features handing in over 5 days or more against shorter')
strat(fe, lambda a: a['f'] == 'standalone', 'any feature against standalone')
