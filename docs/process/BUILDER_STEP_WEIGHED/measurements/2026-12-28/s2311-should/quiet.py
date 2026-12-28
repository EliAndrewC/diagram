# What one run of each builders' step takes by the clock on a quiet machine: from the event logs' Phase lines and calls since SINCE, those whose
# end fell in a minute with a one-minute load under LOAD (22 cores). Usage: quiet.py <events dir> <builder-steps.json> SINCE LOAD UNTIL
# The conflict record (`src` overlap) an apply writes is named `carry` too and is no step: left out.
import bisect, collections, glob, json, statistics, sys
from datetime import datetime
ev, rows, since, limit = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4]); until = sys.argv[5]
def t(s): return datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
load = []
for f in glob.glob(ev + '/samples/mem-samples*.jsonl'):
    for l in open(f, errors='replace'):
        try: o = json.loads(l)
        except ValueError: continue
        if o.get('utc', '') >= since and 'load1' in o: load.append((t(o['utc']), o['load1']))
load.sort(); at = [a for a, _ in load]
def quiet(x):
    i = bisect.bisect(at, x) - 1
    return i >= 0 and x - at[i] < 120 and load[i][1] < limit
took = collections.defaultdict(lambda: collections.defaultdict(float)); cpu = collections.defaultdict(list)
for f in glob.glob(ev + '/*.jsonl'):
    for l in open(f, errors='replace'):
        phase = '"ev":"Phase"' in l
        if not phase and '"PostToolUse' not in l[:200]: continue
        if not phase and '"make":"' not in l: continue
        try: o = json.loads(l)
        except ValueError: continue
        if not since <= o.get('t', '') < until or o.get('src') == 'overlap': continue
        if phase:
            if o.get('make') not in ('builder-checks', 'builder-done') or 'worktrees' not in o.get('clone', ''): continue
            name = o['make'] + ':' + o['step']; s = t(o['t1']) - t(o['t0']); run = (o.get('clone'), o.get('run'))
            if 'cpu' in o: cpu[name].append(o['cpu'])
        else:
            if o.get('make') in ('', None, 'builder-checks', 'builder-done'): continue
            name = 'make ' + o['make']; s = (o.get('ms') or 0) / 1000; run = o.get('id')
        if quiet(t(o['t'])): took[name][run] += s
say = lambda v: f'{len(v):5} runs  p10 {statistics.quantiles(v, n=10)[0] if len(v) > 1 else v[0]:7.2f}  median {statistics.median(v):7.2f}  max {max(v):8.2f}'
seen = set()
for r in json.load(open(rows))['steps']:
    if r.get('state') == 'out' or not r.get('logged'): continue
    print(r['step'])
    for n in r['logged']:
        seen.add(n)
        if n in took: print('   ', say(list(took[n].values())), n, 'cpu ' + str(sorted(cpu[n])) if n in cpu else '')
print('lines of the two commands that no row names')
for n in sorted(took):
    if n not in seen and not n.startswith('make '): print('   ', say(list(took[n].values())), n)
