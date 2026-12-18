# Each signal's rank correlation with the seconds a build held its wide slot, the best two-signal rule, and the replays
# (489 T56 part 3). Run in a directory holding signals.json (signals.py) and res.pkl (earlier/main2.py). Every prediction is held
# out: the window cut into six blocks of time, each block's builds predicted from the other five.
import json, pickle, itertools, collections, heapq, statistics as S, bisect, math
J = json.load(open('signals.json')); J.sort(key=lambda j: j['a'])
KINDS = sorted({j['step'] for j in J})
def ranks(v):
    o = sorted(range(len(v)), key=v.__getitem__); r = [0.0] * len(v); i = 0
    while i < len(o):
        k = i
        while k + 1 < len(o) and v[o[k + 1]] == v[o[i]]: k += 1
        for x in o[i:k + 1]: r[x] = (i + k) / 2
        i = k + 1
    return r
def rho(x, y):
    a, b = ranks(x), ranks(y); ma, mb = S.mean(a), S.mean(b)
    den = math.sqrt(sum((p - ma) ** 2 for p in a) * sum((q - mb) ** 2 for q in b))
    return sum((p - ma) * (q - mb) for p, q in zip(a, b)) / den if den else float('nan')
n = len(J); edge = [J[0]['a'] + (J[-1]['a'] - J[0]['a'] + 1) * i / 6 for i in range(1, 6)]
for j in J: j['block'] = bisect.bisect(edge, j['a'])
NUM = ['crates_named', 'closure', 'dirty_crates', 'dirty_in_closure', 'files_changed', 'lines_changed', 'fan_in', 'rebuild_crates', 'rebuild_lines', 'since_last_s', 'cold', 'history_median', 'last_here']
def num(j, s): return -1 if j[s] is None else j[s]
def cells(js, s):  # a signal's cell for each build: the step kind as it is, a number by its quintile over the builds given
    if s in ('step', 'key', 'make'): return lambda j: j[s]
    v = sorted(num(j, s) for j in js); cut = sorted({v[int(len(v) * q / 5)] for q in range(1, 5)})
    return lambda j: bisect.bisect_right(cut, num(j, s))
def predict(js, sig):
    out = {}
    for b in range(6):
        tr = [j for j in js if j['block'] != b]; te = [j for j in js if j['block'] == b]
        if not tr: continue
        f = [cells(tr, s) for s in sig]; g = [collections.defaultdict(list) for _ in range(len(sig) + 1)]
        for j in tr:
            c = tuple(x(j) for x in f)
            for k in range(len(sig) + 1): g[k][c[:k]].append(j['d'])
        for j in te:
            c = tuple(x(j) for x in f)
            for k in range(len(sig), -1, -1):
                if len(g[k][c[:k]]) >= (5 if k else 1): out[id(j)] = S.median(g[k][c[:k]]); break
    return out
B = [j for j in J if j['btree']]
print('builds', n, 'in builder trees', len(B), 'seconds', round(sum(j['d'] for j in J)), round(sum(j['d'] for j in B)))
print('\nsignal, Spearman rho with the seconds held: every build (or - where a signal needs the tree\'s edits) | builder trees | and within a kind')
EDIT = {'dirty_crates', 'dirty_in_closure', 'files_changed', 'lines_changed', 'fan_in', 'rebuild_crates', 'rebuild_lines'}
def kindmed(js): return predict(js, ['step'])
p = kindmed(J); q = kindmed(B)
print(f"  step kind (held-out median)      {rho([p[id(j)] for j in J], [j['d'] for j in J]):6.2f} {rho([q[id(j)] for j in B], [j['d'] for j in B]):6.2f}")
for s in NUM:
    js = [j for j in J if j[s] is not None]; bs = [j for j in js if j['btree']]
    a = '     -' if s in EDIT else f"{rho([j[s] for j in js], [j['d'] for j in js]):6.2f}"
    w = ' '.join(f"{k} {rho([j[s] for j in bs if j['step'] == k], [j['d'] for j in bs if j['step'] == k]):.2f}" for k in KINDS if sum(j['step'] == k for j in bs) >= 50)
    print(f"  {s:32s} {a} {rho([j[s] for j in bs], [j['d'] for j in bs]):6.2f}  n={len(bs)}  {w}")
