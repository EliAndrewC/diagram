# Each builder step's time with 0-2, 5-6 and 12 code builders, from the event logs, the sampler and the usage log.
# python3 -I steps_by_load.py    (reads /diagram/.git/l7r-events and the row file of the tree it stands in)
import json, glob, os, bisect, re, collections as C, statistics as st, datetime as D
FROM, TO, NIGHT = '2026-12-27T15', '2026-12-28T16:50', '2026-12-28T08'
EV = '/diagram/.git/l7r-events/'
def ts(s): return D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def lines(fs, *words):
    for f in fs:
        if os.path.getmtime(f) < ts(FROM + ':00Z'): continue
        for l in open(f):
            if all(w in l for w in words):
                try: yield json.loads(l)
                except ValueError: pass
T, N = [], []
for r in lines([EV + 'samples/mem-samples' + x for x in ('.2.jsonl', '.1.jsonl', '.jsonl')]):
    if FROM <= r['utc'] < TO: T.append(ts(r['utc'])); N.append((len((r.get('kinds') or {}).get('code', {})), r['load1']))
def band(a, b):
    i, j = bisect.bisect_left(T, a - 10), bisect.bisect_right(T, b + 10)
    if i >= j: return None
    n = st.mean(x[0] for x in N[i:j])
    return 'quiet' if n <= 2.4 else 'six' if 4.5 <= n <= 6.5 else 'twelve' if 11 <= n <= 13.5 else None
new = lambda: C.defaultdict(lambda: C.defaultdict(list))
B = ('quiet', 'six', 'twelve')
S, CPU, U, X, E, G = new(), new(), new(), new(), new(), new()
runs = C.defaultdict(lambda: C.Counter())
for r in lines(glob.glob(EV + '*.jsonl'), '"Phase"'):
    if not FROM <= r.get('t', '') < TO or 't0' not in r or 't1' not in r: continue
    a, b = ts(r['t0']), ts(r['t1']); w = b - a; k = band(a, b)
    if not k: continue
    q = (r.get('make'), r['step'])
    if q[1] in ('end', 'found', 'ready') and r.get('code') != 0: continue
    S[q][k].append(w)
    if k == 'twelve' and r['t'] < NIGHT: E[q][k].append(w)
    if 'cpu' in r: CPU[q][k].append((r['cpu'], w))
    for u in r.get('units') or []:
        if not u.get('served') and u.get('content') and 'secs' in u: U[(u['crate'], u['kind'], u['profile'], tuple(u['features']), u['content'])][k].append(u['secs'])
    if r['step'] == 'test' and r.get('code') == 0 and r.get('crates'): X[(r['make'], tuple(r['crates']))][k].append(w)
    if r['step'] == 'build' and r.get('compiled') and len(r.get('crates') or []) == 1 and q[0] in ('builder-checks', 'rust-test'): G[('build', r['crates'][0])][k].append(w)
    if q[0] in ('builder-checks', 'rust-test') and r['step'] in ('slot-wait', 'build'): runs[k][r['step']] += w if r['step'] == 'slot-wait' else 1
cmd = {}
for r in lines(glob.glob('/home/agent/.claude/projects/*/**/*.jsonl', recursive=True), '"tool_use"'):
    for c in (r.get('message') or {}).get('content') or []:
        if isinstance(c, dict) and c.get('type') == 'tool_use' and c['name'] == 'Bash': cmd[c['id']] = c['input'].get('command', '')
ev = sorted((r for r in lines(glob.glob(EV + '*.jsonl'), 'ToolUse') if FROM <= r.get('t', '') < TO and 'id' in r), key=lambda r: r['t'])
pre, last, K = {}, {}, new()
for r in ev:
    if r['ev'] == 'PreToolUse':
        pre[r['id']] = r; a = last.pop(r['sid'], None)
        if a and ts(r['t']) - a < 300 and band(a, ts(r['t'])): K['a turn of the model'][band(a, ts(r['t']))].append(ts(r['t']) - a)
    elif r['id'] in pre:
        p = pre.pop(r['id']); a, b = ts(p['t']), ts(r['t']); last[r['sid']] = b; k = band(a, b)
        if not k: continue
        if p.get('make'): K['make ' + p['make']][k].append(b - a)
        c = re.sub(r'git -C \S+', 'git', re.sub(r'^cd \S+ *(&&|;) *', '', cmd.get(r['id'], '').strip()))
        if not c or re.search(r'[;&\n]|\$\(', c): continue
        h = c.split('|')[0].split()
        if h and h[0] == 'git': K['a git command'][k].append(b - a)
        if h and h[0] in ('cat', 'sed', 'head', 'grep'): K['a read by cat, sed, head or grep'][k].append(b - a)
