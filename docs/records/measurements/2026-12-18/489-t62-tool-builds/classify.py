"""Classify each tool build of a builder tree: was the tree's committed base a kept develop build's sources, and had the builder edited them?"""
import pickle,collections,re,subprocess,glob,json,os,bisect,datetime as D,statistics as st
R='/diagram/.git'
out,S=pickle.load(open('/home/agent/.claude/jobs/dee7e504/tmp/bc/a1.pkl','rb'))
tb=sorted([p for p in out if p['step']=='tool-build'],key=lambda p:p['a'])
def T(s): return D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
COMMON=['rust/guard','rust/Cargo.toml','rust/Cargo.lock','.cargo/config.toml']
SRC={'l7r-gate':['rust/gate']+COMMON,'l7r-guard':COMMON,
 'l7r-rust':['rust/gate/crates/core','rust/gate/crates/tree','rust/gate/crates/rustc']+COMMON}
def git(*a): return subprocess.run(['git','--git-dir',R,*a],capture_output=True,text=True)
# HEAD by reflog
ref={}
for b in range(1,10):
    rows=[]
    for l in open(f'{R}/worktrees/b{b}/logs/HEAD'):
        m=re.match(r'\S+ (\w+) .*> (\d+) \S+\t(.*)',l)
        if m: rows.append((int(m[2]),m[1],m[3]))
    ref[f'/diagram/.worktrees/b{b}']=rows
def head(c,t):
    rows=ref[c];i=bisect.bisect_right([r[0] for r in rows],t)-1
    return rows[i] if i>=0 else None
# shared builds: a "building" line, then its done line; the end is the matching l7r-tools phase
ph=[]
for f in glob.glob(R+'/l7r-events/*.jsonl'):
    for l in open(f):
        if '"l7r-tools"' in l and '"tool-build"' in l and '"ev":"Phase"' in l[:20]:
            p=json.loads(l); ph.append((T(p['t0']),T(p['t1']),p['code']))
ph=sorted(set(ph))
good=[];cur=None
for l in open(os.path.expanduser('~/.cache/l7r-tools/build.log')):
    m=re.search(r"building develop's (\w+) .*\((\S+Z)\)",l)
    if m: cur=(m[1],T(m[2]));continue
    if "is the tools' build" in l and cur:
        e=[x for x in ph if x[0]>=cur[1]-1 and x[2]==0]
        good.append((e[0][1]+1 if e else cur[1]+60,cur[0],cur[1]))
print('shared builds logged',len(good),'first',D.datetime.utcfromtimestamp(good[0][0]),'in window',sum(1 for g in good if g[0]>=tb[0]['a']))
full={g[1]:git('rev-parse',g[1]).stdout.strip() for g in good}
cache={}
def key(sha,name):
    k=(sha,name)
    if k not in cache:
        r=[git('rev-parse',f'{sha}:{p}').stdout.strip() for p in SRC[name]]
        cache[k]=tuple(r)
    return cache[k]
devlog=[]
for l in open(R+'/logs/refs/heads/develop'):
    m=re.match(r'\S+ (\w+) .*> (\d+) ',l)
    if m: devlog.append((int(m[2]),m[1]))
sid={s['sid']:s for s in S}
P=r"(?:/diagram/\.worktrees/b\d/)?(rust/[\w./-]+|\.cargo/config\.toml)"
def writes(c):
    e=set(re.findall(r">>?\s*\"?"+P,c))
    for seg in re.findall(r"(?:sed\s+-i|perl\s+-\w*i)[^\n]*",c): e.update(re.findall(P,seg))
    if "python3" in c and re.search(r"write_text|\.write\(|open\([^)]*['\"]w",c): e.update(re.findall(P,c))
    if re.search(r"\bgit (rm|mv|apply|checkout)\b",c): e.update(re.findall(P,c))
    return {f for f in e if re.search(r"\.(rs|toml|md|tsv|json|lock)$",f)}
def task(s):
    m=re.match(r"BUILDER-BRIEF (\S+ \S+)",s['first']); return m[1] if m else s['sid']
