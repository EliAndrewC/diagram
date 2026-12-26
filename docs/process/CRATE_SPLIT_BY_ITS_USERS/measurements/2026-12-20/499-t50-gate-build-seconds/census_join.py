# each census tool build in a builder tree joined to the Phase tool-build line(s) of that tree overlapping it: the binary, cargo's
# seconds, the slot wait, the tell; for l7r-gate, the crates seen compiling against the crates the content says it must rebuild
import json, glob, sys, statistics as st
from datetime import datetime, timezone
G = json.load(open('/diagram/.worktrees/light1/docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/graph.json'))
exec(open('/tmp/499-t50-work2/graphlib.py').read())
def iso(s): return datetime.strptime(s[:19], '%Y-%m-%dT%H:%M:%S').replace(tzinfo=timezone.utc).timestamp()
ph = []
for f in glob.glob('/tmp/499-t50-logs2/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"Phase"' not in l or '2026-12-2' not in l or ('tool-build' not in l and 'slot-wait' not in l): continue
        try: d = json.loads(l)
        except Exception: continue
        if d['t0'] < '2026-12-20T22:55': continue
        d['a'], d['b'] = iso(d['t0']), iso(d['t1']); ph.append(d)
gate = {(d['clone'], d['t0']): d for d in json.load(open('/tmp/499-t50-work2/day.json'))}
# census looks
looks = []
for l in open('/tmp/499-t50-census.jsonl'):
    d = json.loads(l); looks.append((iso(d['t']), d.get('procs', [])))
name2dir = {}
for c in G['gate_closure']:
    n = c.rsplit('/', 1)[1]
    name2dir['l7r_gate' if c == 'rust/gate' else ('l7r_gate_' + n if c.startswith('rust/gate/crates/') else 'l7r_' + n)] = c
rows = []
for d in sorted((x for x in ph if x.get('step') == 'tool-build' and x.get('clone', '').startswith('/diagram/.worktrees/b')), key=lambda x: x['a']):
    if d['a'] < looks[0][0] or d['b'] > looks[-1][0] + 2: continue
    tree = d['clone'].rsplit('/', 1)[1]
    seen, jobs, allc = {}, [], []
    for t, ps in looks:
        if not (d['a'] <= t <= d['b']): continue
        mine = [p['crate'] for p in ps if p.get('prof') == 'tool' and p.get('tree') == tree and p.get('comm') == 'rustc']
        for c in mine: seen[c] = seen.get(c, 0) + 1
        jobs.append(len(mine)); allc.append(sum(1 for p in ps if p.get('comm') in ('rustc', 'clippy-driver')))
    w = [x for x in ph if x.get('step') == 'slot-wait' and x.get('clone') == d['clone'] and -1 <= d['a'] - x['b'] <= 5]
    g = gate.get((d['clone'], d['t0']))
    want = None
    if g and g.get('rebuild') is not None:
        want = set(g['rebuild']) | up(set(g.get('edit_crates') or []))
    seen_dirs = {name2dir[c] for c in seen if c in name2dir}
    rows.append(dict(tree=tree, t0=d['t0'][11:19], name=d.get('name'), make=d.get('make'), wall=round(d['b'] - d['a']),
                     wait=round(w[0]['b'] - w[0]['a']) if w else None, wide=(d.get('wide') or '-')[:45], crates=len(seen),
                     jobs=round(st.mean(jobs), 1) if jobs else None, jmax=max(jobs) if jobs else None, others=round(st.mean(allc), 1) if allc else None,
                     want=len(want) if want is not None else None, extra=sorted(c.rsplit('/', 1)[1] for c in seen_dirs - want) if want is not None else None,
                     base_kl=round(g['rebuild_lines'] / 1000) if g and g.get('rebuild_lines') is not None else None,
                     edit=[c.rsplit('/', 1)[1] for c in g['edit_crates']] if g else None, task=d.get('task')))
for r in rows: print(json.dumps(r))
json.dump(rows, open('/tmp/499-t50-work2/joined.json', 'w'))
