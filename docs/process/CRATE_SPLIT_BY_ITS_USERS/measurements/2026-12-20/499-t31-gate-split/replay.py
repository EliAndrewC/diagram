# 499 T31: the day's l7r-gate asks replayed over a split of l7r-gate into one program per area
import json, os, re, subprocess, sys, datetime as dt, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import graph as G
REPO = '/diagram/.worktrees/light1'
H = os.path.expanduser('~')
def ts(s): return dt.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def git(*a, tree=REPO): return subprocess.run(['git', '-C', tree, *a], capture_output=True, text=True).stdout
DAY0 = ts('2026-12-20T12:16:00Z')
asks = []
for l in open(f'{H}/.cache/l7r-tools/store/asks.log'):
    t, tree, b, key, out = l.rstrip('\n').split('\t')
    if b == 'l7r-gate': asks.append(dict(t=ts(t), iso=t, tree=tree.split('/')[-1], key=key, out=out))
holds = []
for l in open(f'{H}/.cache/l7r-build-slots/holds.jsonl'):
    if '"tool-build"' not in l or '"l7r-gate"' not in l: continue
    d = json.loads(l)
    if ts(d['t0']) >= DAY0 - 3600: holds.append(dict(t=ts(d['t0']), tree=d['clone'].split('/')[-1], make=d.get('make', '')))
# the src builds' commits, from build.log
srcb = []
for l in open(f'{H}/.cache/l7r-tools/build.log', errors='replace'):
    m = re.match(r"l7r-tools: building (\w+)'s ([0-9a-f]+) from \S+ \((\S+)\)", l)
    if m and ts(m.group(3)) >= DAY0 - 7200: srcb.append(dict(t=ts(m.group(3)), sha=m.group(2), br=m.group(1)))
# builder trees' task windows from their reflogs
windows = []
for t in [f'b{i}' for i in range(1, 10)]:
    p = f'/diagram/.worktrees/{t}'
    if not os.path.isdir(p): continue
    for l in git('reflog', '--date=iso-strict', 'HEAD', tree=p).splitlines():
        m = re.search(r'\{([^}]+)\}: checkout: moving from \S+ to task/(\S+)', l)
        if m: windows.append(dict(tree=t, t=ts(m.group(1)), task=m.group(2)))
windows.sort(key=lambda w: w['t'])
subjects = git('log', '--since=2026-12-19T12:00Z', '--no-merges', '--format=%H\t%s', 'develop', 'staging').splitlines()
def task_files(task):
    m = re.match(r'(\d+)-T(\d+)$', task)
    pat = re.compile(rf'^{m.group(1)} T0*{m.group(2)}\b') if m else re.compile(rf'\b{re.escape(task)}\b')
    fs = set()
    for s in subjects:
        h, subj = s.split('\t', 1)
        if pat.search(subj): fs |= set(git('diff-tree', '--no-commit-id', '--name-only', '-r', h).split())
    return fs, bool(fs)
def keyed(f):
    parts = f.split('/')
    return not (any(p in ('tests', 'guide') for p in parts[:-1]) or parts[-1] in ('tests.rs',) or parts[-1].endswith('_tests.rs') or f.endswith('.md'))
gr, names = G.graph(REPO)
crates = sorted(gr, key=len, reverse=True)
ALL = set(gr)
def changed_crates(files):
    out = set()
    for f in files:
        if not keyed(f): continue
        if f in ('rust/Cargo.toml', 'rust/Cargo.lock', '.cargo/config.toml') or f.startswith('rust-toolchain'): return set(ALL)
        for c in crates:
            if f.startswith(c + '/'): out.add(c); break
    return out
