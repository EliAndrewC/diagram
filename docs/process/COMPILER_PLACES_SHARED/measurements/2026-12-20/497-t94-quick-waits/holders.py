# Who held the compiler tokens while a quick build waited: holders.py <from> <to> [<kept.json>]
# Streams the event logs' Phase lines (kept.json: the lines kept, read in place of the logs where it is there). The logs keep no ledger of
# tokens, so a token is told by what ran: each running build holds one first token to its end, and what is left of the six a quick build
# may start on (2-7, the critical path's two aside) was grown into by a running build, or stood idle.
import collections, glob, json, os, sys
from datetime import datetime
lo, hi = sys.argv[1:3]; kept = sys.argv[3] if len(sys.argv) > 3 else ''
E = '/diagram/.git/l7r-events/'
P = lambda x: datetime.fromisoformat(x.replace('Z', '+00:00')).timestamp()
A, B = P(lo), P(hi); PAD = 3600
KEEP = {'build', 'check', 'tool-build', 'lint', 'cover-build', 'prewarm', 'slot-wait', 'slot-small'}
if kept and os.path.exists(kept): rows = json.load(open(kept))
else:
    rows, seen = [], set()
    for f in glob.glob(E + '*.jsonl'):
        if os.path.getmtime(f) < A: continue
        with open(f, errors='replace') as h:
            for l in h:
                if '"Phase"' not in l or '"rust"' not in l: continue
                try: r = json.loads(l)
                except ValueError: continue
                if r.get('src') != 'rust' or r.get('step') not in KEEP or not r.get('t1') or r.get('scratch') or r.get('nested'): continue
                a, b = P(r['t0']), P(r['t1'])
                if b < A - PAD or a > B + PAD: continue
                k = (r['step'], r['t0'], r['t1'], r.get('clone'), str(r.get('crates')), r.get('name'))
                if k in seen: continue
                seen.add(k); rows.append([a, b, r['step'], r.get('code'), r.get('compiled'), r.get('make') or '', r.get('clone') or '', str(r.get('crates')), r.get('wide') or '', r.get('name') or ''])
    if kept: json.dump(rows, open(kept, 'w'))
by = collections.defaultdict(list)
for r in rows: by[r[6]].append(r)
J = []
for cl, l in by.items():
    W = [r for r in l if r[2] == 'slot-wait']; S = [r for r in l if r[2] == 'slot-small']
    for a, b, s, code, n, mk, _, cr, wide, name in l:
        if s.startswith('slot-'): continue
        # nothing compiled: a tool build of nothing to do, or a check whose cargo was fresh, is still a build that asked
        near = [w for w in W if (abs(w[1] - a) < 1.5 if s == 'tool-build' else w[0] >= a - .5 and w[1] <= b + .5)]
        wait = sum(w[1] - w[0] for w in near); ws = min((w[0] for w in near), default=a); start = max((w[1] for w in near), default=a)
        lane = any(a - 5 <= x[0] <= b + .5 and x[7] == cr for x in S)
        crit = mk in ('check-tier', 'land') or cl.endswith(('/land', '/check')) or s == 'tool-build' and cl == '/diagram'
        J.append(dict(ws=ws, start=start, end=b, wait=wait, run=max(b - start, .05), cls='crit' if crit else 'lane' if lane else 'long', step=s, n=n, tree=cl.split('/')[-1], make=mk, wide=wide, crates=cr, name=name))
