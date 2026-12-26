# the census's tool-profile rustc samples grouped into builds by tree (a gap of 30 s splits), each build's crates seen compiling,
# the rustc of its own running at a look (the jobs it got) and the compilers of every tree at the same looks
import json, sys, statistics as st
from datetime import datetime
looks = []
for l in open(sys.argv[1]):
    d = json.loads(l)
    looks.append((datetime.strptime(d['t'], '%Y-%m-%dT%H:%M:%SZ'), d.get('procs', [])))
builds = {}
out = []
for t, ps in looks:
    mine = {}
    for p in ps:
        if p.get('prof') == 'tool' and p.get('tree', '?') != '?' and p.get('comm') == 'rustc':
            mine.setdefault(p['tree'], []).append(p['crate'])
    total = sum(1 for p in ps if p.get('comm') in ('rustc', 'clippy-driver'))
    for tree, cr in mine.items():
        b = builds.get(tree)
        if not b or (t - b['last']).total_seconds() > 30:
            b = {'tree': tree, 'first': t, 'last': t, 'crates': {}, 'jobs': [], 'all': []}
            builds[tree] = b; out.append(b)
        b['last'] = t
        for c in cr: b['crates'][c] = b['crates'].get(c, 0) + 1
        b['jobs'].append(len(cr)); b['all'].append(total)
for b in out:
    secs = (b['last'] - b['first']).total_seconds() + 2
    top = sorted(b['crates'].items(), key=lambda kv: -kv[1])
    print('%s %s-%s %4.0f s seen  crates %2d  jobs mean %.1f max %d  all compilers mean %.1f  top: %s' % (
        b['tree'], b['first'].strftime('%H:%M:%S'), b['last'].strftime('%H:%M:%S'), secs, len(b['crates']),
        st.mean(b['jobs']), max(b['jobs']), st.mean(b['all']), ', '.join('%s %ds' % (c.replace('l7r_gate_', ''), 2 * n) for c, n in top[:6])))
