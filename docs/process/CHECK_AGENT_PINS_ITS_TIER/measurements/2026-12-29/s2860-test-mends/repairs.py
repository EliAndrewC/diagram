# reads each repair's transcript and what its commit added over the ejected change
import json,glob,os,re,subprocess,collections as C
G='/diagram/.git/';S='2026-12-22T16'
def J(p):
    for l in open(p,errors='replace'):
        try:d=json.loads(l)
        except:continue
        if isinstance(d,dict):yield d
git=lambda *a:subprocess.run(['git',*a],capture_output=True,text=True,errors='replace',cwd='/diagram/.worktrees/coordinator').stdout
def lines_of(c):
    f=None;o=C.defaultdict(C.Counter)
    for l in git('show','--format=','-U0','--no-renames',c).split('\n'):
        if l.startswith('diff --git'):f=l.split(' b/')[-1]
        elif l[:1] in '+-' and l[:3] not in('+++','---') and l[1:].strip():o[f][l]+=1
    return o
def kind(f):
    if not f.endswith('.rs') and not f.endswith('.sh'):return 'paper'
    return 'test' if '/tests' in f or f.endswith('tests.rs') or 'fixture' in f else 'code'
reps={d['repair']:d for d in J(G+'l7r-lane/repairs.jsonl')}
done={d['repair_of']:d for d in J(G+'builder-pool.log') if d.get('repair_of') and d.get('event')in('done','moot')}
runs=C.defaultdict(list)
for d in J(G+'l7r-lane/lane.jsonl'):
    if d.get('utc','')<S or d.get('event')!='move' or d.get('move') not in('run-dispatch','dispatch'):continue
    r=d.get('repair') or (re.findall(r'\(repair (r\d+)',str(d.get('task')))or[None])[0]
    if r:runs[r].append((d['utc'],os.path.basename(d.get('builder') or d.get('tree') or '')))
# transcripts opening on a BUILDER-BRIEF that names a REPAIR
P=C.defaultdict(float);nT=C.Counter()
for p in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-b*/*.jsonl'):
    if os.path.getmtime(p)<1798000000-0 and False:continue
    with open(p,errors='replace') as f:
        head=f.read(12000)
    m=re.search(r'REPAIR (r\d+) \(batch',head)
    if not m or m[1] not in runs:continue
    seen={}
    for d in J(p):
        u=(d.get('message')or{}).get('usage') if isinstance(d.get('message'),dict) else None
        if u:seen[d['message'].get('id')]=u
    nT[m[1]]+=1
    P[m[1]]+=sum(u.get('input_tokens',0)+2*u.get('cache_creation_input_tokens',0)+.05*u.get('cache_read_input_tokens',0)+5*u.get('output_tokens',0) for u in seen.values())
T=C.Counter();N=C.Counter()
for r in runs:
    d=done.get(r,{});c=d.get('commit') or '';x=reps[r]
    g='none' if not c or d.get('event')=='moot' else ''
    K={}
    if not g:
        a=lines_of(c);b=C.defaultdict(C.Counter)
        if x['why']=='red':
            for e in x['ejected']:
                for f,v in lines_of(e).items():b[f]+=v
        for f in set(a)|set(b):
            dl=sum(((a[f]-b[f])+(b[f]-a[f])).values())
            if dl and not f.startswith('specs/') and not f.endswith('refs.json'):K[f]=dl
        g='code' if any(kind(f)=='code' for f in K) else 'test/paper'
    T[g]+=P[r];N[g]+=1
    print(r,x['why'],g,d.get('event'),f'{P[r]/1e3:.0f}k',nT[r],' | '.join(f"{'/'.join(f.split('/')[-3:])}:{n}" for f,n in sorted(K.items(),key=lambda z:(kind(z[0])!='code',-z[1]))[:4]), '<<',str(x['units'])[:80])
print(N,{k:round(v/1e6,2)for k,v in T.items()})
