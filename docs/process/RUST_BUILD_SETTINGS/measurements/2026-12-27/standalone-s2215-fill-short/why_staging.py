# Which case of WORK_COMPARED_WITH_DEVELOP.staging_start began each builder's tree at staging, replayed from the repository, and whether the
# task then changed a file the named hand-in had changed (S2215). From S2215 on the pool's log says the case itself, `staging-start` lines, `why`. python3 why_staging.py <common .git dir> <since> <until>   Reads only.
import bisect, collections, datetime, glob, json, re, subprocess, sys
G, SINCE, UNTIL = sys.argv[1:4]
git = lambda *a: subprocess.run(['git', '-C', G, *a], capture_output=True).stdout.decode(errors='replace')
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
A, B = ts(SINCE), ts(UNTIL)
tips = sorted((int(re.search(r'\{(\d+)', l)[1]), l.split()[0]) for l in git('reflog', 'show', '--format=%H %gd', '--date=unix', 'develop').splitlines())
at = [t for t, _ in tips]
files = lambda c: {f for f in git('show', '-m', '--first-parent', '--format=', '--name-only', c).splitlines() if f.startswith(('rust/', 'scripts/', 'tests/', 'Makefile', '.claude/'))}
def head(commit, feature, task):
    if feature == 'standalone':
        for d in ('open', 'archive', 'closed'):
            t = git('show', f'{commit}:specs/{d}/standalone-tasks/{task}.md')
            if t: return t.split('\n---')[0]
        return ''
    for p in git('ls-tree', '-r', '--name-only', commit, 'specs/open', 'specs').splitlines():
        if f'/{feature}-' in p and (p.endswith(f'/{task}.md') or p.endswith('/tasks.md')):
            t = git('show', f'{commit}:{p}')
            if p.endswith('/tasks.md'): t = '\n'.join(l for l in t.splitlines() if re.match(r'\s*- \[.\] ' + task + r'\b', l))
            else: t = t.split('\n---')[0]
            if t: return t
    return ''
done = collections.defaultdict(list)
for l in open(G + '/builder-pool.log', errors='replace'):
    if '"event":"done"' in l:
        d = json.loads(l); done[d['detail']].append(d.get('commit'))
rows = []
for p in glob.glob(G + '/worktrees/b[0-9]*/logs/HEAD'):
    for l in open(p, errors='replace'):
        a, _, m = l.rstrip('\n').partition('\t')
        if 'to task/' not in m: continue
        w = a.split(); t = int(w[-2]); name = m.split('to task/')[1]
        if not A <= t < B or m.startswith('checkout: moving from task/'): continue
        tip = tips[bisect.bisect(at, t + 5) - 1][1]
        if subprocess.run(['git', '-C', G, 'merge-base', '--is-ancestor', w[1], tip]).returncode: rows.append((t, p.split('/')[-3], name, w[1], tip))
C = collections.Counter()
for t, tree, name, start, tip in sorted(set(rows)):
    f, task = name.rsplit('-', 1) if '-' in name else ('?', name)
    line = head(start, f, task); log = [l.split('\t', 1) for l in git('log', '--no-merges', '--format=%H%x09%s', f'{tip}..{start}').splitlines()]
    by = {}
    for c, s in log:
        for i in re.findall(r'\b[ST]\d+\b', s.split(': ')[0]) if ': ' in s and len(s.split(': ')[0]) < 60 else []: by.setdefault(i, c)
    named = [i for i in re.findall(r'\b[ST]\d+\b', line) if i != task and i in by]
    shas = [w for w in re.findall(r'\b[0-9a-f]{7,40}\b', line) if any(c.startswith(w) for c, _ in log)]
    case = 'blocking' if re.search(r'\[blocking\]|^blocking: *yes', line, re.M) else 'names a commit' if shas else 'names a task' if named else 'its own earlier hand-in' if task in by else 'none the record shows' if line else 'no line found'
    need = ''
    if named and case == 'names a task':
        theirs = files(by[named[0]]); mine = set()
        for d, cs in done.items():
            if task in re.split(r'[ ,]+', d) and d.split()[0].split('-')[0] == f.split('-')[0]:
                for c in cs: mine |= files(c) if c else set()
        need = 'the named hand-in changed no code' if not theirs else 'the task changed one of its files' if theirs & mine else 'the task changed none of its files' if mine else 'the task handed in no code'
        where = [l[max(0, m.start() - 45):m.end() + 25] for l in line.splitlines() for m in [re.search(r'\b' + named[0] + r'\b', l)] if m][:1]
        print(datetime.datetime.fromtimestamp(t, datetime.timezone.utc).strftime('%d %H:%M'), tree, name, '|', named[0], '|', need, '|', *where)
    C[case, need] += 1
print('starts at staging', len(rows))
for k, v in C.most_common(): print(v, *k, sep=' | ')
