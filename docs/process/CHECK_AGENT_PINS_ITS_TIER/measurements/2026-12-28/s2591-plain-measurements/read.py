# S2591: what plain measurements cost, by the model their builders ran on: price a finished task and later builders. Read-only.
# usage, from the root of a tree: read.py <SINCE iso> <UNTIL iso>
# A row a group of the Measurement tasks (first type): plain as rust/gate/crates/lane_dispatch/src/dispatch/model.rs reads it, begun on
# Sonnet or on the session's model by the lane log's run-dispatch lines, and the rest. Price in fresh tokens, as S2548's read.py: read
# from the cache .05, written 2, output 5; Sonnet's tokens at half, its list price beside Opus 5.6's.
import sys, json, re, glob, os, collections as C, statistics as st
since, until = sys.argv[1:3]
G = '/diagram/.git/'
def lines(p):
    for l in open(G + p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if isinstance(d, dict): yield d
def group(f):
    t = open(f).read()
    head = lambda k: (re.search(rf'^{k}: (.*)', t, re.M) or [0, ''])[1]
    if head('type').split(',')[0].strip() != 'Measurement': return None
    s = re.search(r'^### .* Questions: Measurement, ([^:(]*)', t, re.M)
    s = s[1].strip() if s else ''
    return 'plain' if head('kind').startswith('docs/') and s in ('one figure', 'quick count') else 'other'
T = {}
for f in glob.glob('specs/**/*.md', recursive=True):
    m = re.fullmatch(r'(?:F(\d+)\.(T\d+)|(S\d+))\.md', os.path.basename(f))
    if m and group(f): T[(m[1] or 'standalone', m[2] or m[3])] = group(f)
runs, sonnet = C.Counter(), C.Counter()
for d in lines('l7r-lane/lane.jsonl'):
    if d.get('move') != 'run-dispatch' or '(repair' in d['task'] or not since <= d['utc'] < until: continue
    f, _, t = d['task'].partition(' ')
    for x in t.split(','): runs[(f, x)] += 1; sonnet[(f, x)] += d.get('model') == 'sonnet'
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
        k = (f.replace('standalone-tasks', 'standalone').split('-')[0], x); price[k] += p / len(ts)
        if not after: done.add(k)
A = C.defaultdict(list)
for k, n in runs.items():
    if k in T: A['plain, all on Sonnet' if T[k] == 'plain' and sonnet[k] == n else 'plain, some on Sonnet' if sonnet[k] else T[k] + ", on the session's model"].append(k)
for a, ks in sorted(A.items()):
    fin = [k for k in ks if k in done and price[k] > 0]; half = .5 if a == 'plain, all on Sonnet' else 1
    p = [price[k] * half / 1e3 for k in fin] or [0]
    print(f"{a}: {len(ks)} begun, {len(fin)} finished; price a finished task: mean {st.mean(p):.0f} k, middle {st.median(p):.0f} k; with a second builder {sum(runs[k] > 1 for k in ks)}; builders a finished task {sum(runs[k] for k in ks) / max(1, len(fin)):.2f}")
    print('  ' + ', '.join(' '.join(k) for k in sorted(ks)))