med = lambda v: st.median(v) if v else None
f = lambda x: '-' if x is None else f'{x:.2f}' if x < 10 else f'{x:.1f}'
def matched(Z, x):
    ks = [k for k in Z if Z[k]['quiet'] and Z[k][x]]
    q, y = (sum(st.median(Z[k][b]) for k in ks) for b in ('quiet', x))
    return len(ks), q, y, y / q, st.median(st.median(Z[k][x]) / max(st.median(Z[k]['quiet']), .01) for k in ks)
print('samples', {b: (sum(band(t, t) == b for t in T), round(st.median(n[1] for t, n in zip(T, N) if band(t, t) == b), 1)) for b in B}, '(count, median load)')
print('\nHELD ALIKE: pairs, quiet s, busy s, ratio of sums, middle ratio')
for n, Z in (('compiles, same crate and same source', U), ('tests, same make and crate', X), ('build step of one crate', G)):
    for x in ('six', 'twelve'): print(' ', n, x, *(f(v) for v in matched(Z, x)))
print('\nslot wait, s a build step:', {b: round(runs[b]['slot-wait'] / runs[b]['build'], 2) for b in B})
rows = {}
for r in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), *['..'] * 6, 'rust/gate/crates/checks/builder-steps.json')))['steps']:
    if r.get('should') is not None:
        for l in r.get('logged') or [r['step']]: rows[l] = (r['should'], len(r.get('logged') or [1]))
print('\nstep | runs q/6/12 | quiet | six | twelve | twelve to 08Z | should | busy-quiet | quiet-should | cpu six (wall) | cpu twelve (wall)')
def row(name, v, early, cpu, sh):
    q, s, t = (med(v[b]) for b in B)
    c = ['-' if not cpu[b] else f(med([x[0] for x in cpu[b]])) + ' (' + f(med([x[1] for x in cpu[b]])) + ')' for b in ('six', 'twelve')]
    print(name, '/'.join(str(len(v[b])) for b in B), f(q), f(s), f(t), f(early), f(sh), f(t - q), '-' if sh is None else f'{q - sh:.2f}', *c, sep=' | ')
none = C.defaultdict(list)
for q in sorted(S, key=lambda q: -(med(S[q]['twelve']) or 0)):
    if q[0] not in ('builder-checks', 'builder-done') or min(len(S[q]['quiet']), len(S[q]['twelve'])) < 10: continue
    sh = rows.get(f'{q[0]}:{q[1]}', (None, 0)); sh = sh[0] if sh[1] == 1 or q[1] in ('end', 'apply', 'write', 'keep', 'tick', 'carry') else None
    if med(S[q]['twelve']) >= .05: row(f'{q[0]}: {q[1]}', S[q], med(E[q]['twelve']), CPU[q], sh)
for n in ('a turn of the model', 'a git command', 'a read by cat, sed, head or grep', 'make builder-checks', 'make rust-test', 'make decide', 'make plan-section', 'make task-add', 'make guard-messages', 'make plan-delta', 'make builder-done', 'make wait-reply'):
    row(n + ' (whole call)' * n.startswith('make'), K[n], None, none, rows.get(n, (None, 0))[0])
H, tasks, wall = C.Counter(), 0, 0
for r in lines([EV + 'usage/usage.jsonl'], '"held"'):
    if '2026-12-28T04:30' < r['utc'] < '2026-12-28T15:54' and r.get('tasks') and r['held'].get('compiling', [0])[0] > 0:
        tasks += 1; wall += r['minutes']['wall']
        for k, v in r['held'].items(): H[k] += v[0]
