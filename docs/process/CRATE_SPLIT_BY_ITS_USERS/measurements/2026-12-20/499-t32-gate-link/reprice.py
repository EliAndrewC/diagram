# 499 T32: 499 T31's rows.json re-priced with the link measured here in place of its 6 s (replay.py's formula, unchanged otherwise)
import json, sys
D = '/diagram/.worktrees/light1/docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/'
G = json.load(open(D + 'graph.json')); rows = json.load(open(D + 'rows.json'))
deps, lines = G['deps'], G['lines']; TOT = sum(lines.values()); gate = set(G['gate_closure']); A = G['areas']
def clo(roots):
    out, s = set(), list(roots)
    while s:
        c = s.pop()
        if c not in out: out.add(c); s += deps.get(c, [])
    return out
cut = {a: list(r) for a, r in A.items()}; cut['rest'] = A['rest'] + A['checks']
wired = dict(cut); wired['task'] = A['task'] + A['lane']; wired['land'] = A['land'] + A['lane']
CL = {'cut': {a: clo(r) for a, r in cut.items()}, 'wired': {a: clo(r) for a, r in wired.items()}}
def L(s): return sum(lines.get(c, 0) for c in s)
def rebuilt(ch, within): return {c for c in within if clo([c]) & ch}
def after(r, v, link):
    if not r['known']: return r['secs']
    ch = set(r['changed']); build = r[v + '_build']
    comp = max(r['secs'] - link, 0); full = L(rebuilt(ch & gate, gate))
    union = set().union(*[CL[v][p] for p in build]) if build else set()
    part = L(rebuilt(ch & union, union))
    return (comp * part / full if full else (comp if build else 0)) + sum(link * L(CL[v][p]) / TOT for p in build)
for link in (6.0, float(sys.argv[1])):
    for g in ('builder', 'src', 'all'):
        rs = [r for r in rows if (g == 'all' or (r['tree'].startswith('b') if g == 'builder' else r['tree'] == g))
              and r['out'] in ('built', 'failed') and (r['secs'] or 0) > 1]
        b = sum(r['secs'] for r in rs)
        print(f"link {link:.2f} s  {g:7s} builds {len(rs):3d}  before {b:7.0f} s  saved cut {b - sum(after(r, 'cut', link) for r in rs):6.0f} s  saved wired {b - sum(after(r, 'wired', link) for r in rs):6.0f} s")