def score(js, sig):
    p = predict(js, sig); return rho([p[id(j)] for j in js], [j['d'] for j in js])
def catch(js, sig, lim):
    p = predict(js, sig); t = [j for j in js if p[id(j)] < lim]; ok = sum(j['d'] < lim for j in t); sh = sum(j['d'] < lim for j in js)
    return f'<{lim}s: told {len(t)}, right {100*ok/max(1,len(t)):.0f}%, of the truly short {100*ok/max(1,sh):.0f}%, longest let in {max([j["d"] for j in t] or [0]):.0f}s'
ALL = ['step', 'make'] + NUM
for name, js, sigs in (('every build', J, [s for s in ALL if s not in EDIT]), ('builder trees', B, ALL)):
    r = sorted(((score(js, list(c)), c) for c in itertools.permutations(sigs, 2)), reverse=True)
    one = sorted(((score(js, [c]), c) for c in sigs), reverse=True)
    print('\nheld-out rho,', name, '| one signal:', ', '.join(f'{c} {x:.2f}' for x, c in one[:5]), '| pairs:', ', '.join(f'{a}+{b} {x:.2f}' for x, (a, b) in r[:6]))
    for c in ([one[0][1]], list(r[0][1])): print('   ', '+'.join(c), catch(js, c, 30), '|', catch(js, c, 60))
    if name == 'every build': BEST = list(r[0][1])
    else: BESTB = list(r[0][1])
# The replays: three wide places (the two wide slots and the room slot, the earlier replay that came nearest the observed wait)
H, A, waits = pickle.load(open('res.pkl', 'rb'))
arr = {}
for w in A:
    if w['h']: arr[w['h']['a'], w['h'].get('d')] = min(w['a'], w['h']['a'])
for j in J: j['arr'] = arr.get((j['a'], j['d']), j['a'])
lane0 = []
for h in H:
    if h['slot'] == 'small' and h.get('e'): lane0.append(dict(arr=arr.get((h['a'], h['d']), h['a']), d=h['d'], lane=True))
def replay(jobs, wide, lane, key, tolane):
    # places: `wide` of them take any job by `key`; `lane` take lane jobs alone, in arrival order; a lane job finding no free lane
    # place takes a wide one where one is free (today's overflow)
    js = sorted(jobs, key=lambda j: j['arr']); W = [0.0] * wide; L = [0.0] * lane; heapq.heapify(W); heapq.heapify(L)
    pw, pl = [], []; i = 0; t = 0.0; res = []
    while i < len(js) or pw or pl:
        cand = [js[i]['arr']] if i < len(js) else []
        if pw or pl: cand.append(W[0])
        if pl and L: cand.append(L[0])
        t = max(t, min(cand))
        while i < len(js) and js[i]['arr'] <= t:
            (pl if tolane(js[i]) else pw).append(js[i]); i += 1
        go = True
        while go:
            go = False
            if pl and L and L[0] <= t:
                j = pl.pop(0); heapq.heapreplace(L, t + j['d']); res.append((j, t - j['arr'])); go = True
            elif pw and W[0] <= t:
                j = min(pw, key=lambda j: key(j, t)); pw.remove(j); heapq.heapreplace(W, t + j['d']); res.append((j, t - j['arr'])); go = True
            elif pl and W[0] <= t:
                j = pl.pop(0); heapq.heapreplace(W, t + j['d']); res.append((j, t - j['arr'])); go = True
    return res
def say(name, res, base=None):
    w = sum(x for _, x in res); wd = sum(x for j, x in res if not j.get('lane'))
    b = lambda lo, hi: sum(x for j, x in res if lo <= j['d'] < hi)
    print(f"  {name:66s} {w:7.0f} s{'' if base is None else f' {100*(w-base)/base:+4.0f}%'}  own <30 s {b(0,30):6.0f}, 30-60 {b(30,60):5.0f}, 60+ {b(60,1e9):6.0f}; longest wait {max(x for _, x in res):.0f}; over 5 min {sum(x > 300 for _, x in res)}")
    return w