print('\nA WHOLE TASK at twelve:', tasks, 'compiled tasks, mean wall', round(wall / tasks, 1), 'min, held up', round(sum(H.values()) / tasks, 1))
for k, v in H.most_common(22): print(f'  {k} | {v / tasks:.2f}')
print('  the rest |', round(sum(v for k, v in H.most_common()[22:]) / tasks, 2))
print('\nbuild of one crate\'s tests, compiled > 0, middle s:', {b: f(med([x for v in G.values() for x in v[b]])) for b in B}, ' tests a run, middle s:', {b: f(med(S[('builder-checks', 'test')][b])) for b in B})
P = new()
for k, v in U.items():
    if v['quiet'] and v['twelve']: P['kind'][k[1].split('-')[0]].append((med(v['quiet']), med(v['twelve'])))
print('compiles alike by kind:', {k: (len(v), round(sum(y for _, y in v) / sum(x for x, _ in v), 2)) for k, v in P['kind'].items()})

# The power limit the clock was held to: a sample's cpu_limit_w, read since 2026-12-28T07:42Z.
W = [(ts(r['utc']), r['cpu_limit_w'], r['cpu_ghz'], len((r.get('kinds') or {}).get('code', {}))) for r in lines([EV + 'samples/mem-samples' + x for x in ('.1.jsonl', '.jsonl')]) if r['utc'] < TO and r.get('cpu_limit_w')]
WT = [w[0] for w in W]
def watts(a, b):
    v = W[bisect.bisect_left(WT, a - 10):bisect.bisect_right(WT, b + 10)]
    m = st.median(x[1] for x in v) if v else 0
    return m if m in (17.5, 25.0) and all(x[1] == m or x[1] > 30 for x in v) else None
print('\nclock at each limit:', {(b, w): (len(v), f(med(v))) for b in ('six', 'twelve') for w in (17.5, 25.0) for v in [[x[2] for x in W if band(x[0], x[0]) == b and x[1] == w]] if v})
SP, UP, XP = new(), new(), new()
for r in lines(glob.glob(EV + '*.jsonl'), '"Phase"'):
    if not '2026-12-28T07:42' <= r.get('t', '') < TO or 't0' not in r or 't1' not in r: continue
    a, b = ts(r['t0']), ts(r['t1'])
    if band(a, b) != 'twelve' or not watts(a, b) : continue
    w = watts(a, b); SP[(r.get('make'), r['step'])][w].append(b - a)
    for u in r.get('units') or []:
        if not u.get('served') and u.get('content') and 'secs' in u: UP[(u['crate'], u['kind'], u['profile'], tuple(u['features']), u['content'])][w].append(u['secs'])
    if r['step'] == 'test' and r.get('code') == 0 and r.get('crates'): XP[(r['make'], tuple(r['crates']))][w].append(b - a)
print('TWELVE BUILDERS, 17.5 W against 25 W: pairs, s at 25 W, s at 17.5 W, ratio')
for n, Z in (('compiles, same source', UP), ('tests, same crate', XP)):
    ks = [k for k in Z if Z[k][17.5] and Z[k][25.0]]; x, y = (sum(med(Z[k][w]) for k in ks) for w in (25.0, 17.5))
    print(' ', n, len(ks), f(x), f(y), f(y / x) if x else '-')
for n, Z, Q in (('compiles, same source', UP, U), ('tests, same crate', XP, X)):
    for w in (25.0, 17.5):
        ks = [k for k in Z if Z[k][w] and Q[k]['quiet']]; x, y = sum(med(Q[k]['quiet']) for k in ks), sum(med(Z[k][w]) for k in ks)
        print('  quiet against twelve at', w, 'W,', n, len(ks), f(x), f(y), f(y / x) if x else '-')
for q in sorted(SP, key=lambda q: -(med(SP[q][17.5]) or 0)):
    if min(len(SP[q][w]) for w in (17.5, 25.0)) >= 5 and med(SP[q][17.5]) > .5: print('  ', f'{q[0]}: {q[1]}', len(SP[q][25.0]), len(SP[q][17.5]), f(med(SP[q][25.0])), f(med(SP[q][17.5])))

