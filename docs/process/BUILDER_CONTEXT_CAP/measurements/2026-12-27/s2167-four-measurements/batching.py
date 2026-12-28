# The batching guard's effect on turns and tokens. No session of the window ran without the guard, so there is no on against off. What
# there is: the guard keeps one window for a session id, which a session's agents share, and it misreads folds (why.md), so its notice falls
# on turns whatever that agent itself had just done. Each noticed turn is set beside the un-noticed turns of the SAME transcript with the
# same own count of single bare lookups in the last 6 turns (0, 1, 2 or more) and the same shape (one call, or several).
import json, random
from datetime import datetime as D
from collections import defaultdict, Counter
T = lambda s: D.fromisoformat(s.replace('Z', '+00:00')).timestamp()
NOT = ['<<', '&&', ';', '\n', 'pytest', 'make ', 'git commit', 'git add', 'python -', 'python3 -', 'ruff', 'mypy', 'pyrefly']
IMG = ('.png', '.jpg', '.jpeg', '.gif', '.webp', '.bmp')
def look(t):
    n, s = t[0], t[1]
    if n == 'Read': return not s.lower().endswith(IMG)
    return n in ('Grep', 'Glob') or n == 'Bash' and not any(x in s for x in NOT)
m = lambda x: sum(x) / len(x) if x else 0
W = 5
pairs, N, seen = [], Counter(), set(); refused = []; allturn = Counter()
for l in open('sessions.jsonl'):
    s = json.loads(l); ev = s['ev']
    noted = {e[1] for e in ev if isinstance(e, list) and e[0] == 'n'}
    C = [e for e in ev if isinstance(e, dict) and e['tools']]
    key = C[0]['tools'][0][-1] if C else None      # a resumed session's copy starts with the same call: counted once
    if not C or key in seen: continue
    seen.add(key)
    hist, rows = [], []
    for i, c in enumerate(C):
        t = c['tools']; k = min(2, sum(hist[-6:]))
        n = any(x[-1] in noted for x in t); b = any(x[4][3] for x in t)
        N['notices'] += n; N['refusals'] += b; N['turns'] += 1
        N['single bare'] += len(t) == 1 and look(t[0]); N['several calls'] += len(t) > 1
        if b: refused.append(sum(c['u'][:4]))
        ctx = sum(c['u'][:4]); nx = C[i + 1:i + 1 + W]
        rows.append((n, k, len(t) > 1, i, b, dict(next=len(nx[0]['tools']) > 1, calls=m([len(x['tools']) for x in nx]), single=m([len(x['tools']) == 1 and look(x['tools'][0]) for x in nx])) if len(nx) >= 3 else None, ctx))
        quick = len(t) == 1 and not t[0][2] and t[0][4][1] and T(t[0][4][1]) - T(c['t1']) < 2
        hist.append(1 if quick and look(t[0]) else 0)
    at = [r[3] for r in rows if r[0]]
    if not at: continue
    N['transcripts with a notice'] += 1
    for r in rows:
        if not r[0] or r[4] or not r[5]: continue
        c = [q[5] for q in rows if not q[0] and q[5] and not q[4] and q[1] == r[1] and q[2] == r[2] and not any(0 <= q[3] - a <= W or 0 < a - q[3] <= W for a in at)]
        if len(c) >= 2: pairs.append((s['f'], r[1], r[2], r[5], {k: m([x[k] for x in c]) for k in r[5]}, r[6], len(c)))
        else: N['noticed turns with no like turn in the transcript'] += 1
print(dict(N)); print('noticed turns matched', len(pairs), 'in', len({p[0] for p in pairs}), 'transcripts')
by = defaultdict(list)
for p in pairs: by[p[0]].append(p)
F = list(by); random.seed(1)
for shape in (None, False, True):
    P = [p for p in pairs if shape is None or p[2] == shape]
    print({None: 'all', False: 'one call at the notice', True: 'several calls at the notice'}[shape], len(P))
    for k in ('next', 'calls', 'single'):
        z = sorted(m([p[3][k] - p[4][k] for f in random.choices(F, k=len(F)) for p in by[f] if shape is None or p[2] == shape]) for _ in range(1000))
        print('  %-7s after a notice %.3f, like turns %.3f, difference %.3f (95%% %.3f to %.3f)' % (k, m([p[3][k] for p in P]), m([p[4][k] for p in P]), m([p[3][k] - p[4][k] for p in P]), z[25], z[974]))
print('context at a notice, mean %.0f; at a refusal %.0f (n %d)' % (m([p[5] for p in pairs]), m(refused), len(refused)))
