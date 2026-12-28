# S2552: would a list made from a task's title, its rule's PROCESS lines and git log have named the code files its builder edited?
# usage: trial.py <repo> <since> <until> <how many tasks> <dir for a json a task>; every read is made at the parent of the task's own commit.
import subprocess, sys, re, math, collections as C, json
repo, since, until, n, out = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
def git(*a):
    return subprocess.run(['git', '-C', repo, *a], capture_output=True, text=True, errors='replace').stdout
CODE = re.compile(r'\.(rs|mk|sh|toml)$|^Makefile$')
WORD = re.compile(r"[a-z][a-z0-9]{3,}")
STOP = set('that this with from have been only into when what which where every each their there than then them they more most make made making task tasks builder builders before after over under none first file files'.split())
def words(s): return {re.sub(r's$', '', w) for w in WORD.findall(s.lower().replace('_', ' ').replace('-', ' '))} - STOP
log = git('log', '--no-merges', '--format=%x01%H%x02%cI%x02%s', '--name-status', '--since=2026-12-14', '--until=' + until)
commits = []
for rec in log.split('\x01')[1:]:
    head, _, body = rec.partition('\n'); h, t, s = head.split('\x02')
    commits.append((h, t, s, [l.split('\t') for l in body.splitlines() if '\t' in l]))
pool, seen = [], set()
for i, (h, t, s, fs) in enumerate(commits):
    m = re.match(r'(S\d+):', s)
    ed = [f[1] for f in fs if f[0] == 'M' and CODE.search(f[1])]
    if m and t >= since and ed and any(f.endswith('.rs') for f in ed) and m[1] not in seen:
        seen.add(m[1]); pool.append((i, m[1], h, ed))
step = len(pool) / n; draw = [pool[int(k * step)] for k in range(n)]
print(f'pool {len(pool)} tasks, drew {len(draw)}')
tot = C.Counter()
for i, task, h, ed in draw:
    par = h + '^'
    txt = git('show', f'{par}:specs/open/standalone-tasks/{task}.md') or git('show', f'{h}:specs/open/standalone-tasks/{task}.md') or git('show', f'{h}:specs/closed/standalone-tasks/{task}.md')
    title = (re.search(r'^title: (.*)$', txt, re.M) or [0, ''])[1]; rule = (re.search(r'^rule: (.*)$', txt, re.M) or [0, ''])[1]
    tree = [f for f in git('ls-tree', '-r', '--name-only', par).splitlines() if CODE.search(f)]
    tset = set(tree); src = C.defaultdict(dict)
    # the title: a path or file it names, a make target's recipe and the module of that name, its words in a file's own name
    tl = title.lower()
    for f in tree:
        stem = f.rsplit('/', 1)[-1].rsplit('.', 1)[0].lower()
        full = stem.replace('_', '-').replace('-hooks', '')
        if f in title or f.rsplit('/', 1)[-1] in title: src['title'][f] = 6
        elif len(full) > 5 and '-' in full and re.search(r'(?<![\w-])' + re.escape(full) + r'(?![\w-])', tl): src['title'][f] = 5
        else:
            w = words(stem); c = len(w & words(title))
            if c >= 2 and c >= len(w) - 1: src['title'][f] = 3
    # the rule's PROCESS lines
    for ident, r in re.findall(r'([A-Z][A-Z_]{5,})(?:\.([a-z_]+))?', rule):
        hit = [l.split(':', 1)[1] for l in git('grep', '-lE', rf'PROCESS:.*{ident}\.{r}' if r else rf'PROCESS:.*{ident}', par, '--', 'rust', 'scripts', '.claude').splitlines()]
        hit = [f for f in hit if CODE.search(f)]
        for f in hit: src['rule'][f] = 4 / max(1, len(hit) / 4)
    # git log: commits of the tasks the title names, and those whose subjects share its rare words
    prior = commits[i + 1:]; df = C.Counter(w for c in prior for w in words(c[2])); N = len(prior)
    named = set(re.findall(r'\bS\d{2,}\b', title)) - {task}; tw = words(title); near = []
    for c in prior:
        cw = words(c[2]); sc = sum(math.log(N / df[w]) for w in tw & cw) / math.sqrt(len(cw) + 5)
        m = re.match(r'(S\d+):', c[2])
        if m and m[1] in named: sc += 20
        near.append((sc, c))
    near.sort(key=lambda x: -x[0])
    for sc, c in near[:6]:
        fs = [f[1] for f in c[3] if f[0] in 'MA' and f[1] in tset]
        for f in fs: src['log'][f] = src['log'].get(f, 0) + min(sc, 12) / (3 + len(fs))
    sco = C.Counter()
    for d in src.values():
        for f, v in d.items(): sco[f] += v
    top = [f for f, _ in sco.most_common(10)]
    E = set(ed); nt = {f for f in E if 'test' not in f}
    r = dict(edited=len(E), nontest=len(nt), all=len(E & set(sco)), listed=len(sco), at5=len(E & set(top[:5])), at10=len(E & set(top)), nt10=len(nt & set(top)), n10=len(top),
             first=int(bool(E & set(top[:5]))), whole=int(E <= set(top)), title=len(E & set(src['title'])), rule=len(E & set(src['rule'])), log=len(E & set(src['log'])),
             ntitle=len(src['title']), nrule=len(src['rule']), nlog=len(src['log']))
    tot.update(r); print(task, json.dumps(r))
    for f in sorted(E): print('   ', 'HIT ' if f in top else ('far ' if f in sco else 'miss'), f)
    json.dump(dict(task=task, edited=sorted(E), top=top), open(f'{out}/{task}.json', 'w'))
print(json.dumps(tot))