gj = json.load(open(os.path.dirname(os.path.abspath(__file__)) + '/graph.json'))
lines = gj['lines']; gate = set(gj['gate_closure']); TOT = sum(lines.values())
A = gj['areas']
lane_extra = [d for d in A['lane']]
ROOTS_CUT = {a: list(ds) for a, ds in A.items()}
ROOTS_CUT['rest'] = A['rest'] + A['checks']
ROOTS_WIRED = dict(ROOTS_CUT)
ROOTS_WIRED['task'] = A['task'] + lane_extra   # task_verb reaches lane_dispatch and lane (rust/gate/src/lib.rs:134-146)
ROOTS_WIRED['land'] = A['land'] + lane_extra   # land_or_hand_in reaches lane::lane::land_held (lib.rs:155-161)
def closures(roots): return {a: G.closure(gr, r) for a, r in roots.items()}
CL = {'cut': closures(ROOTS_CUT), 'wired': closures(ROOTS_WIRED)}
MAKE = {'builder-checks': {'checks'}, 'builder-done': {'land'}, 'decide': {'rest'}, 'plan-delta': {'rest'},
        'plan-section': {'rest'}, 'plan-verdict': {'rest'}, 'claims-owed': {'rest'}, 'process-refs': {'checks'}, 'wait-reply': {'reviews'},
        'guard-log': {'measure'}, 'task-time': {'measure'}, 'done': {'rest', 'checks', 'measure'}, 'land': {'land', 'task', 'rest'},
        'file-staged': {'land'}, 'builder-brief': {'task'}}
AREAS = set(A)
def rebuilt(changed, within):
    # crates of `within` changed or built on a changed one
    out = set()
    for c in within:
        if G.closure(gr, [c]) & changed: out.add(c)
    return out
def L(s): return sum(lines.get(c, 0) for c in s)
LINK = 6.0  # the l7r-gate binary's link, 2026-12-16 clean build (docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/rust-compile-time/results.md)
rows = []
for a in asks:
    if a['t'] < DAY0: continue
    h = [x for x in holds if x['tree'] == a['tree'] and x['t'] <= a['t'] + 1 and a['t'] - x['t'] < 1800]
    h = h[-1] if h else None
    r = dict(a, make=h['make'] if h else None, secs=round(a['t'] - h['t'], 1) if h and a['out'] in ('built', 'failed', 'unkept') else None)
    # what differed
    files, known = set(), False
    if a['tree'] == 'src' and a['out'] == 'built':
        prev = [s for s in srcb if s['t'] <= a['t']]
        if len(prev) >= 2:
            cur = prev[-1]; best = None
            for ref in prev[:-1]:
                fs = set(git('diff', '--name-only', ref['sha'], cur['sha']).split())
                cost = L(rebuilt(changed_crates(fs) & gate, gate))
                if best is None or cost < best[0]: best = (cost, ref, fs)
            files = best[2]; known = True
            r['commit'] = cur['sha']; r['ref'] = best[1]['sha']
            r['secs'] = round(a['t'] - cur['t'], 1)
    elif a['tree'].startswith('b'):
        w = [x for x in windows if x['tree'] == a['tree'] and x['t'] <= a['t']]
        if w:
            r['task'] = w[-1]['task']; files, known = task_files(w[-1]['task'])
    ch = changed_crates(files) if known else set(ALL)
    if known and not (ch & gate) and a['out'] in ('built', 'failed'):
        known = False; r['why_unknown'] = 'no gate crate in the diff: the base not kept, or edits the hand-in dropped'
    elif not known: r['why_unknown'] = 'no task or commit found for the tree at that time'
    r['known'] = known
    if not known: ch = set(ALL)
    r['changed'] = sorted(c for c in ch if c in gate) if known else None
    need = MAKE.get(r['make'] or '', AREAS)
    r['need'] = sorted(need)
    for v, cl in CL.items():
        build = sorted(p for p in need if cl[p] & ch)
        r[v + '_build'] = build
        if r['secs'] is not None:
            comp = max(r['secs'] - LINK, 0)
            full = L(rebuilt(ch & gate, gate))
            union = set().union(*[cl[p] for p in build]) if build else set()
            part = L(rebuilt(ch & union, union))
            after = (comp * part / full if full else (comp if build else 0)) + sum(LINK * L(cl[p]) / TOT for p in build)
            r[v + '_secs_after'] = round(after, 1) if known else r['secs']
    rows.append(r)
json.dump(rows, open(os.path.dirname(os.path.abspath(__file__)) + '/rows.json', 'w'), indent=1)
print(len(rows), 'l7r-gate asks from', min(r['iso'] for r in rows), 'to', max(r['iso'] for r in rows))
