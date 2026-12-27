# For each test program compiled again at a text its tree had built: what kind of run asked it, how it had ended, what moved of its key's files.
# Run in a checkout, after again.py of docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-26/standalone-s1749-same-content/ wrote out.json here: python3 why.py. Reads only.
import json,datetime,glob,os,subprocess,tomllib,collections
ts=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
nz=lambda s:s.replace('-','_')
runs=[]
for l in open('/diagram/.git/l7r-lane/lane.jsonl',errors='replace'):
    if '"tier":"check"' not in l: continue
    try:r=json.loads(l)
    except ValueError: continue
    if r['utc']<'2026-12-26T17' or r['event'] not in('run','probe','recheck') : continue
    end=ts(r['utc']); mins=r.get('minutes') or 0
    at=r.get('prefix') or r.get('develop') if r['event']!='recheck' else r.get('staging')
    at=at or r.get('snapshot')
    runs.append((end,r['event']+(' prefix' if r.get('prefix') else ''),at,r))
runs.sort(key=lambda x:x[0])
def of(t): # the first lane event ended after the build began
    return next(x for x in runs if x[0]>=ts(t)-1)
pk={}
for root,ds,fs in os.walk('rust'):
    ds[:]=[d for d in ds if d!='target']
    if 'Cargo.toml' in fs:
        t=tomllib.load(open(root+'/Cargo.toml','rb'))
        if 'package' in t: pk[nz(t['package']['name'])]=(root,{nz(v.get('package',k) if isinstance(v,dict) else k) for s in('dependencies','dev-dependencies','build-dependencies') for k,v in t.get(s,{}).items()},t['package'].get('metadata',{}).get('l7r',{}))
def below(n):
    out=set();todo=[n]
    while todo:
        for d in pk[todo.pop()][1]:
            if d in pk and d not in out: out.add(d);todo.append(d)
    return out|{n}
owner=lambda p:max((d for d,_,_ in pk.values() if p.startswith(d+'/')),key=len,default=None)
tests=collections.defaultdict(dict)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if 'worktrees/check"' not in l or '"test"' not in l: continue
        try:r=json.loads(l)
        except ValueError: continue
        if r.get('step')=='test':
            for c in r.get('crates') or []: tests[r.get('run')].setdefault(c,[]).append((r['t0'],r['code']))
tot=collections.Counter();n=collections.Counter()
for m,r,u,w,y,t in json.load(open('out.json')):
    if not(y.startswith('BACK') and 'worktrees/check' in r['clone'] and 'test' in u['kind']): continue
    c=nz(u['crate']); d,_,meta=pk[c]
    A=of(w[3]);C=of(r['t0'])
    was=[k for t0,k in tests[w[4]].get(d,[])]
    dirs={pk[x][0] for x in below(c)}
    reads=meta.get('reads') or []
    moved=subprocess.run(['git','diff','--name-only',A[2],C[2]],capture_output=True,text=True).stdout.split()
    src=[p for p in moved if owner(p) in dirs or p in('rust/Cargo.toml','rust/Cargo.lock','.cargo/config.toml')]
    red=[p for p in moved if any(q=='.' or p==q.rstrip('/') or p.startswith(q.rstrip('/')+'/') for q in reads)]
    fresh=C[1] in('probe','recheck')
    why='asked afresh' if fresh else 'was red' if was and was[-1] else 'no whole run' if not was else 'declared read moved' if red else 'source moved' if src else 'NOTHING MOVED'
    tot[why]+=m;n[why]+=1
    print(r['t0'][11:19],c,round(m,1),why,'|',A[1],A[2][:10],was,'->',C[1],C[2][:10],'| reads',len(red),red[:3],'| src',len(src),src[:3])
for k in tot: print(k,n[k],round(tot[k]/60,2))
