# the runs of runs.tsv that waited for a shared build or built the checks' program: what of that program's crates the snapshot changed
# usage: python3 -I tool_changes.py <git common dir> <repository tree> <runs.tsv>
import json, os, sys, subprocess, re, collections as C
G, R, T = sys.argv[1:4]
git = lambda *a: subprocess.run(('git', '-C', R, *a), capture_output=True, text=True).stdout
snap = {}
for l in open(f'{G}/l7r-lane/lane.jsonl'):
    if '"event":"snapshot"' in l and '"tier":"check"' in l:
        v = json.loads(l); snap[v['id']] = (v['develop'], v['snapshot'])
# l7r-rust's crates, from the manifests: the path dependencies (dev ones left out) walked from rust/gate/crates/rustc
seen, todo = set(), ['rust/gate/crates/rustc']
while todo:
    c = todo.pop()
    if c in seen: continue
    seen.add(c); sec = ''
    for l in open(f'{R}/{c}/Cargo.toml'):
        if l.startswith('['): sec = l.strip()
        m = re.search(r'path = "([^"]+)"', l)
        if m and sec == '[dependencies]': todo.append(os.path.normpath(f'{c}/{m[1]}'))
OWN = {'rust/gate/crates/rustc', 'rust/gate/crates/rustc_base'}
print('l7r-rust is built from', *sorted(seen))
N, W = C.Counter(), C.Counter(); H = None
for l in open(T):
    r = l.rstrip('\n').split('\t')
    if H is None: H = r; continue
    d = dict(zip(H, r)); cost = sum(float(d[k]) for k in ('shared wait', 'token wait, tools', 'tool compile'))
    if d['ran a test'] == 'no': continue
    dev, s = snap[d['id']]
    files = git('diff', '--name-only', f'{dev}...{s}').split()
    hit = {c for c in seen for f in files if f.startswith(c + '/') and '/tests' not in f}
    kind = 'its own crates' if hit & OWN else 'a crate it builds on alone' if hit else 'none of its crates'
    asked = 'waited or built' if d['shared build'] != 'none' or d['own tool builds'] != '0' else 'neither'
    N[asked, kind] += 1; W[asked, kind] += cost
    if asked != 'neither': print(d['id'], d['code'], kind, round(cost, 2), *sorted(x.split('/')[-1] for x in hit))
for k in sorted(N): print(*k, N[k], 'runs', round(W[k], 1), 'min', sep='\t')
