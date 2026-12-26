# the correctness tier's own tool builds of a window: which snapshots built each program, what of its crates they changed, and what stood behind the build
# usage: python3 -I tier_tools.py <git common dir> <FROM ISO UTC> <TO ISO UTC> <out.tsv>
import json, glob, sys, os, re, subprocess, datetime as D, collections as C
G, A, B, OUT = sys.argv[1:5]
P = lambda s: D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
git = lambda *a: subprocess.run(('git', '--git-dir', G, *a), capture_output=True, text=True, errors='replace').stdout
OWN = {'l7r-gate': 'rust/gate', 'l7r-guard': 'rust/guard', 'l7r-rust': 'rust/gate/crates/rustc'}
snap, runs, ev = {}, [], []
for l in open(f'{G}/l7r-lane/lane.jsonl'):
    if '"tier":"check"' not in l: continue
    v = json.loads(l)
    if v['event'] == 'snapshot': snap[v['id']] = (v['develop'], v['snapshot'])
    if v['event'] == 'run' and A <= v['utc'] < B: runs.append(v)
for f in glob.glob(f'{G}/l7r-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"ev":"Phase"' not in l or '/.worktrees/check"' not in l: continue
        try: v = json.loads(l)
        except ValueError: continue
        if v.get('t1', '') < A or 't0' not in v: continue
        ev.append((P(v['t0']), P(v['t1']), v['step'], v.get('name', '')))
ev.sort(); kept = {}
def closure(s, root):  # a program's crates by the snapshot's own manifests, dev dependencies left out
    names = [x for x in git('ls-tree', '-r', s, 'rust').splitlines() if x.endswith('/Cargo.toml')]
    key = (root, hash(tuple(names)))
    if key in kept: return kept[key]
    have = {x.split('\t')[1][:-11] for x in names}; seen, todo = set(), [root]
    while todo:
        c = todo.pop()
        if c in seen or c not in have: continue
        seen.add(c); sec = ''
        for l in git('show', f'{s}:{c}/Cargo.toml').splitlines():
            if l.startswith('['): sec = l.strip()
            m = re.search(r'path = "([^"]+)"', l)
            if m and sec == '[dependencies]': todo.append(os.path.normpath(f'{c}/{m[1]}'))
    kept[key] = seen, have
    return kept[key]
N, M, S = C.Counter(), C.Counter(), C.Counter(); rows = []; per = []
for v in runs:
    if v['id'] not in snap: continue
    end = P(v['utc']); start = end - v['minutes'] * 60; dev, s = snap[v['id']]
    mine = [e for e in ev if start - 3 <= e[0] < end]
    files = [f for f in git('diff', '--name-only', f'{dev}...{s}').split() if '/tests' not in f]
    work = [e for e in mine if e[2] in ('test', 'build')]; tot = alone = 0
    for p, root in OWN.items():
        seen, have = closure(s, root)
        crate = lambda f: max((c for c in have if f.startswith(c + '/')), key=len, default='')
        hit = {crate(f) for f in files if f.startswith('rust/')} & seen
        kind = 'its own crate' if root in hit else 'a crate it builds on' if hit else 'none of its crates'
        own = [e for e in mine if e[2] == 'tool-build' and e[3] == p]
        t = sum(e[1] - e[0] for e in own) / 60
        a = sum(not any(w[0] <= x < w[1] for w in work) for e in own for x in [e[0] + i + .5 for i in range(int(e[1] - e[0]))]) / 60
        N[p, kind, bool(own)] += 1; M[p, kind] += t; S[p, kind] += a; tot += t; alone += a
        rows.append((v['utc'], v['id'], p, kind, len(own), round(t, 2), round(a, 2), v['minutes']))
    per.append((tot, alone, v['minutes']))
with open(OUT, 'w') as o:
    o.write('run ended\tid\tprogram\tsnapshot changed\tbuilds\tminutes\tof them with no test or test build beside\twhole run\n')
    for r in rows: o.write('\t'.join(map(str, r)) + '\n')
print(f'{len(per)} runs, {sum(x[2] for x in per):.0f} min; built a tool: {sum(x[0] > 0 for x in per)}; tool minutes {sum(x[0] for x in per):.0f}, with nothing beside {sum(x[1] for x in per):.0f}')
b = sorted(x[1] for x in per if x[0] > 0)
if b: print('a building run stood', round(b[len(b) // 2], 2), 'min median,', round(b[int(.9 * len(b))], 2), 'p90,', round(b[-1], 2), 'max')
for p in OWN:
    for k in ('its own crate', 'a crate it builds on', 'none of its crates'):
        print(p, k, 'runs', N[p, k, True] + N[p, k, False], 'built', N[p, k, True], 'min', round(M[p, k], 1), 'alone', round(S[p, k], 1), sep='\t')
