# Why pool trees sat idle, minute by minute (489 T56 part 2). Reads the pool's log, the lane's log and the builders'
# transcripts; run `python3 -I idle.py <from> <to>` (UTC, e.g. 2026-12-17T21:00:00Z). Every step is 10 s.
import json, sys, glob, re, collections, datetime as D, os
def T(s): return D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
W0, W1 = T(sys.argv[1]), T(sys.argv[2]); STEP = 10
G = '/diagram/.git/'
def rows(p):
    for l in open(p):
        try: yield json.loads(l)
        except ValueError: pass
TREE = re.compile(r'/b\d+$')
def names(detail):  # '489 T06', '477 T629,T700', '477 477:T751,489:T23', 'main r621'
    f, _, rest = detail.partition(' '); out = set()
    for x in rest.split(','):
        out.add(x.replace(':', ' ') if ':' in x else f'{f} {x}')
    return out
pool = [d for d in rows(G + 'builder-pool.log') if d['utc'] > '2026-12-16']
ev = []; done = collections.defaultdict(list); cap_t = []; rel = []
for d in pool:
    t = T(d['utc']); e = d['event']; tr = d.get('tree', '')
    if 'builders' in d: cap_t.append((t, d['builders']))
    if e in ('done', 'withdrawn'):
        for n in names(d['detail']): done[n].append(t)
    if not TREE.search(tr): continue
    tr = tr.split('/')[-1]
    if e in ('take', 'adopt', 'rehold'): ev.append((t, tr, d['detail']))
    elif e in ('release', 'discard', 'hand-release'): ev.append((t, tr, None)); rel.append((t, tr, d.get('detail', '')))
ev.sort(key=lambda x: x[0])
lists = [(T(d['utc']), d['tasks']) for d in rows(G + 'l7r-lane/lane.jsonl') if d.get('move') == 'run-listed' and d['utc'] > '2026-12-17']
moves = [d for d in rows(G + 'l7r-lane/lane.jsonl') if d.get('event') == 'move' and d['utc'] > '2026-12-17']
starts = collections.defaultdict(list)
for t, tr, det in ev:
    if det:
        for n in names(det): starts[n].append(t)
refused = collections.defaultdict(list)
for d in moves:
    if d.get('move') == 'run-refused': refused[d['task']].append(T(d['utc']))
# Causes read by hand from the walks' printed reasons, the lane's log and the coordinator's commands (results.md names each).
HAND = [  # task, from, to, cause
    ('489 T05', '2026-12-17T23:09:18Z', '2026-12-17T23:19:16Z', 'refused by make builder-brief'),
    ('477 T746', '2026-12-17T23:09:18Z', '2026-12-17T23:21:42Z', 'refused by make builder-brief'),
    ('489 T06', '2026-12-17T21:00:00Z', '2026-12-18T02:28:52Z', 'waits on a listed task (serial chain)'),
    ('489 T06', '2026-12-18T02:28:52Z', '2026-12-18T02:44:29Z', 'its antecedent not yet promoted to develop'),
    ('489 T27', '2026-12-18T03:28:14Z', '2026-12-18T04:15:13Z', 'passed over in error (489 T31)'),
    ('490 T01', '2026-12-18T08:54:00Z', '2026-12-18T09:06:08Z', 'refused by make builder-brief'),
    ('490 T01', '2026-12-18T09:06:08Z', '2026-12-18T13:16:28Z', 'the only listed task held for the GM'),
    ('489 T58', '2026-12-18T15:13:16Z', '2026-12-18T23:00:00Z', 'waits on a listed task (serial chain)'),
]
HAND = [(n, T(a), T(b), c) for n, a, b, c in HAND]
REOPEN = {'489 T05': (T('2026-12-17T23:09:18Z'), T('2026-12-18T02:28:52Z'))}  # its first half handed in, the second open
def at(seq, t, default):
    v = default
    for x in seq:
        if x[0] > t: break
        v = x[1]
    return v
def cause(n, t):
    for m, a, b, c in HAND:
        if m == n and a <= t < b: return c
    nxt = [s for s in starts[n] if s > t]
    if nxt:
        s = nxt[0]
        r = [x for x in rel if s - 120 <= x[0] <= s]
        if r: return 'overlaps a held tree (started as that tree was released)'
        return 'listed, then started at the runner\'s next look'
    return 'overlaps a held tree (not started by the window\'s end)'