pk = kindmed(J)
pb = predict(J, BEST); pbb = predict(B, BESTB)
for j in J: j['kind'] = pk[id(j)]; j['two'] = pb[id(j)]; j['full'] = pbb.get(id(j), j['two'])
observed = sum(j['a'] - j['arr'] for j in J)
print('\nobserved wait before a wide place', round(observed), 's;', 'the best pair, every build:', BEST, '; in builder trees:', BESTB)
print('wide queue alone, three places:')
base = say('arrival order', replay(J, 3, 0, lambda j, t: j['arr'], lambda j: False))
for nm, k in (('the kind\'s median', 'kind'), ('the best pair', 'two'), ('the best pair, edits read where the tree is known', 'full'), ('the true seconds', 'd')):
    say('shortest first by ' + nm, replay(J, 3, 0, lambda j, t: (j[k], j['arr']), lambda j: False), base)
for age in (0.25, 0.5, 1.0):
    say(f'shortest first by the best pair (edits), less {age} x its wait', replay(J, 3, 0, lambda j, t: (j['full'] - age * (t - j['arr']), j['arr']), lambda j: False), base)
both = J + lane0
print('with the express lane\'s own', len(lane0), 'builds, three wide places:')
for lane in (1, 2):
    b2 = say(f'lane of {lane}, today\'s telling', replay(both, 3, lane, lambda j, t: j['arr'], lambda j: j.get('lane', False)), None if lane == 1 else b1)
    if lane == 1: b1 = b2
    for lim in (30, 60):
        for nm, k in (('the kind\'s median', 'kind'), ('the best pair (edits)', 'full'), ('the true seconds', 'd')):
            say(f'lane of {lane}, and any build told <{lim} s by {nm}', replay(both, 3, lane, lambda j, t: j['arr'], lambda j: j.get('lane', False) or j[k] < lim), b1)
    say(f'lane of {lane}, today\'s telling, wide shortest first (best pair)', replay(both, 3, lane, lambda j, t: (j.get('full', 0), j['arr']), lambda j: j.get('lane', False)), b1)
    say(f'lane of {lane}, told <60 s, wide shortest first (best pair)', replay(both, 3, lane, lambda j, t: (j.get('full', 0), j['arr']), lambda j: j.get('lane', False) or j['full'] < 60), b1)
print('the control - the same builds and the same number of places, none kept for short builds (what a told lane adds is mostly the place):')
for m in (4, 5):
    say(f'{m} places for any build, arrival order', replay(both, m, 0, lambda j, t: j['arr'], lambda j: False), b1)
    say(f'{m} places for any build, shortest first by the kind\'s median', replay(both, m, 0, lambda j, t: (j.get('kind', 0), j['arr']), lambda j: False), b1)
print('what the lane is told, of', n, 'wide builds:', {f'<{lim} s by {k}': (sum(j[k] < lim for j in J), sum(j[k] < lim and j['d'] >= 60 for j in J)) for lim in (30, 60) for k in ('kind', 'full')}, '(told, of them 60 s or longer)')
print('shortest first, each half of the window, and other pairs:')
mid = (J[0]['a'] + J[-1]['a']) / 2
for nm, js in (('first half', [j for j in J if j['arr'] < mid]), ('second half', [j for j in J if j['arr'] >= mid])):
    b = say(nm + ', arrival order', replay(js, 3, 0, lambda j, t: j['arr'], lambda j: False))
    for k in ('kind', 'two', 'd'): say(f'{nm}, shortest first by {k}', replay(js, 3, 0, lambda j, t: (j[k], j['arr']), lambda j: False), b)
for pair in (['history_median', 'lines_changed'], ['history_median', 'rebuild_lines'], ['step', 'history_median'], ['step', 'rebuild_lines'], ['step', 'dirty_in_closure']):
    pp = predict(J, pair)
    say('shortest first by ' + '+'.join(pair), replay(J, 3, 0, lambda j, t: (pp[id(j)], j['arr']), lambda j: False), base)
