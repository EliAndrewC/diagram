# The pre-build signals of each wide-slot hold (489 T56 part 3): what a build could know before it starts, beside the seconds it
# then held its slot. Run in a directory holding `hp.pkl` (earlier/main.py's output); writes `signals.json` there.
import pickle, json, glob, re, collections, bisect, datetime as D, subprocess, sys, os
R = sys.argv[1]  # the repository tree the workspace graph is read from
def T(s): return D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
W0, W1 = T('2026-12-17T21:00:00Z'), T('2026-12-18T15:05:00Z')
holds, _ = pickle.load(open('hp.pkl', 'rb'))
# the workspace graph: crate dir -> the crate dirs it builds from
dirs = ['rust/guard', 'rust/guard/shared', 'rust/gate'] + [os.path.relpath(p, R) for p in glob.glob(R + '/rust/*') + glob.glob(R + '/rust/*/crates/*') if os.path.exists(p + '/Cargo.toml')]
dirs = sorted(set(d for d in dirs if os.path.exists(f'{R}/{d}/Cargo.toml')))
dep = {}; lines = {}
for d in dirs:
    t = open(f'{R}/{d}/Cargo.toml').read()
    dep[d] = {os.path.normpath(os.path.join(d, p)) for p in re.findall(r'path = "([^"]*)"', t) if not p.endswith('.rs')} - {d}
    dep[d] &= set(dirs)
    sub = [x for x in dirs if x != d and x.startswith(d + '/')]; n = 0
    for f in glob.glob(f'{R}/{d}/**/*.rs', recursive=True):
        rel = os.path.relpath(f, R)
        if any(rel.startswith(s + '/') for s in sub): continue
        n += sum(1 for _ in open(f, errors='replace'))
    lines[d] = n
def closure(cs):
    out, st = set(), [c for c in cs if c in dep]
    while st:
        c = st.pop()
        if c not in out: out.add(c); st += dep[c]
    return out
up = {d: {x for x in dirs if d in closure([x])} for d in dirs}  # fan-in: every crate that builds from d, itself among them
def crate(path):
    best = [d for d in dirs if path.startswith(d + '/')]
    return max(best, key=len) if best else None
