# the gate crates' graph at a tree: normal path deps, areas, each area program's closure and its keyed lines
import os
import os, re, sys, json, subprocess
ROOT = sys.argv[1] if len(sys.argv) > 1 else '.'
def manifests(root):
    out = {}
    for dp, dns, fns in os.walk(os.path.join(root, 'rust')):
        dns[:] = [d for d in dns if d not in ('target', 'tests', 'guide', '.git')]
        if 'Cargo.toml' in fns:
            out[os.path.relpath(dp, root)] = open(os.path.join(dp, 'Cargo.toml')).read()
    return out
def parse(man):
    name = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', man, re.M | re.S)
    deps, sec = [], None
    for line in man.splitlines():
        m = re.match(r'^\[([^\]]+)\]', line)
        if m: sec = m.group(1); continue
        if sec in ('dependencies',) or (sec and re.match(r'target\..*\.dependencies$', sec)):
            m = re.match(r'^([A-Za-z0-9_-]+)\s*=.*path\s*=\s*"([^"]+)"', line)
            if m: deps.append(m.group(2))
    return (name.group(1) if name else None), deps
def keyed_lines(root, d):
    n = 0
    for dp, dns, fns in os.walk(os.path.join(root, d)):
        dns[:] = [x for x in dns if x not in ('tests', 'guide', 'target')]
        if dp != os.path.join(root, d) and 'Cargo.toml' in fns: dns[:] = []; continue
        for f in fns:
            if f.endswith('.rs') and f != 'tests.rs' and not f.endswith('_tests.rs'):
                n += sum(1 for _ in open(os.path.join(dp, f), errors='replace'))
    return n
def graph(root):
    g, names = {}, {}
    for d, man in manifests(root).items():
        nm, deps = parse(man)
        if not nm: continue
        names[d] = nm
        g[d] = [os.path.normpath(os.path.join(d, p)) for p in deps]
    return g, names
def closure(g, starts):
    seen, st = set(), list(starts)
    while st:
        x = st.pop()
        if x in seen: continue
        seen.add(x); st += g.get(x, [])
    return seen
def area(d):
    if not d.startswith('rust/gate/crates/'): return None
    c = d.split('/')[-1]
    for a in ('lane', 'land', 'task', 'measure'):
        if c == a or c.startswith(a + '_'): return a
    if c in ('checks', 'reviews'): return c
    return 'rest'
if __name__ == '__main__':
    g, names = graph(ROOT)
    gate = closure(g, ['rust/gate'])
    areas = {}
    for d in g['rust/gate']:
        a = area(d)
        if a: areas.setdefault(a, []).append(d)
    lines = {d: keyed_lines(ROOT, d) for d in gate}
    res = {'gate_closure': sorted(gate), 'lines': lines, 'areas': areas, 'deps': {d: g[d] for d in gate}}
    res['area_closure'] = {a: sorted(closure(g, ds)) for a, ds in areas.items()}
    json.dump(res, open(os.path.dirname(os.path.abspath(__file__)) + '/graph.json', 'w'), indent=1)
    tot = sum(lines.values())
    print('gate closure', len(gate), 'crates', tot, 'keyed lines')
    for a, ds in sorted(areas.items()):
        cl = res['area_closure'][a]
        print(f"{a:8} direct {len(ds):2}  closure {len(cl):2} crates {sum(lines.get(x,0) for x in cl):7} lines ({100*sum(lines.get(x,0) for x in cl)/tot:.0f}%)  areas reached: {sorted(set(area(x) for x in cl if area(x)))}")
