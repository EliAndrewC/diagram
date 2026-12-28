# S2548: builders at low effort against medium, by price a finished task, later builders and reds at promotion. Read-only.
# usage: read.py <SINCE iso> <UNTIL iso> [ids]
# The arm is the `effort` of the lane log's run-dispatch lines; with `ids` it is the first id's last digit instead (odd low, even
# medium), for a stretch before the trial, where both arms ran at medium: the two must not differ then.
# A task with a builder on another model (`model`, the trial of S2596) is in neither arm.
# Price in fresh tokens: read from the cache .05, written 2 (an hour), output 5, as S2536's split.py. The usage log holds a task's
# builders and their reviews in one figure, all its hand-ins, and the work after them.
import sys, json, math, random, collections as C, statistics as st
since, until = sys.argv[1:3]; ids = 'ids' in sys.argv[3:]
G = '/diagram/.git/'
def lines(p):
    for l in open(G + p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if isinstance(d, dict): yield d
def key(f, t): return (f.replace('-tasks', ''), t)
arms, runs, ej = C.defaultdict(set), C.Counter(), C.Counter()
for d in lines('l7r-lane/lane.jsonl'):
    if not since <= d.get('utc', '') < until: continue
    if d.get('move') == 'run-dispatch' and '(repair' not in d['task']:
        f, _, t = d['task'].partition(' '); first = t.split(',')[0]
        if not first[-1:].isdigit(): continue
        e = ('low' if int(first[-1]) % 2 else 'medium') if ids else 'sonnet' if d.get('model') else d.get('effort')
        for x in t.split(','): arms[key(f, x)].add(e); runs[key(f, x)] += 1
    elif d.get('event') == 'eject' and d.get('why') == 'red':
        for x in str(d.get('ticked') or '').replace(',', ' ').split():
            if x[0] in 'ST': ej[x] += 1
last = {}
for d in lines('l7r-events/usage/usage.jsonl'):
    if d.get('tasks') and isinstance(d.get('tokens'), dict) and d['utc'] >= since:
        last[(d['feature'], tuple(d['tasks']), d.get('after'), d['utc'])] = d
price, done = C.Counter(), set()
for (f, ts, after, _), d in last.items():
    t = d['tokens']
    try: p = t['fresh'] + 2 * t['cache_write'] + .05 * t['cache_read'] + 5 * t['output']
    except (KeyError, TypeError): continue
    for x in ts:
        price[key(f, x)] += p / len(ts)
        if not after: done.add(key(f, x))
A = {}
for a in ('low', 'medium'):
    k = [t for t, s in arms.items() if s == {a}]; fin = [t for t in k if t in done]
    A[a] = [price[t] for t in fin if price[t] > 0]; n = max(1, len(fin))
    more = sum(runs[t] > 1 for t in k); red = sum(ej[t[1]] > 0 for t in fin)
    print(f"{a}: {len(k)} tasks begun, {len(fin)} finished; price a finished task: mean {st.mean(A[a])/1e3:.0f} k, middle {st.median(A[a])/1e3:.0f} k; "
          f"with a second builder {more} ({more/max(1,len(k)):.1%}), builders a finished task {sum(runs[t] for t in k)/n:.2f}; put out of promotion for a red {red} ({red/n:.1%})")
print('in both arms, or with none, left out:', sum(s not in ({'low'}, {'medium'}) for s in arms.values()))
random.seed(1)
def boot(f):
    x = sorted(f([random.choice(A['low']) for _ in A['low']]) / f([random.choice(A['medium']) for _ in A['medium']]) - 1 for _ in range(4000))
    return f"{f(A['low'])/f(A['medium'])-1:+.1%}, 95% range {x[100]:+.1%} to {x[3899]:+.1%}"
geo = lambda v: math.exp(sum(map(math.log, v)) / len(v))
print('low against medium, mean:', boot(lambda v: sum(v) / len(v))); print('low against medium, typical (geometric mean):', boot(geo))
sd = st.stdev([math.log(p) for v in A.values() for p in v])
for d in (.1, .15, .2): print(f"to show {d:.0%} less, 4 times in 5: {2 * (2.8 * sd / -math.log(1 - d)) ** 2:.0f} finished tasks an arm")