# edits by tree, read from the builders' transcripts (approximate for a Bash edit: the .rs paths a writing command names)
WR = re.compile(r'sed -i|cat\s*>|<<|python|perl -|\btee\b|git (checkout|apply)|\bmv\b|\bcp\b')
ed = collections.defaultdict(list)
fs = [(f, re.search(r'worktrees-(b\d+)/', f).group(1)) for f in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-b[0-9]/*.jsonl')]
fs += [(f, None) for f in glob.glob('/home/agent/.claude/projects/-diagram/*/subagents/agent-*.jsonl')]
for f, tr in fs:
    if not os.path.exists(f) or os.path.getmtime(f) < W0 - 86400: continue
    for l in open(f):
        if '"tool_use"' not in l or 'rs' not in l: continue
        try: d = json.loads(l)
        except ValueError: continue
        if d.get('type') != 'assistant' or not d.get('timestamp'): continue
        for x in d['message'].get('content', []):
            if not isinstance(x, dict) or x.get('type') != 'tool_use': continue
            i = x['input']; t = T(d['timestamp'])
            p = i.get('file_path') or ''; c = i.get('command') or ''
            m = re.search(r'worktrees/(b\d+)', p + ' ' + c); tree = m.group(1) if m else tr
            if not tree: continue
            if x['name'] in ('Edit', 'Write') and p.endswith('.rs') and 'rust/' in p:
                n = (i.get('new_string') or i.get('content') or '').count('\n') + 1
                ed[tree].append((t, p[p.index('rust/'):], n))
            elif c and WR.search(c):
                ps = set(re.findall(r'rust/[\w/.-]+\.rs', c))
                base = next((w[w.index('rust/'):] for w in re.findall(r'\bcd ([^\s;&|]+)', c) if 'rust/' in w), None)
                if base: ps |= {base.rstrip('/') + '/' + q for q in re.findall(r'(?<![\w/])(src/[\w/.-]+\.rs)', c)}
                for q in ps: ed[tree].append((t, q, max(1, c.count('\n') // max(1, len(ps)))))
# a tree's HEAD moves (a hand-out, the lane's carry, the tier's snapshot): the .rs files that differ between the two commits
def git(*a): return subprocess.run(['git', '-C', R, *a], capture_output=True, text=True).stdout
import concurrent.futures as cf
mv = []
for f in glob.glob('/diagram/.git/worktrees/*/logs/HEAD'):
    tr = f.split('/')[-3]
    for l in open(f, errors='replace'):
        m = re.match(r'([0-9a-f]{40}) ([0-9a-f]{40}) .*> (\d+) ', l)
        if m and m.group(1) != m.group(2) and set(m.group(1)) != {'0'} and W0 - 6 * 3600 <= int(m.group(3)) < W1: mv.append((int(m.group(3)), tr, m.group(1), m.group(2)))
pairs = sorted({(x[2], x[3]) for x in mv})
with cf.ThreadPoolExecutor(4) as ex: diffs = dict(zip(pairs, ex.map(lambda q: git('diff', '--numstat', '--no-renames', *q, '--', 'rust'), pairs)))
for t, tr, o, w in mv:
    for q in diffs[o, w].split('\n'):
        x = q.split('\t')
        if len(x) == 3 and x[2].endswith('.rs'): ed[tr].append((t, x[2], int(x[0]) if x[0].isdigit() else 1))
SEEN = {f.split('/')[-3] for f in glob.glob('/diagram/.git/worktrees/*/logs/HEAD')}
for v in ed.values(): v.sort()
print('edits read', sum(map(len, ed.values())), flush=True)
when = {k: [x[0] for x in v] for k, v in ed.items()}
print('HEAD moves', len(mv), 'rust files changed by each, median and most:', sorted(len(v.split('\n')) - 1 for v in diffs.values())[len(diffs) // 2::len(diffs) // 2])
prev = {}; hist = collections.defaultdict(list); out = []
for h in sorted(holds, key=lambda h: h['a']):
    if not h.get('e'): continue
    tr = h['clone'].split('/')[-1]; cs = h.get('crates') or ([h['name']] if h.get('name') else [])
    named = [c for c in cs if c in dep] or (['rust/gate'] if h['step'] == 'tool-build' else [])
    key = (h['step'], tuple(cs) if h['step'] != 'tool-build' else h.get('name')); k2 = (tr,) + key
    p0 = prev.get(k2); cold = p0 is None; prev[k2] = h['a']
    old = sorted(hist[key]); hist_med = old[len(old) // 2] if old else None
    lastd = hist.get(('last',) + k2); hist[('last',) + k2] = [h['d']]
    if h['a'] >= W0 and h['slot'] in ('wide', 'overflow', 'room') and h['a'] < W1:
        btree = re.fullmatch(r'b\d+', tr) is not None
        e = ed[tr]; since = p0 if p0 else h['a'] - 6 * 3600
        s = e[bisect.bisect_left(when.get(tr, []), since):bisect.bisect_left(when.get(tr, []), h['a'])] if tr in SEEN else []
        clo = closure(named); dirty = {crate(q) for _, q, _ in s} - {None}
        hit = dirty & clo; redo = clo if cold else {c for c in clo if any(c in up[x] for x in hit)}
        out.append(dict(a=h['a'], d=h['d'], step=h['step'], slot=h['slot'], make=h.get('make', ''), tree=tr, btree=btree, seen=tr in SEEN, key=str(key),
            crates_named=len(cs), closure=len(clo), dirty_crates=len(dirty), dirty_in_closure=len(hit), files_changed=len({q for _, q, _ in s}),
            lines_changed=sum(n for _, _, n in s), fan_in=len(set().union(*[up[x] for x in dirty])) if dirty else 0,
            rebuild_crates=len(redo), rebuild_lines=sum(lines[c] for c in redo), cold=int(cold), since_last_s=min(h['a'] - p0, 86400) if p0 else 86400,
            history_median=hist_med, last_here=lastd[0] if lastd else None, compiled=(h['p'] or {}).get('compiled')))
    hist[key].append(h['d'])
json.dump(out, open('signals.json', 'w'))
print('holds', len(out), 'in builder trees', sum(o['btree'] for o in out), 'edits by tree', {k: len(v) for k, v in sorted(ed.items())})
