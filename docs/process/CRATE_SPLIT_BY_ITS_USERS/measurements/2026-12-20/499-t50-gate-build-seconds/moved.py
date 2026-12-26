# per build: the keyed gate files changed between the tree's previous green build's HEAD and this build's HEAD, their crates, and
# the crates cargo must rebuild for them (those crates and every crate of l7r-gate's closure built on them), with keyed lines
import json, subprocess, re
G = json.load(open('/diagram/.worktrees/light1/docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/graph.json'))
crates = sorted(G['gate_closure'], key=len, reverse=True)
deps = G['deps']
rdeps = {c: set() for c in G['gate_closure']}
for c, ds in deps.items():
    for x in ds:
        if x in rdeps: rdeps[x].add(c)
def up(cs):
    out, todo = set(cs), list(cs)
    while todo:
        for r in rdeps.get(todo.pop(), ()):
            if r not in out: out.add(r); todo.append(r)
    return out
ALL = set(G['gate_closure']); TOTAL = sum(G['lines'].values())
def keyed(f):
    if f.endswith('.md') or f.endswith('tests.rs') or '/tests/' in f or '/guide/' in f: return False
    return True
B = json.load(open('/tmp/499-t50-work/builds.json'))
cache = {}
for d in B:
    d['changed'] = None; d['rebuild'] = None; d['rebuild_lines'] = None; d['everything'] = False
    if not (d['head'] and d['prev_head']): continue
    if d['head'] == d['prev_head']:
        d['changed'] = []; d['rebuild'] = []; d['rebuild_lines'] = 0; continue
    k = (d['prev_head'], d['head'])
    if k not in cache:
        r = subprocess.run(['git', '-C', '/diagram/.worktrees/light1', 'diff', '--name-only', d['prev_head'], d['head'], '--', 'rust/', '.cargo/', 'rust-toolchain', 'rust-toolchain.toml'],
                           capture_output=True, text=True)
        cache[k] = r.stdout.split() if r.returncode == 0 else None
    files = cache[k]
    if files is None: continue
    ch, every = set(), False
    for f in files:
        if not keyed(f): continue
        if f in ('rust/Cargo.toml', 'rust/Cargo.lock') or f.startswith('.cargo/') or f.startswith('rust-toolchain'):
            every = every or f != 'rust/Cargo.lock'; ch.add('(workspace) ' + f); continue
        for c in crates:
            if f.startswith(c + '/'): ch.add(c); break
    real = [c for c in ch if c in ALL]
    rb = ALL if every else up(real)
    d['changed'] = sorted(ch); d['rebuild'] = sorted(rb); d['everything'] = every
    d['rebuild_lines'] = sum(G['lines'][c] for c in rb)
json.dump(B, open('/tmp/499-t50-work/builds.json', 'w'), indent=0)
D = [d for d in B if d['t0'].startswith('2026-12-20')]
print('known', sum(1 for d in D if d['rebuild'] is not None), 'of', len(D), '; TOTAL lines', TOTAL)