EV=collections.defaultdict(list)
for s in S:
    for x in s['ev']:
        i=x['inp'];f=set()
        if x['name'] in('Edit','Write'): f=set(re.findall(r"/diagram/\.worktrees/b\d/(rust/.*|\.cargo/config\.toml)$",i.get('file_path','')))
        elif x['name']=='Bash': f=writes(i.get('command',''))
        if f: EV[(task(s))].append((x['t'],f))
def edits(s,t,tree,since):
    e=set()
    for tt,f in EV[task(s)]:
        if since<=tt<=t: e|=f
    return e
def insrc(f,name): return any(f==p or f.startswith(p+'/') for p in SRC[name])
# a pre-warm at a handout carries the session that started the lane's runner, not the tree's builder: where the line's session was
# launched in another tree, the build is the builder's whose session in this tree starts next, else the one running there
def owner(p):
    s=sid.get(p['sess'])
    if s and (s['sub'] or (s['cwd'] or '')==p['clone']): return s
    here=[x for x in S if not x['sub'] and (x['cwd'] or '')==p['clone']]
    n=[x for x in here if -5<=x['t0']-p['a']<=600] or [x for x in here if x['t0']<=p['a']<=x['t1']]
    n=min(n,key=lambda x:abs(x['t0']-p['a'])) if n else None
    moved.append((p['clone'][-2:],p.get('make'),task(s) if s else None,task(n) if n else None,round(n['t0']-p['a']) if n else None))
    return n
moved=[]
rows=[]
for p in tb:
    n=p['name'];s=owner(p);h=head(p['clone'],p['a'])
    r=dict(name=n,make=p.get('make') or '(none)',tree=p['clone'][-2:],t=p['a'],own=p['own'],code=p['code'],sess=p['sess'],task=task(s) if s else None,head=h[1] if h else None)
    if n not in SRC: r['base']='variant';r['ed']=[];rows.append(r);continue
    hk=key(h[1],n)
    have=[g for g in good if g[0]<=p['a']][-8:]
    r['base']='kept' if any(key(full[g[1]],n)==hk for g in have) else None
    if not r['base']:
        if any(key(full[g[1]],n)==hk for g in good if g[0]<=p['a']): r['base']='evicted'
        elif any(key(full[g[1]],n)==hk for g in good if g[0]>p['a']): r['base']='later'
        else: r['base']='never'
    d=[x for x in devlog if x[0]<=p['a']]
    r['dev_has']=bool(d) and key(d[-1][1],n)==hk
    r['ed']=sorted(f for f in edits(s,p['a'],p['clone'],0) if insrc(f,n)) if s else []
    r['test_only']=bool(r['ed']) and all('test' in f for f in r['ed'])
    r['task']=task(s) if s else None
    rows.append(r)
json.dump(rows,open(os.path.dirname(os.path.abspath(__file__))+'/489-t62-rows.json','w'),indent=0)
def tab(k,rs=rows):
    d=collections.defaultdict(list)
    for r in rs:d[k(r)].append(r['own'])
    for a,v in sorted(d.items(),key=lambda x:-sum(x[1])):print('  ',a,len(v),round(sum(v)),round(st.median(v),1))
print('re-attributed',moved)
print('base, edited');tab(lambda r:(r['base'],bool(r['ed'])))
print('name, base, edited');tab(lambda r:(r['name'],r['base'],bool(r['ed'])))
if 0:tab(lambda r:(r['make'],r['base'],bool(r['ed'])))

# the command's crate closure, by the launcher's own map
def closure(*roots):
    import tomllib
    T0='/diagram/.worktrees/b6/';q=list(roots);seen=set()
    while q:
        c=os.path.normpath(q.pop())
        if c in seen: continue
        seen.add(c);m=tomllib.load(open(T0+c+'/Cargo.toml','rb'))
        for sec in('dependencies','build-dependencies'):
            for v in m.get(sec,{}).values():
                if isinstance(v,dict) and 'path' in v: q.append(c+'/'+v['path'])
    return seen
G='rust/gate/crates/'
CMD={'decide':('plan','checks'),'plan-delta':('plan','checks'),'plan-verdict':('plan','checks'),'procedure-apply':('plan','checks'),'procedure-take':('plan','checks'),
 'tiers':('lane',),'process-refs':('checks',),'comment-form-fix':('checks',),'help':('measure',),'task-time':('measure',),'task-withdraw':('task',),'builder-brief':('task',),'claims-triage':('claims',),'wait-reply':('reviews',)}
