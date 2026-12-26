# each promotion run of a window: its minutes from start to first test, split into what it waited on and what it compiled
# usage: python3 -I first_test.py <git common dir> <FROM ISO UTC> <TO ISO UTC> <out.tsv>
import json, glob, sys, os, re, datetime as D, collections as C
G, A, B, OUT = sys.argv[1:5]
P = lambda s: D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
# check-3555: the whole machine logged nothing from 09:02Z to 12:01Z that day
LEFT_OUT = {'check-3555'}
runs = []
for l in open(f'{G}/l7r-lane/lane.jsonl'):
    if '"tier":"check"' not in l: continue
    v = json.loads(l)
    if v['event'] == 'run' and A <= v['utc'] < B:
        if v['id'] in LEFT_OUT: continue
        runs.append(v)
ev, tools = [], []
for f in glob.glob(f'{G}/l7r-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"ev":"Phase"' not in l: continue
        c = '/.worktrees/check"' in l; t = '"name":"l7r-tools"' in l
        if not (c or t): continue
        try: v = json.loads(l)
        except ValueError: continue
        if v.get('t1', '') < A or 't0' not in v: continue
        x = (P(v['t0']), P(v['t1']), v['step'], v.get('name', ''), v.get('compiled'), v.get('make'))
        if c: ev.append(x)
        elif t: tools.append(x)
ev.sort(); rows = []
KINDS = ('shared wait', 'token wait, tools', 'tool compile', 'token wait, tests', 'test compile', 'slot tell', 'other')
for v in runs:
    end = P(v['utc']); start = end - v['minutes'] * 60
    mine = [e for e in ev if e[0] >= start - 3 and e[0] < end]
    tests = [e[0] for e in mine if e[2] == 'test']
    log = open(v['attempt'], errors='replace').read() if os.path.exists(v['attempt']) else ''
    asked = 'waiting for the shared build' in log; fell = 'is compiling, so this tree' in log
    stop = min(tests) if tests else end
    pre = [e for e in mine if e[0] < stop]
    begun = min([e[0] for e in pre], default=stop) if asked else start
    # a second belongs to the first kind that holds it, in this order
    waits = [e for e in pre if e[2] == 'slot-wait']; own = [e for e in pre if e[2] == 'tool-build']
    tool = lambda w: w[3] == 'l7r-rust' or any(w[0] < b[1] and b[0] < w[1] + 2 for b in own)
    span = {'token wait, tools': [w for w in waits if tool(w)], 'token wait, tests': [w for w in waits if not tool(w)], 'tool compile': own,
            'test compile': [e for e in pre if e[2] == 'build'], 'slot tell': [e for e in pre if e[2] == 'slot-tell']}
    took = C.Counter()
    for i in range(int(stop - start)):
        t = start + i + .5
        k = 'shared wait' if t < begun else next((k for k, es in span.items() if any(e[0] <= t < e[1] for e in es)), 'other')
        took[k] += 1
    beside = sum(1 for i in range(int(stop - start)) if any(a <= start + i + .5 < b for a, b, *_ in tools))
    built = sum(e[4] or 0 for e in pre if e[2] == 'build')
    rows.append((v['utc'], v['id'], v['code'], 'yes' if tests else 'no', round((stop - start) / 60, 2), *[round(took[k] / 60, 2) for k in KINDS],
                 'fell back' if fell else 'waited' if asked else 'none', len(span['tool compile']), built, round(beside / 60, 2), v['minutes']))
with open(OUT, 'w') as o:
    o.write('\t'.join(('run ended', 'id', 'code', 'ran a test', 'start to first test', *KINDS, 'shared build', 'own tool builds', 'crates compiled', 'staging or develop build beside', 'whole run')) + '\n')
    for r in rows: o.write('\t'.join(map(str, r)) + '\n')
def q(x, p): x = sorted(x); return x[min(len(x) - 1, int(p * len(x)))] if x else 0
for name, sel in (('ran a test', [r for r in rows if r[3] == 'yes']), ('ran none', [r for r in rows if r[3] == 'no'])):
    T = sum(r[4] for r in sel)
    print(f'{name}: {len(sel)} runs, whole {sum(r[-1] for r in sel):.0f} min; to first test (or end) {T:.0f} min, median {q([r[4] for r in sel], .5)}, p90 {q([r[4] for r in sel], .9)}, max {max([r[4] for r in sel], default=0)}')
    for i, k in enumerate(KINDS):
        x = [r[5 + i] for r in sel]; print(f'  {k}: {sum(x):.0f} min ({100 * sum(x) / max(T, 1):.0f}%), median {q(x, .5)}, p90 {q(x, .9)}, max {max(x, default=0)}, over 0.1 min in {sum(y > .1 for y in x)}')
    print('  shared:', C.Counter(r[5 + len(KINDS)] for r in sel), 'own tool builds:', sum(r[6 + len(KINDS)] > 0 for r in sel), 'beside min:', round(sum(r[-2] for r in sel)))
# the shared builds (l7r-tools): how many, their minutes, and the tests' token waits that stood beside one
near = [t for t in tools if t[1] >= P(A) and t[0] < P(B)]
print(f'shared builds: {len(near)}, {sum(t[1] - t[0] for t in near) / 60:.0f} min')
w = b = 0
for v in runs:
    end = P(v['utc']); start = end - v['minutes'] * 60
    for i in range(int(end - start)):
        t = start + i + .5
        if any(e[2] == 'slot-wait' and e[0] <= t < e[1] for e in ev if e[0] >= start - 3 and e[0] < end):
            w += 1; b += any(x[0] <= t < x[1] for x in near)
print(f'token waits of the whole runs: {w / 60:.0f} min, {b / 60:.0f} beside a shared build')
