# 499 T32: each series-2 build measured (wall, the binary's unit = its main.rs and link, the rest rustc) against 499 T31's estimate
import json, sys, collections, statistics as st
sys.path.insert(0, '/tmp'); import importlib.util
spec = importlib.util.spec_from_file_location('u', '/tmp/499-t32-units.py')
G = json.load(open('/diagram/.worktrees/light1/docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/graph.json'))
deps, lines = G['deps'], G['lines']; TOT = sum(lines.values()); gate = set(G['gate_closure'])
def clo(roots):
    out, st_ = set(), list(roots)
    while st_:
        c = st_.pop()
        if c in out: continue
        out.add(c); st_ += deps.get(c, [])
    return out
CL = {'whole': gate, 'land': clo(G['areas']['land']), 'checks': clo(G['areas']['checks'])}
def L(s): return sum(lines.get(c, 0) for c in s)
def rebuilt(e, within): return {c for c in within if e in clo([c])}
def unit(path):
    s = open(path).read(); i = s.find('const UNIT_DATA = ') + 18; us = json.loads(s[i:s.find('];', i) + 1])
    b = [u for u in us if u['target'].strip().startswith('bin')]
    return len(us) - len(b), sum(u['duration'] for u in us if u not in b), sum(u['duration'] for u in b)
rows = [l.rstrip('\n').split('\t') for l in open('/tmp/499-t32-results.tsv') if l.count('\t') == 5]
W = {r[0]: float(r[2]) for r in rows if r[1] == 'whole'}
print('label\tprogram\twall_s\tunits\trustc_s\tbin_unit_s\tload0\tload1\tT31_est_s')
for lab, prog, wall, rc, l0, l1 in rows:
    n, ru, bi = unit(f'/tmp/499-t32-logs/{lab}-{prog}.html')
    e = lab.split('-')[0]; key = 'rust/gate/crates/' + e
    if lab == 'prep' or key not in gate: est = ''
    elif key not in CL[prog]: est = '0.0'
    else:
        full = L(rebuilt(key, gate)); part = L(rebuilt(key, CL[prog]))
        est = f"{max(W[lab] - 6, 0) * part / full + 6 * L(CL[prog]) / TOT:.1f}"
    print(f'{lab}\t{prog}\t{float(wall):.1f}\t{n}\t{ru:.1f}\t{bi:.2f}\t{l0}\t{l1}\t{est}')
