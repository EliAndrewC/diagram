# S2596: small changes to tooling built on Sonnet against the session's model: price a finished task, later builders, reds at promotion
# and bugs filed against the task within three days of its finish. Read-only.
# usage, from the root of a tree: read.py [SINCE iso] [UNTIL iso] [before] [works | unbroken | used]
# The arm is `small_trial` of the lane log's first run-dispatch line of a task (rust/gate/crates/lane_dispatch/src/dispatch/model.rs);
# `before` takes instead, for a stretch before the trial, the tasks whose files read small now, by the first id's second binary digit (1:
# sonnet), all on the session's model then: the two must not differ. A last word prints that one figure of the looks alone.
# Price in fresh tokens, as S2548's read.py: read from the cache .05, written 2, output 5; what a Sonnet agent spent (the usage log's
# `parts`) at half, its list price beside Opus 5.6's. It holds all a task's builders, its reviews and the work after its hand-in.
import sys, json, re, glob, math, random, subprocess, collections as C, statistics as st
words = sys.argv[1:]; dates = [w for w in words if w[0].isdigit()] + ['', '9']
since, until = (dates[0], dates[1]) if len(dates) > 2 else ('', '9')
if len(dates) > 3: since, until = dates[:2]
before = 'before' in words; one = [w for w in words if w in ('works', 'unbroken', 'used')]
G = '/diagram/.git/'
def lines(p):
    for l in open(G + p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if isinstance(d, dict): yield d
def head(path):
    h = open(path, errors='replace').read().split('\n---\n')[0]
    return {k: v for k, _, v in (l.partition(': ') for l in h.split('\n'))}
FILES = {}
for p in glob.glob('specs/**/*.md', recursive=True):
    m = re.fullmatch(r'.*/(?:F(\d+)\.(T\d+)|(S\d+))\.md', p)
    if m: FILES[(m[1] or 'standalone', m[2] or m[3])] = (p, head(p))
def small(k):
    h = FILES.get(k, ('', {}))[1]; r = h.get('rule', '')
    return (h.get('kind') == 'local/tooling' and r.startswith(('serves ', 'none')) and h.get('blocking') != 'yes'
            and not h.get('type', '').startswith('Measurement') and not re.search(r'(is|are|stands?) red', h.get('title', '')))
arm, effort, runs, ej = {}, {}, C.Counter(), C.Counter()
for d in lines('l7r-lane/lane.jsonl'):
    if not since <= d.get('utc', '') < until: continue
    if d.get('move') == 'run-dispatch' and '(repair' not in d['task']:
        f, _, t = d['task'].partition(' '); ks = [(f, x) for x in t.split(',')]
        a = d.get('small_trial')
        if before and all(map(small, ks)): a = 'sonnet' if int(ks[0][1][1:]) // 2 % 2 else 'session'
        for k in ks:
            if k not in runs and a: arm[k] = a; effort[k] = d.get('effort')
            runs[k] += 1
    elif d.get('event') == 'eject' and d.get('why') == 'red':
        for x in str(d.get('ticked') or '').replace(',', ' ').split(): ej[x] += 1
last = {}
for d in lines('l7r-events/usage/usage.jsonl'):
    if d.get('tasks') and isinstance(d.get('tokens'), dict) and d['utc'] >= since:
        last[(d['feature'], tuple(d['tasks']), d.get('after'), d['utc'])] = d
cost = lambda t: t.get('fresh', 0) + 2 * t.get('cache_write', 0) + .05 * t.get('cache_read', 0) + 5 * t.get('output', 0)
price, done = C.Counter(), {}
for (f, ts, after, utc), d in last.items():
    p = cost(d['tokens']) - sum(cost(x['tokens']) / 2 for x in d.get('parts') or []
        if isinstance(x, dict) and isinstance(x.get('tokens'), dict) and 'sonnet' in str(x.get('model')))
    for x in ts:
        k = (f.replace('standalone-tasks', 'standalone').split('-')[0], x); price[k] += p / len(ts)
        if not after: done[k] = min(utc, done.get(k, '9'))
# a bug against a task: a later one filed as a bugfix whose title names it, its file first committed within three days of the finish
born, at = {}, 0
if not one or 'unbroken' in one:
    log = subprocess.run(['git', 'log', '--diff-filter=A', '--name-only', '--no-renames', '--format=@%ct', '--since=' + (since or '2026-12-28'), '--', 'specs'], capture_output=True, text=True).stdout
    for l in log.split('\n'):
        m = re.fullmatch(r'.*/(S\d+)\.md', l)
        if l.startswith('@'): at = int(l[1:])
        elif m: born[('standalone', m[1])] = min(at, born.get(('standalone', m[1]), at))
from datetime import datetime
secs = lambda u: datetime.fromisoformat(u.replace('Z', '+00:00')).timestamp()
bugs = C.defaultdict(list)
named = [(k, set(re.findall(r'\bS\d+\b', h.get('title', '')))) for k, (_, h) in FILES.items() if k[0] == 'standalone' and h.get('bugfix') == 'yes']
for k in arm:
    for b, ids in named:
        if k in done and k[0] == 'standalone' and b != k and k[1] in ids and 0 <= born.get(b, 0) - secs(done[k]) <= 3 * 86400: bugs[k].append(b[1])
A, share = {}, {}
def row(name, ks):
    fin = [k for k in ks if k in done and price[k] > 0]; n = max(1, len(fin)); p = [price[k] / 1e3 for k in fin]
    more, red, bug = sum(runs[k] > 1 for k in ks), sum(ej[k[1]] > 0 for k in fin), sum(bool(bugs[k]) for k in fin)
    share[name] = red + bug
    if not one:
        print(f"{name}: {len(ks)} begun, {len(fin)} finished; price a finished task: mean {st.mean(p or [0]):.0f} k, middle {st.median(p or [0]):.0f} k; with a second builder {more} "
              f"({more / max(1, len(ks)):.1%}); put out of promotion for a red {red} ({red / n:.1%}); a bug filed against it {bug}: {', '.join(k[1] + ' by ' + '+'.join(bugs[k]) for k in fin if bugs[k]) or 'none'}")
    return p
for a in ('sonnet', 'session'): A[a] = row(a, [k for k in arm if arm[k] == a])
if one:
    print({'works': round(st.median(A['sonnet']) / st.median(A['session']), 3) if A['sonnet'] and A['session'] else 'none finished in an arm',
           'unbroken': share['sonnet'] - share['session'], 'used': sum(a == 'sonnet' for a in arm.values())}[one[0]]); sys.exit()
for e in ('low', 'medium'): row(f"session, at {e}", [k for k in arm if arm[k] == 'session' and effort[k] == e])
if min(map(len, A.values())) < 2: sys.exit('too few finished to compare')
random.seed(1)
def boot(f):
    x = sorted(f(random.choices(A['sonnet'], k=len(A['sonnet']))) / f(random.choices(A['session'], k=len(A['session']))) - 1 for _ in range(4000))
    return f"{f(A['sonnet']) / f(A['session']) - 1:+.1%}, 95% range {x[100]:+.1%} to {x[3899]:+.1%}"
print('sonnet against session, mean:', boot(st.mean)); print('sonnet against session, typical (geometric mean):', boot(st.geometric_mean))
sd = st.stdev([math.log(p) for v in A.values() for p in v])
for d in (.2, .3, .4): print(f"to show {d:.0%} less, 4 times in 5: {2 * (2.8 * sd / -math.log(1 - d)) ** 2:.0f} finished tasks an arm")