CL={k:closure(*[G+c for c in v]) for k,v in CMD.items()}
RC=closure(G+'rustc')
print({k:len(v) for k,v in CL.items()},'l7r-rust',sorted(RC))
def crate(f):
    d=os.path.dirname(f)
    while d and d!='rust' and not os.path.exists('/diagram/.worktrees/b6/'+d+'/Cargo.toml'): d=os.path.dirname(d)
    return d
for r in rows:
    c=CL.get(r['make']) if r['name']=='l7r-gate' else RC if r['name']=='l7r-rust' else None
    r['crates']=sorted({crate(f) for f in r['ed']})
    src=[f for f in r['ed'] if f.endswith(('.rs','.toml','.lock')) and not re.search(r'(^|/)tests?(/|\.rs|_)|_tests?\.rs',f)]
    r['src']=src
    r['hit']=None if c is None else any(crate(f) in c or f.count('/')<2 for f in src)
def why(r):
    if r['base']=='variant': return '5 engine variant'
    if not r['ed']: return '1 no tool edit, base '+r['base']
    if r['hit'] is False: return '2 edited, outside the command closure (or tests/docs only)'
    if r['hit'] is None: return '4 edited, command not mapped / guard'
    return '3 edited, inside the command closure'
print('WHY');tab(lambda r:(why(r),r['name']))
print('WHY x base');tab(lambda r:(why(r),r['base']))
print('make x why');tab(lambda r:(r['make'],r['name'],why(r)))
json.dump(rows,open(os.path.dirname(os.path.abspath(__file__))+'/489-t62-rows.json','w'),indent=0)

OWN={'decide':('plan','checks'),'plan-delta':('plan','checks'),'plan-verdict':('plan','checks'),'tiers':('lane',),'process-refs':('checks',),'help':('measure',),'task-time':('measure',),'claims-triage':('claims',),'task-withdraw':('task',),'wait-reply':('reviews',)}
def deep(r):
    if r['name']=='l7r-rust': own={G+'rustc'};c=RC
    elif r['make'] in OWN: own={G+x for x in OWN[r['make']]};c=CL[r['make']]
    else: return 'unmapped'
    h={crate(f) for f in r['src']}&c
    return 'own crate' if h&own else 'only a crate it builds on: '+','.join(sorted(x.replace('rust/gate/crates/','').replace('rust/','') for x in h))
print('INSIDE THE CLOSURE: own crate or a dependency');tab(lambda r:(r['name'],deep(r)),[r for r in rows if why(r)[0]=='3'])
print('  by make');tab(lambda r:(r['make'],r['name'],deep(r).split(':')[0]),[r for r in rows if why(r)[0]=='3'])
print('GUARD/UNMAPPED');tab(lambda r:(r['make'],r['name'],','.join(c.replace('rust/gate/crates/','') for c in r['crates'])),[r for r in rows if why(r)[0]=='4'])
print('size of build');tab(lambda r:'<1 s' if r['own']<1 else '1-30 s' if r['own']<30 else '30 s+')
f=lambda t:D.datetime.fromtimestamp(t,D.timezone.utc).strftime('%d %H:%M:%S')
print('NO EDIT')
for r in rows:
    if why(r)[0]=='1':
        hk=key(r['head'],r['name']);m=[(g[1],round(g[0]-r['t'])) for g in good if key(full[g[1]],r['name'])==hk]
        st=git('merge-base','--is-ancestor',r['head'],'refs/heads/develop').returncode==0
        near=min([g for g in good if g[0]>r['t']-20000],key=lambda g:sum(1 for a,b in zip(key(full[g[1]],r['name']),hk) if a!=b) if g[0]<=r['t'] else 99)
        files=git('diff','--name-only',full[[g for g in good if g[0]<=r['t']][-1][1]],r['head'],'--',*SRC[r['name']]).stdout.split()
        print(f(r['t']),r['tree'],(r['task'] or 'unattributed')[:12],r['make'],r['name'],round(r['own']),'head',r['head'][:8],'on develop now' if st else 'NOT on develop','match',m[:3],'files off newest good:',len(files),files[:2])