hours = (B - A) / 3600
Q = [j for j in J if A <= j['ws'] < B and j['run'] < 15 and j['cls'] != 'crit' and j['step'] != 'prewarm' and j['tree'][:1] == 'b' and j['tree'][1:].isdigit()]
for c in ('lane', 'long'):
    q = [j for j in Q if j['cls'] == c]; late = [j for j in q if j['wait'] > 30]
    print(f"{c}: {len(q)} quick, {len(late)} waited past 30 s; {sum(j['wait'] for j in q)/60/hours:.1f} min an hour waited, {sum(j['wait'] for j in late)/60/hours:.1f} by those; longest {max((j['wait'] for j in q), default=0):.0f} s; told wide {sum(bool(j['wide']) for j in late)} of the late")
    sec = collections.Counter(); top = collections.Counter(); who = collections.defaultdict(collections.Counter); T = 0
    for j in late:
        t = j['ws']; mine = collections.Counter()
        while t < j['start']:
            live = [k for k in J if k is not j and k['start'] <= t < k['end']]; T += 1
            first = [k for k in live if k['cls'] != 'crit']
            for k in first:
                kind = ('a pre-warm' if k['step'] == 'prewarm' else 'a lane build' if k['cls'] == 'lane' else 'a long-class build') + (', itself over 30 s' if k['run'] > 30 else ', itself 30 s or less')
                mine[kind] += 1; who[kind][k['step'] + (' of 1 crate' if k['n'] == 1 else ' of more' if k['n'] else '')] += 1
            mine['grown into, or idle'] += max(0, 6 - len(first)); mine['(critical builds running)'] += len(live) - len(first)
            t += 1
        sec += mine; real = {k: v for k, v in mine.items() if k[0] != '('}
        if real: top[max(real, key=real.get)] += 1
        j['mine'] = mine
    for k, v in sec.most_common(): print(f"   {v/max(T,1):5.2f} tokens on average: {k}; the most of them in {top[k]} waits", dict(who[k].most_common(4)))
    for j in sorted(late, key=lambda j: -j['wait']): print('     ', datetime.utcfromtimestamp(j['ws']).strftime('%H:%M:%S'), f"{j['wait']:.0f} s", j['tree'], j['step'], j['crates'][:50], j['name'], {k: round(v/j['wait'], 1) for k, v in j['mine'].items()}, j['wide'][:60])
print('lane builds in the window by how long they ran, their token-minutes:')
L = [j for j in J if A <= j['ws'] < B and j['cls'] == 'lane']
for a, b in ((0, 15), (15, 30), (30, 60), (60, 1e9)):
    x = [j for j in L if a <= j['run'] < b]; print(f"   {a}-{b:.0f} s: {len(x)}, {sum(j['run'] for j in x)/60:.0f} min")
# Grown into, or idle? The sampler's live rustc (every 10 s) at the late lane waits: firsts are the builds then running
S = []
for f in ('mem-samples.1.jsonl', 'mem-samples.jsonl'):
    with open(E + 'samples/' + f) as h:
        for l in h:
            if not lo[:13] <= l[8:21] <= hi[:13]: continue
            try: r = json.loads(l)
            except ValueError: continue
            S.append((P(r['utc']), r['rustc'], r['load1'], (r.get('mem_use') or {}).get('used', 0) / 2**30))
late = [j for j in Q if j['cls'] == 'lane' and j['wait'] > 30]
looks = [(s, sum(k['start'] <= s[0] < k['end'] for k in J)) for s in S if any(j['ws'] <= s[0] < j['start'] for j in late)]
print(f"samples in a late lane wait: {len(looks)}; rustc live, how often each: {sorted(collections.Counter(s[1] for s, _ in looks).items())}; mean {sum(s[1] for s, _ in looks)/max(1,len(looks)):.1f} over {sum(n for _, n in looks)/max(1,len(looks)):.1f} builds running")
# The same lane waits with a ninth token a lane build alone starts on (497 T96), taken where it finds none free: a lane build that waited gets it
# at once where it stands free, else when its holder is done or at the time it started in truth. GUESS: the waits of the others stay as they were.
# `to its end`: held as long as the build runs; `given up after s`: traded for a token of the eight s seconds in, the best a trade could do
W = sorted((j for j in J if j['cls'] == 'lane' and j['wait'] > .5 and A <= j['ws'] < B), key=lambda j: j['ws'])
def ninth(most):
    free, left, n, held_long = 0.0, 0.0, 0, 0
    for j in W:
        at = max(j['ws'], free); quick = j in late_q
        if at < j['start']:
            free = at + min(j['run'], most); got = at - j['ws']
            held_long += j['run'] > 30
        else: got = j['wait']
        if quick: left += got; n += got > 30
    return f"{n} late waits, {left/60/hours:.1f} min an hour; {held_long} of its takers ran over 30 s"
late_q = [j for j in Q if j['cls'] == 'lane']
print('a ninth token, held to its end:', ninth(1e9))
for s in (30, 15, 5): print(f'a ninth token, given up after {s} s:', ninth(s))