def spans():  # (tree, first, last) of every builder transcript, and its gaps
    P = '/home/agent/.claude/projects/'; out = collections.defaultdict(list)
    fs = [(f, re.search(r'worktrees-(b\d+)/', f).group(1)) for f in glob.glob(P + '-diagram--worktrees-b[0-9]/*.jsonl')]
    fs += [(f, None) for f in glob.glob(P + '-diagram/*/subagents/agent-*.jsonl')]
    for f, tr in fs:
        if not os.path.exists(f) or os.path.getmtime(f) < W0: continue
        ts = []; txt = ''
        for d in rows(f):
            if d.get('timestamp'): ts.append(T(d['timestamp']))
            if tr is None and len(txt) < 40000: txt += json.dumps(d.get('message', ''))[:4000]
        if tr is None:
            m = re.search(r'BUILDER-BRIEF[^\n]{0,200}?TREE=/diagram/\.worktrees/(b\d+)', txt)
            if not m: continue
            tr = m.group(1)
        if ts: out[tr].append((min(ts), max(ts)))
    return out
SP = spans()
def live(tr, t): return any(a - 60 <= t <= b + 60 for a, b in SP[tr])
held = {}; i = 0; agg = collections.Counter(); tm = collections.Counter(); hour = collections.defaultdict(collections.Counter)
idleheld = collections.Counter(); nopen = collections.Counter(); per = collections.Counter(); episodes = []; prev = None
t = W0
while t < W1:
    while i < len(ev) and ev[i][0] <= t:
        _, tr, det = ev[i]; i += 1
        if det: held[tr] = det
        else: held.pop(tr, None)
    cap = at(cap_t, t, 5); free = max(cap - len(held), 0); w = STEP / 60
    tm['held'] += len(held) * w; tm['free under the cap'] += free * w; tm['cap'] += cap * w
    for tr, det in held.items():
        if not live(tr, t): idleheld[(tr, det[:44])] += w
    lst = at(lists, t, []); inflight = set().union(*[names(d) for d in held.values()]) if held else set()
    wait = []
    for n in lst:
        if n in inflight: continue
        dn = [x for x in done[n] if x <= t]; ro = REOPEN.get(n)
        if dn and not (ro and ro[0] <= t < ro[1]): continue
        wait.append(cause(n, t))
    order = ['refused by make builder-brief', 'passed over in error (489 T31)', 'overlaps a held tree (started as that tree was released)',
             'overlaps a held tree (not started by the window\'s end)', 'listed, then started at the runner\'s next look',
             'its antecedent not yet promoted to develop', 'waits on a listed task (serial chain)', 'the only listed task held for the GM']
    wait.sort(key=order.index); k = collections.Counter(wait[:free])
    k['the run list has no further task'] += free - min(free, len(wait))
    for c, n in k.items():
        agg[c] += n * w; hour[int((t - W0) // 3600)][c] += n * w
    t += STEP
print('tree-minutes', {k: round(v) for k, v in tm.items()}, 'window min', round((W1 - W0) / 60))
for c, n in agg.most_common(): print(f'{n:7.0f}  {100*n/max(1,tm["free under the cap"]):4.1f}%  {c}')
print('held with no builder transcript running, tree-minutes', round(sum(idleheld.values())))
for k, v in idleheld.most_common(8): print('   ', round(v), k)
print('by hour from', sys.argv[1])
for h in sorted(hour): print('  +%02d' % h, {c[:34]: round(v) for c, v in hour[h].items() if v >= 1})
print('listed -> started, s')
first = {}
for tt, l in lists:
    for n in l: first.setdefault(n, tt)
for n, f in sorted(first.items(), key=lambda x: x[1]):
    s = [x for x in starts[n] if x >= f - 5]
    if s and W0 <= s[0] < W1:
        r = [x for x in rel if s[0] - 120 <= x[0] <= s[0]]
        print('  ', n, D.datetime.fromtimestamp(f, D.timezone.utc).strftime('%H:%M:%S'), '->', D.datetime.fromtimestamp(s[0], D.timezone.utc).strftime('%H:%M:%S'), round(s[0] - f), 'after release of ' + r[-1][2][:40] if r else '')
