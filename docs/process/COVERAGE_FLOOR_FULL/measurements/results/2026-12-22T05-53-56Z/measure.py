# COVERAGE_FLOOR_FULL's measure: how often the landing gate's floor held a batch, and what reached main without it.
# usage: python3 -I measure.py <lane.jsonl> <window: the last N changes to reach main>
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1]) if l.strip().startswith('{')]
N = int(sys.argv[2])
landed = []  # (utc, task ids, route)
for r in rows:
    if r.get('event') == 'landed' and r.get('landed'):
        landed.append((r['utc'], r['landed'], 'batch'))
    if r.get('event') == 'direct' and r.get('tasks'):
        landed.append((r['utc'], r['tasks'], 'direct'))
landed.sort()
got, since = 0, None
for utc, t, _ in reversed(landed):
    got += len(t); since = utc
    if got >= N: break
win = [x for x in landed if x[0] >= since]
runs = [r for r in rows if r.get('event') == 'run' and str(r.get('batch', '')).startswith('lane-') and r['utc'] >= since]
def cover(r): return [u for u in r.get('red', []) if u.endswith(('cover-run', 'cover-build'))]
red = [r for r in runs if r.get('red')]
cov = [r for r in runs if cover(r)]
only = [r for r in cov if len(cover(r)) == len(r['red'])]
p = lambda k, v: print(f'{k}\t{v}')
p('window_opens', since); p('window_ends', rows[-1]['utc'])
p('changes_reaching_main', sum(len(t) for _, t, _ in win))
p('of_them_by_batch', sum(len(t) for _, t, k in win if k == 'batch'))
p('of_them_by_direct_route', sum(len(t) for _, t, k in win if k == 'direct'))
p('landing_gate_runs', len(runs)); p('runs_red', len(red)); p('runs_red_in_coverage', len(cov)); p('runs_red_in_coverage_alone', len(only))
p('batches_red_in_coverage', len({r['batch'] for r in cov}))