# The whole task: each kind's minutes at twelve over its own ratio above, then its share that a run as it should be would keep.
# LOW and HIGH stand for the kinds nothing matches: the ratios of the matched tests and compiles.
r = lambda q: med(S[q]['twelve']) / med(S[q]['quiet'])
kr = lambda n: med(K[n]['twelve']) / med(K[n]['quiet'])
LOW, HIGH = matched(X, 'twelve')[3], matched(U, 'twelve')[3]
c1 = med([x for v in G.values() for x in v['quiet']])
turn = st.mean(K['a turn of the model']['twelve']) / st.mean(K['a turn of the model']['quiet'])
bc = 'builder-checks'
KIND = {  # kind: (busy over quiet, should over quiet or None)
    'compiling': (HIGH, 3.5 / c1), 'running tests': (LOW, 1 / med(S[(bc, 'test')]['quiet'])),
    "the builder's own turns (the model at work)": (turn, None), 'waiting for the plan review': (kr('make wait-reply'), None),
    'shell reads and file edits': (kr('a read by cat, sed, head or grep'), None), 'git': (kr('a git command'), None),
    'waiting on a build slot': (runs['twelve']['slot-wait'] / runs['twelve']['build'] / (runs['quiet']['slot-wait'] / runs['quiet']['build']), 0),
    'make guard-messages': (kr('make guard-messages'), 2.6 / med(K['make guard-messages']['quiet'])),
    'make builder-done': (r(('builder-done', 'end')), 2.7 / med(S[('builder-done', 'end')]['quiet'])),
    'checks: process-idents': (r((bc, 'check:process-idents')), 0.4 / med(S[(bc, 'check:process-idents')]['quiet'])),
    'checks: reach-pick': (r((bc, 'reach-pick')), 0.36 / med(S[(bc, 'reach-pick')]['quiet'])), 'checks: green-tree': (r((bc, 'green-tree')), 1)}
print('\nA WHOLE TASK PARTED: kind | at twelve | quiet | should | busy less quiet | quiet less should (min)')
tot = C.Counter()
for k, (a, b) in KIND.items():
    x = H[k] / tasks; q = x / a; s = None if b is None else q * min(b, 1)
    tot['twelve'] += x; tot['quiet'] += q; tot['step'] += 0 if s is None else q - s; tot['noshould'] += q if s is None else 0
    print(f'  {k} | {x:.2f} | {q:.2f} | ' + ('-' if s is None else f'{s:.2f}') + f' | {x - q:.2f} | ' + ('-' if s is None else f'{q - s:.2f}'))
un = sum(H.values()) / tasks - tot['twelve']
print(f'  kinds nothing matches | {un:.2f} | {un / HIGH:.2f} to {un / LOW:.2f} at the ratios {HIGH:.2f} and {LOW:.2f} (GUESS) | - | {un - un / LOW:.2f} to {un - un / HIGH:.2f} | -')
print({k: round(v, 2) for k, v in tot.items()})
print('  less load, at most:', f"{tot['twelve'] - tot['quiet'] + un - un / LOW:.1f} to {tot['twelve'] - tot['quiet'] + un - un / HIGH:.1f} min; a better step, where a should is stated: {tot['step']:.1f} min")

pr = [json.loads(l) for l in open('/home/agent/.claude/jobs/dee7e504/tmp/arms/probe.jsonl')]
pr = [x for x in pr if x['utc'] < TO and x['kind'] in ('compile', 'read') and band(ts(x['utc']), ts(x['utc'])) == 'six']
print('\nS2505, six builders at 25 W: fixed compile', sum(x['kind'] == 'compile' for x in pr), 'runs, wall', f(med([x['wall'] for x in pr if x['kind'] == 'compile'])), 'processor', f(med([x['cpu'] for x in pr if x['kind'] == 'compile'])), 's; fixed read of 200 MB', f(med([x['wall'] for x in pr if x['kind'] == 'read'])), 's')
