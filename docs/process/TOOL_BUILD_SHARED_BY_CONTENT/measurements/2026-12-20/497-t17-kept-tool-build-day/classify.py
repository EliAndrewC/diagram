# each l7r-rust build and each paperwork l7r-gate build of the window: the crates its task's commits changed, and whether the tree's HEAD
# then stood on develop (tools_beside's first ask) - 497 T17
import json, sys, re, subprocess, bisect, collections, os
R = '/diagram/.git'
def git(*a): return subprocess.run(['git','--git-dir',R,*a],capture_output=True,text=True).stdout
rows = json.load(open(sys.argv[1]))
PAPER = {'decide','plan-delta','plan-verdict','process-refs','task-time','task-withdraw','claims-triage'}
OWNP = {'decide':{'plan','checks'},'plan-delta':{'plan','checks'},'plan-verdict':{'plan','checks'},'process-refs':{'checks'},
        'task-time':{'measure','measure_time'},'task-withdraw':{'task'},'claims-triage':{'claims'}}
RUST_OWN = {'core','tree','rustc'}
logt = [l.split('\t',1) for l in git('log','--all','--since=2026-12-18T00:00Z','--format=%H\t%s').splitlines()]
cache = {}
def task_crates(feat, task):
    k=(feat,task)
    if k in cache: return cache[k]
    hs=[h for h,s in logt if re.match(re.escape(feat)+r' '+re.escape(task)+r'\b', s)]
    fs=set()
    for h in hs: fs |= set(git('show','--format=','--name-only','--first-parent',h).split())
    cr=set()
    for f in fs:
        m=re.match(r'rust/gate/crates/([^/]+)/(.*)',f)
        if m:
            if re.search(r'(^|/)tests?(/|\.rs$)|_tests?\.rs$|\.md$', m[2]): cr.add(m[1]+':test/doc')
            else: cr.add(m[1])
        elif f.startswith('rust/guard/'): cr.add('guard:'+f.split('/')[2])
        elif f.startswith('rust/gate/src/') or f=='rust/gate/Cargo.toml': cr.add('gate-dispatch')
        elif f in ('rust/Cargo.toml','rust/Cargo.lock','.cargo/config.toml'): cr.add('workspace')
        elif f.startswith('rust/'): cr.add('other:'+f.split('/')[1])
    cache[k]=(len(hs),cr); return cache[k]
ref={}
def head(tree,t):
    if tree not in ref:
        rs=[]
        p=f'{R}/worktrees/{tree}/logs/HEAD'
        if os.path.exists(p):
            for l in open(p, errors='replace'):
                m=re.match(r'\S+ (\w+) .*> (\d+) \S+\t',l)
                if m: rs.append((int(m[2]),m[1]))
        ref[tree]=rs
    rs=ref[tree]; i=bisect.bisect_right([r[0] for r in rs],t)-1
    return rs[i][1] if i>=0 else None
anc={}
def on_dev(h):
    if h is None: return None
    if h not in anc: anc[h]=subprocess.run(['git','--git-dir',R,'merge-base','--is-ancestor',h,'refs/heads/develop']).returncode==0
    return anc[h]
out=[]
for d in rows:
    if d['name']=='l7r-rust': own=RUST_OWN; kind='E'
    elif d['name']=='l7r-gate' and d.get('make') in PAPER: own=OWNP[d['make']]; kind='D'
    else: continue
    tree=d['clone'].rsplit('/',1)[1]; h=head(tree,d['a'])
    n,cr=task_crates(d['feat'],d.get('task',''))
    src={c for c in cr if ':test/doc' not in c}
    s=d['b']-d['a']
    if s<1: why='nothing to compile (<1 s)'
    elif on_dev(h) is False: why='tree off develop (HEAD not an ancestor)'
    elif n==0: why='task has no commit: edit unknown'
    elif src & (own|{'gate-dispatch','workspace'} if kind=='D' else own|{'workspace'}): why='own crate edited'
    elif src: why='only a crate it builds on edited'
    else: why='no tool source in the task commits'
    out.append(dict(kind=kind,why=why,t0=d['t0'],tree=tree,make=d.get('make') or '(none)',feat=d['feat'],task=d.get('task'),s=round(s,1),wait=round(d['wait'],1),code=d.get('code'),head=(h or '')[:10],ondev=on_dev(h),crates=sorted(cr)))
tab=collections.defaultdict(lambda:[0,0,0])
for r in out:
    t=tab[(r['kind'],r['why'])]; t[0]+=1; t[1]+=r['s']; t[2]+=r['wait']
for k in sorted(tab): print('%s  %-45s %4d builds %7.0f s %7.0f s wait'%(k[0],k[1],*tab[k]))
with open(sys.argv[2],'w') as f:
    f.write('\t'.join(['kind','why','t0','tree','make','feature','task','build_s','slot_wait_s','code','head','on_develop','task_crates'])+'\n')
    for r in out: f.write('\t'.join(str(r[k]) for k in ['kind','why','t0','tree','make','feat','task','s','wait','code','head','ondev'])+'\t'+','.join(r['crates'])+'\n')