print('CHECK AGAINST COMMITS: task, tool source crates of its commits, crates my reading of the transcript gave')
logt=git('log','--all','--since=2026-12-17T18:00Z','--format=%H%x09%s').stdout.splitlines()
agree=collections.Counter()
for t in sorted({r['task'] for r in rows if r['task'] and re.match(r'\d+ T\d+$',r['task'])}):
    hs=[l.split('\t')[0] for l in logt if re.match(re.escape(t)+r'\b',l.split('\t')[1])]
    fs=set()
    for h in hs: fs|=set(git('show','--format=','--name-only','-m','--first-parent',h).stdout.split())
    cm={crate(f) for f in fs if f.startswith('rust/') and insrc(f,'l7r-gate')}
    mine=set().union(*[set(r['crates']) for r in rows if r['task']==t])
    sh=lambda x:','.join(sorted(c.replace('rust/gate/crates/','').replace('rust/','') for c in x))
    agree['same' if cm==mine else 'no commit' if not hs else 'mine extra' if mine>cm else 'mine short' if mine<cm else 'mixed']+=1
    print('  ',t,len(hs),'| commit:',sh(cm),'| extra:',sh(mine-cm),'| missing:',sh(cm-mine))
print(agree)
print('LEVERS')
raw=pickle.load(open('/home/agent/.claude/jobs/dee7e504/tmp/bc/ph.pkl','rb'))
sw=[p for p in raw if p['step']=='slot-wait']
print('slot-wait sample',{k:v for k,v in sw[0].items()} if sw else None)
used=set()
for r in rows:
    c='/diagram/.worktrees/'+r['tree']
    m=[(i,w) for i,w in enumerate(sw) if i not in used and w['clone']==c and abs(w['b']-r['t'])<=1.5 and w.get('name',r['name'])==r['name'] and (w.get('make') or '(none)')==r['make']]
    r['wait']=0
    if m: i,w=min(m,key=lambda x:abs(x[1]['b']-r['t']));used.add(i);r['wait']=w['b']-w['a']
def line(n,rs): print(f"  {n}: {len(rs)} builds, {sum(r['own'] for r in rs):.0f} s building, {sum(r['wait'] for r in rs):.0f} s slot wait before ({sum(1 for r in rs if r['wait']>0)} waited)")
line('all',rows)
for a,f2 in(('under 1 s',lambda r:r['own']<1),('1-30 s',lambda r:1<=r['own']<30),('30 s+',lambda r:r['own']>=30)): line(a,[r for r in rows if f2(r)])
for m in sorted({r['make'] for r in rows},key=lambda m:-sum(r['own']+r['wait'] for r in rows if r['make']==m)): line('make '+m,[r for r in rows if r['make']==m])
for k in '12345': line('cause '+k,[r for r in rows if why(r)[0]==k])
# repeat builds of one binary in one task
last={};first=[];again=[];noed=[]
for r in sorted(rows,key=lambda r:r['t']):
    k=(r['task'],r['tree'],r['name'])
    if k in last:
        n=[f for t,f in EV.get(r['task'],[]) if last[k]<t<=r['t'] and any(insrc(x,r['name']) for x in f)] if r['name'] in SRC else []
        (again if n else noed).append(r)
    else: first.append(r)
    last[k]=r['t']
line('first build of that binary in the task',first);line('a later one, sources edited since',again);line('a later one, no edit seen since',noed)
ov=[r for i,r in enumerate(rows) if any(q is not r and q['tree']==r['tree'] and q['name']==r['name'] and q['t']<r['t']<q['t']+q['own'] for q in rows)]
line('started inside another build of the same binary in the same tree',ov)
# L1: the closure rule (T72's, the switch home's) asked of a builder's tree: base closure equal to a build kept at that instant, and no edit in it
def ckey(sha,c):
    k=(sha,tuple(sorted(c)))
    if k not in cache: cache[k]=tuple(git('rev-parse',f'{sha}:{x}').stdout.strip() for x in list(k[1])+['rust/Cargo.lock'])
    return cache[k]
def ckept(r,c):
    h=ckey(r['head'],c); return any(ckey(full[g[1]],c)==h for g in [g for g in good if g[0]<=r['t']][-8:])
