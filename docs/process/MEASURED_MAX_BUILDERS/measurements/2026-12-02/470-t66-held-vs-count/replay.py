# 470 T66: what holds a pool tree past the stepped builder count, and the trees held under the rule "a new tree only under the
# count, a lane repair or fix-up excepted" - replayed from the pool's log (builder-pool.log: take/release/done/brief, each line's
# `builders` the count the handout read) for 2026-12-01..02.
# usage: python3 replay.py <builder-pool.log>
import json, sys, collections, statistics
from datetime import datetime, UTC
f = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
DAY0, DAY1 = f('2026-12-01T00:00:00Z'), f('2026-12-03T00:00:00Z')
ev = []
for l in open(sys.argv[1]):
    try: d = json.loads(l)
    except Exception: continue
    if 'utc' in d: d['t'] = f(d['utc']); ev.append(d)
ev.sort(key=lambda d: d['t'])
held = {}            # tree -> (detail, since, kind)
count = None         # the count in force: the last line's `builders`
briefs = {}          # (tree, detail) -> the brief line
for d in ev:
    if d['event'] == 'brief': briefs[(d['tree'], d['detail'])] = d
holds = []           # (start, end, detail, cls, count at take, held before)
def cls_of(d):
    b = briefs.get((d['tree'], d['detail']))
    if b is None: return 'no brief'
    if b.get('repair'): return 'repair/fix-up'
    if b.get('kind') == 'measurement': return 'measurement'
    if b.get('sched_ok'): return 'SCHED_OK'
    return 'ordinary'
since_done = []      # seconds a tree stayed held after its holder's `done` (hand-in) line
done_at = {}
for d in ev:
    if 'builders' in d: count = d['builders']
    e, tr = d['event'], d.get('tree')
    if e == 'take':
        before = len([x for x in held if x != tr])
        held[tr] = (d['detail'], d['t'], cls_of(d), count, before)
    elif e in ('release',) and tr in held:
        det, s, c, n, b = held.pop(tr)
        holds.append((s, d['t'], det, c, n, b))
        if tr in done_at: since_done.append(d['t'] - done_at.pop(tr))
    elif e == 'done' and tr in held:
        done_at[tr] = d['t']
for tr, (det, s, c, n, b) in held.items():
    holds.append((s, DAY1, det, c, n, b))
day = [h for h in holds if DAY0 <= h[0] < DAY1]
print(f'takes 2026-12-01..02: {len(day)}')
over = [h for h in day if h[4] is not None and h[5] >= h[4]]
print(f'takes with the trees already held at or past the count the handout read: {len(over)} ({100*len(over)/len(day):.0f}%)')
for c, n in collections.Counter(h[3] for h in over).most_common():
    allc = sum(1 for h in day if h[3] == c)
    print(f'  {c:14} {n:4} of its {allc}')
print('  by the count read:', dict(sorted(collections.Counter(h[4] for h in over).items())))
print(f'a tree held past its hand-in (done line to release): {len(since_done)} hand-ins, max {max(since_done):.0f} s, over 60 s: {sum(s>60 for s in since_done)}')
# the time-weighted trees held, by the count in force, actual and under the rule
def series(hs):
    return sorted([(s, 1) for s, e, *_ in hs] + [(e, -1) for s, e, *_ in hs])
counts = [(d['t'], d['builders']) for d in ev if 'builders' in d]
import bisect
CT = [c[0] for c in counts]
def count_at(t):
    j = bisect.bisect_right(CT, t) - 1
    return counts[j][1] if j >= 0 else None
def weighted(hs):
    pts = series(hs); n = 0; acc = collections.defaultdict(lambda: [0.0, 0.0]); last = None
    for t, dlt in pts:
        if last is not None and t > last:
            a, b = max(last, DAY0), min(t, DAY1)
            if b > a:
                c = count_at(a)
                acc[c][0] += n * (b - a); acc[c][1] += (b - a)
        n += dlt; last = t
    return {c: (v[0] / v[1], v[1] / 3600) for c, v in acc.items() if v[1] > 0}
def under_rule(hs):
    """a take past the count waits, its hold the same length, until a tree frees under the count; a repair or fix-up never waits.
    A discrete-event replay: each hold's end frees a tree, and the waiting takes start in their order while held < the count."""
    out, waiting, live, waits = [], [], [], []
    def free_until(t):
        while live and min(live) <= t:
            end = min(live); live.remove(end)
            while waiting and len(live) < (count_at(end) or 99):
                ws, wd, det, c = waiting.pop(0)
                live.append(end + wd); out.append((end, end + wd, det, c)); waits.append(end - ws)
    for s, e, det, c, n, b in sorted(hs):
        free_until(s)
        if c == 'repair/fix-up' or len(live) < (count_at(s) or 99):
            live.append(e); out.append((s, e, det, c))
        else:
            waiting.append((s, e - s, det, c))
    free_until(float('inf'))
    return out, waits, len(waiting)
win = [h for h in holds if h[1] > DAY0 and h[0] < DAY1]
a = weighted(win)
r, waits, left = under_rule([h for h in holds if h[0] < DAY1 and h[1] > DAY0 - 86400])
b = weighted(r)
print('trees held, time-weighted, by the count in force (the count the last pool line read):')
print('  count  hours   actual  under the rule')
for c in sorted(k for k in a if k is not None):
    print(f'  {c:5} {a[c][1]:6.1f}   {a[c][0]:5.2f}   {b.get(c, (float("nan"),))[0]:5.2f}')
tot = lambda m: sum(v[0]*v[1] for v in m.values())/sum(v[1] for v in m.values())
print(f'  all         actual {tot(a):.2f}, under the rule {tot(b):.2f}')
dw = waits
if dw: print(f'deferred takes: {len(dw)}, wait median {statistics.median(dw)/60:.1f} min, mean {statistics.mean(dw)/60:.1f} min, max {max(dw)/60:.0f} min; never started by the window end: {left}')
