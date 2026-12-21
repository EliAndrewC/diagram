# tool-build and slot-wait Phase lines of the builder trees in a window, by binary and make (497 T17)
import json, glob, sys, collections
from datetime import datetime, timezone
def ts(s): return datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
A, B = ts(sys.argv[1]), ts(sys.argv[2])
PAPER = {'decide','plan-delta','plan-verdict','process-refs','tiers','help','task-time','task-withdraw','claims-triage'}
builds, waits, seen = [], [], set()
for f in glob.glob('/tmp/497-t17-logs/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"Phase"' not in line or ('tool-build' not in line and 'slot-wait' not in line): continue
        try: d = json.loads(line)
        except Exception: continue
        c = d.get('clone','')
        if not c.startswith('/diagram/.worktrees/b'): continue
        a = ts(d['t0'])
        if not (A <= a < B): continue
        k = (d['step'], c, d['t0'], d.get('name'))
        if k in seen: continue
        seen.add(k); d['a'] = a; d['b'] = ts(d['t1']); d['feat'] = f.split('/')[-1][:3]
        (builds if d['step']=='tool-build' else waits).append(d)
used = set()
for d in sorted(builds, key=lambda d: d['a']):
    m = [(i,w) for i,w in enumerate(waits) if i not in used and w['clone']==d['clone'] and -1.5 <= d['a']-w['b'] <= 5]
    d['wait'] = 0
    if m:
        i,w = min(m, key=lambda x: abs(d['a']-x[1]['b'])); used.add(i); d['wait'] = w['b']-w['a']
def row(n, rs): print('%-40s %4d builds %7.0f s building %7.0f s slot wait' % (n, len(rs), sum(r['b']-r['a'] for r in rs), sum(r['wait'] for r in rs)))
row('all', builds)
for n in sorted({d['name'] for d in builds}): row('binary '+n, [d for d in builds if d['name']==n])
row('D candidates: l7r-gate, a paperwork make', [d for d in builds if d['name']=='l7r-gate' and d.get('make') in PAPER])
for m in sorted(PAPER): 
    rs=[d for d in builds if d['name']=='l7r-gate' and d.get('make')==m]
    if rs: row('  make '+m, rs)
row('E candidates: l7r-rust', [d for d in builds if d['name']=='l7r-rust'])
for m in sorted({d.get('make') or '(none)' for d in builds if d['name']=='l7r-rust'}): row('  make '+m, [d for d in builds if d['name']=='l7r-rust' and (d.get('make') or '(none)')==m])
json.dump(builds, open(sys.argv[3],'w'), indent=0)