def own(r): return {G+'rustc',G+'core',G+'tree'} if r['name']=='l7r-rust' else {G+x for x in OWN[r['make']]} if r['make'] in OWN else None
L={'L1a whole closure untouched, a kept build matches it':[], 'L1b only a dependency edited, the own crate untouched, the base matches':[], 'L1b l7r-rust, the same':[], 'own crate edited (stays)':[], 'closure base in no kept build':[], 'not mapped':[]}
for r in rows:
    c=CL.get(r['make']) if r['name']=='l7r-gate' else RC if r['name']=='l7r-rust' else None
    if c is None or not r['head']: L['not mapped'].append(r);continue
    h={crate(f) for f in r['src']}&set(c)
    if h&own(r) if own(r) else False: L['own crate edited (stays)'].append(r)
    elif not ckept(r,c): L['closure base in no kept build'].append(r)
    elif not h: L['L1a whole closure untouched, a kept build matches it'].append(r)
    elif r['name']=='l7r-rust': L['L1b l7r-rust, the same'].append(r)
    else: L['L1b only a dependency edited, the own crate untouched, the base matches'].append(r)
for k,v in L.items(): line(k,v); [line('     '+m,[r for r in v if r['make']==m]) for m in sorted({r['make'] for r in v})]
lat=[r for r in rows if r['base']=='later'];line('base a develop commit whose shared build was not finished',lat)
lat=[r for r in lat if r in L['closure base in no kept build']];line('   of it, not taken by L1a',lat)
nob=[r for r in rows if r['own']<1];line('cargo found nothing to build',nob)
print('DISJOINT')
left=list(rows)
def take(n,f):
    global left
    t=[r for r in left if f(r)];left=[r for r in left if not f(r)]
    for r in t:r['lever']=n
    line(n,t);return t
ids=lambda k:{id(r) for r in L[k]}
a=ids('L1a whole closure untouched, a kept build matches it');b=ids('L1b only a dependency edited, the own crate untouched, the base matches');c2=ids('L1b l7r-rust, the same')
take('A nothing to compile',lambda r:r['own']<1)
take('B closure rule in a builder tree',lambda r:id(r) in a)
take('C base still building in the refresh, no own edit',lambda r:r['base']=='later' and not r['ed'])
take('D paperwork command, only a dependency edited',lambda r:id(r) in b)
take('E l7r-rust, only guard/shared edited',lambda r:id(r) in c2)
take('F l7r-guard built for its own messages/suites',lambda r:r['name']=='l7r-guard')
take('G hand-in (make builder-done)',lambda r:r['make']=='builder-done')
take('H own crate of the command edited',lambda r:id(r) in ids('own crate edited (stays)'))
take('I the rest',lambda r:True)
print([ (r['make'],r['name'],r['base'],round(r['own']),round(r['wait'])) for r in rows if r['lever'][0]=='I'])
# why cargo had nothing to do
last={};why0=collections.Counter()
for r in sorted(rows,key=lambda r:r['t']):
    k=(r['tree'],r['name']);t0=last.get(k,0);last[k]=r['t']
    if r['own']>=1: continue
    n=set()
    for t,f in EV.get(r['task'],[]):
        if t0<t<=r['t']: n|={x for x in f if r['name'] in SRC and insrc(x,r['name'])}
    kinds=set()
    for f in n:
        kinds.add('md' if f.endswith('.md') else 'test' if re.search(r'(^|/)tests?(/|\.rs|_)|_tests?\.rs',f) else 'guard outside shared' if r['name']=='l7r-rust' and f.startswith('rust/guard/') and not f.startswith('rust/guard/shared') else 'source')
    why0[(r['name'],'+'.join(sorted(kinds)) or 'no edit seen')]+=1
print(why0)
cols=['t','tree','task','make','name','own','wait','code','base','lever','crates']
with open(os.path.dirname(os.path.abspath(__file__))+'/489-t62-builds.tsv','w') as o:
    o.write('start_utc\ttree\ttask\tmake\tbinary\tbuild_s\tslot_wait_s\texit\tbase\tlever\ttool_crates_edited_so_far\n')
    for r in rows: o.write('\t'.join([D.datetime.fromtimestamp(r['t'],D.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ'),r['tree'],(r['task'] or '-')[:40],r['make'],r['name'],f"{r['own']:.1f}",f"{r['wait']:.1f}",str(r['code']),r['base'] or '-',r['lever'][0],','.join(r['crates']) or '-'])+'\n')
