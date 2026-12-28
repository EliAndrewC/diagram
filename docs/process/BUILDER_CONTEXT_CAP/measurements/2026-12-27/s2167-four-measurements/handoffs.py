# Handoffs against letting a builder's context grow, and against jobs that need none. A task's builder sessions in order; a session "ended
# at the cap" when its context reached 300,000 and it was not the task's last; its successor is the task's next builder session.
import json, re, random
from datetime import datetime as D
from collections import defaultdict, Counter
T = lambda s: D.fromisoformat(s.replace('Z', '+00:00')).timestamp()
med = lambda x: sorted(x)[len(x) // 2] if x else 0
m = lambda x: sum(x) / len(x) if x else 0
q9 = lambda x: sorted(x)[int(.9 * len(x))] if x else 0
W = [1, 1.25, 2, .1, 5]                       # the price of a token against a fresh input token: 5-minute write, 1-hour write, cache read, output
cost = lambda u: sum(a * b for a, b in zip(u, W))
raw = lambda u: sum(u)
HO = 'l7r-handoffs'
# a change: an edit of the tree, or a check run on one; a script counts where it writes, a redirect where it does not go to /tmp
EDIT = re.compile(r'sed -i|perl -[0-9p]*i|make (builder-checks|rust-test|builder-done|crate-checks|decide)|cat >+ *(?!/tmp|\s)[\w/.$]')
SCRIPT = re.compile(r"python3?\b.*<<[\s\S]*(\.write\(|write_text|'w')")
PATH = re.compile(r'[\w.\-/]+\.(?:rs|md|json|jsonl|py|sh|mk|js|toml|txt|html|css)\b')
paths = lambda c: {p.split('/')[-1] for t in c['tools'] if t[0] in ('Read', 'Bash', 'Grep') for p in PATH.findall(t[1])}
def acts(c):
    for t in c['tools']:
        if t[0] in ('Edit', 'Write', 'NotebookEdit') and HO not in t[1] and not t[1].startswith('/tmp') and 'l7r-reports' not in t[1]: return True
        if t[0] == 'Bash' and (EDIT.search(t[1]) or SCRIPT.search(t[1])) and HO not in t[1]: return True
    return False
tasks, seen = defaultdict(list), set()
speed = defaultdict(lambda: [0, 0.0, 0])
for l in open('sessions.jsonl'):
    s = json.loads(l)
    x = re.match(r'BUILDER-BRIEF (?:F?(\S+)) (\S+) KIND=(\S+)', s['first'])
    if not x: continue
    C = [e for e in s['ev'] if isinstance(e, dict)]
    if len(C) < 5: continue
    key = (C[0]['t0'], tuple(C[0]['u']))
    if key in seen: continue
    seen.add(key)
    ctx = [sum(c['u'][:4]) for c in C]
    # a model call's own seconds: from the last result before it to its last line; read off for the speed by context
    for p, c, z in zip(C, C[1:], ctx[1:]):
        r = [t[4][1] for t in p['tools'] if t[4][1]]
        if r and c['u'][4] >= 200:
            d = T(c['t1']) - max(map(T, r))
            if 0 < d < 600: b = min(z // 100000, 3); speed[b][0] += c['u'][4]; speed[b][1] += d; speed[b][2] += 1
    rd = next((i for i, c in enumerate(C) if any(t[0] in ('Read', 'Bash') and HO in t[1] and not re.search(r'cat >+', t[1]) for t in c['tools'])), None)
    wr = next((i for i, c in enumerate(C) if any(t[0] in ('Write', 'Edit') and HO in t[1] or t[0] == 'Bash' and re.search(r'>+ *\S*' + HO, t[1]) for t in c['tools'])), None)
    tasks[(x[1], x[2])].append(dict(C=C, ctx=ctx, kind=x[3], t0=T(C[0]['t0']), t1=T(C[-1]['t1']), rd=rd, wr=wr, first=next((i for i, c in enumerate(C) if acts(c)), None), done=any(t[0] == 'Bash' and 'builder-done' in t[1] for c in C for t in c['tools'])))
n1 = n2 = 0; H = []; plain = []; one, many = [], []
why = Counter()
for k, L in tasks.items():
    L.sort(key=lambda s: s['t0'])
    tot = sum(cost(c['u']) for s in L for c in s['C']); rw = sum(raw(c['u']) for s in L for c in s['C']); out = sum(c['u'][4] for s in L for c in s['C'])
    span = sum(s['t1'] - s['t0'] for s in L) / 60
    cap = any(max(s['ctx']) >= 300000 for s in L[:-1])
    (many if cap else one if len(L) == 1 else plain).append((rw, tot, span, out, len(L)))
    for a, b in zip(L, L[1:]):
        if max(a['ctx']) < 300000 or b['t0'] < a['t0']: continue
        if b['first'] is None: why['the next session changed nothing'] += 1; continue
        H.append((k, a, b))
print('builder tasks', len(tasks), 'sessions', sum(map(len, tasks.values())), '; pairs after the cap', len(H), dict(why))
print('tasks of one session %d, of more but none at the cap before the last %d, with a handoff at the cap %d' % (len(one), len(plain), len(many)))
for n, g in (('one session', one), ('several, none at the cap', plain), ('a handoff at the cap', many)):
    print('  %-26s raw M median %.2f mean %.2f; weighted M median %.2f; builder minutes median %.0f; output k median %.0f; weighted tokens per output token median %.1f; sessions mean %.1f' % (n, med([x[0] for x in g]) / 1e6, m([x[0] for x in g]) / 1e6, med([x[1] for x in g]) / 1e6, med([x[2] for x in g]), med([x[3] for x in g]) / 1e3, med([x[1] / max(1, x[3]) for x in g]), m([x[4] for x in g])))
R = []
allraw = sum(x[0] for g in (one, plain, many) for x in g); allw = sum(x[1] for g in (one, plain, many) for x in g); print('all builder sessions: raw %.0fM, weighted %.0fM' % (allraw / 1e6, allw / 1e6))
for k, a, b in H:
    f = b['first']; pk = a['ctx'][-1]; C = b['C']
    re_m = (T(C[f]['t0']) - b['t0']) / 60; re_c = sum(cost(c['u']) for c in C[:f]); re_r = sum(raw(c['u']) for c in C[:f])
    wm = wc = wr_ = 0
    if a['wr'] is not None:          # the calls from the handoff's first writing to the end
        wm = (a['t1'] - T(a['C'][a['wr']]['t0'])) / 60; wc = sum(cost(c['u']) for c in a['C'][a['wr']:]); wr_ = sum(raw(c['u']) for c in a['C'][a['wr']:])
    base = b['ctx'][f]
    # the harder reading: a later call that only reads files the old session had named is charged to the handoff too, and spared if grown
    old = set().union(*(paths(c) for c in a['C'])); dup = [i for i in range(f, len(C)) if paths(C[i]) and not acts(C[i]) and paths(C[i]) <= old and all(t[0] in ('Read', 'Bash', 'Grep', 'Glob') and 'make ' not in t[1] for t in C[i]['tools'])]
    dm = sum(T(C[i + 1]['t0']) - T(C[i]['t0']) for i in dup if i + 1 < len(C)) / 60
    dr = sum(raw(C[i]['u']) for i in dup); dc = sum(cost(C[i]['u']) for i in dup)
    # grown on: the same calls after the first change, each reading (the old context - the new one's at that point) more from cache
    extra = sum(max(0, pk - base) for c in C[f:])
    rest = sum(raw(c['u']) for c in C[f:])
    R.append(dict(pk=pk, base=base, calls=len(C) - f, reread_min=re_m, reread_raw=re_r, reread_cost=re_c, write_min=wm, write_raw=wr_, write_cost=wc, gap=(b['t0'] - a['t1']) / 60, hand_raw=re_r + wr_, hand_cost=re_c + wc, grow_raw=extra, grow_cost=extra * .1, top=pk + (b['ctx'][-1] - base), notes=b['rd'] is not None and b['rd'] <= f, rest=rest, dup=len(dup), dup_min=dm, hard_hand_raw=re_r + wr_ + dr, hard_hand_cost=re_c + wc + dc, hard_grow_raw=sum(max(0, pk - base) for i in range(f, len(C)) if i not in dup), hard_grow_cost=.1 * sum(max(0, pk - base) for i in range(f, len(C)) if i not in dup), lost_min=re_m + wm + dm))
def show(n, r):
    if not r: return
    print('\n--', n, len(r))
    for k in ('pk', 'base', 'calls', 'reread_min', 'write_min', 'gap', 'reread_raw', 'reread_cost', 'write_raw', 'hand_raw', 'grow_raw', 'hand_cost', 'grow_cost', 'dup', 'dup_min', 'lost_min', 'top'):
        v = [x[k] for x in r]; print('  %-12s median %12.1f  mean %12.1f  p90 %12.1f' % (k, med(v), m(v), q9(v)))
    for a, b in (('grow_raw', 'hand_raw'), ('grow_cost', 'hand_cost'), ('hard_grow_raw', 'hard_hand_raw'), ('hard_grow_cost', 'hard_hand_cost')):
        d = [x[a] - x[b] for x in r]; random.seed(1); z = sorted(m(random.choices(d, k=len(d))) for _ in range(2000)); y = sorted(med(random.choices(d, k=len(d))) for _ in range(2000))
        print('  saved by the handoff, %s: sum %.1fM; mean %.0f (95%% %.0f to %.0f), median %.0f (%.0f to %.0f), cheaper in %d of %d' % (a, sum(d) / 1e6, m(d), z[50], z[1949], med(d), y[50], y[1949], sum(x > 0 for x in d), len(d)))
    print('  would have passed 1M', sum(x['top'] > 1e6 for x in r), '; past 500k', sum(x['top'] > 5e5 for x in r))
show('all', R); show('the successor read no handoff file before its first change', [x for x in R if not x['notes']])
print('\nspeed: seconds a 1000 output tokens, by context'); 
for b in sorted(speed): print(' ', b * 100, 'k', '%.1f' % (1000 * speed[b][1] / speed[b][0]), speed[b][2])
