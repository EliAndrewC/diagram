# the tier's crates tested for a file they only read, and the compiling that came of it alone (an upper bound: a crate stays needed
# where any file of its own moved, or a crate tested for its own file builds on it); the crate graph is the tree's as it stands
import json,collections,re,subprocess,tomllib,pathlib,os
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
T='/diagram/.worktrees/light1'
git=lambda *a:subprocess.run(['git','-C',T,*a],capture_output=True,text=True).stdout
# graph
dirs={};deps={}
for m in pathlib.Path(T,'rust').rglob('Cargo.toml'):
    if 'target' in m.parts or 'fixtures' in m.parts: continue
    t=tomllib.loads(m.read_text())
    if 'package' not in t: continue
    rel=str(m.parent.relative_to(T));lib=(t.get('lib')or{}).get('name') or t['package']['name'].replace('-','_')
    dirs[rel]=t['package']['name'].replace('-','_');d=set()
    # workspace deps
    for k in('dependencies','dev-dependencies','build-dependencies'):
        d|={x.replace('-','_') for x in t.get(k,{})}
    deps[rel]=d
names={v:k for k,v in dirs.items()}
G={k:{names[x] for x in d if x in names} for k,d in deps.items()}
def clo(s):
    s=set(s);q=list(s)
    while q:
        for y in G.get(q.pop(),()):
            if y not in s:s.add(y);q.append(y)
    return s
print('crates',len(G),'edges',sum(map(len,G.values())))
R=[json.loads(l) for l in open('/tmp/standalone-s1934-tier.jsonl')]
B=[d for d in R if d['step']=='build' and d['t0']>='2026-12-24T10:43:34' and (d.get('compiled')or 0)>0]
for d in B:d['a'],d['b']=p(d['t0']),p(d['t1'])
sn={}
runs=[]
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    if '"check-' not in l: continue
    d=json.loads(l)
    if d['event']=='snapshot':sn[d['id']]=d
    if d['event']=='run' and d['utc']>='2026-12-24T10':runs.append((p(d['utc'])-d['minutes']*60-5,p(d['utc'])+5,d))
def owner(f):
    c=[k for k in G if f.startswith(k+'/')];return max(c,key=len) if c else None
tot=collections.Counter();n=0;un=collections.Counter();rows=[]
for d in B:
    r=[x for x in runs if x[0]<=d['a']<=x[1]]
    if not r: tot['unplaced wall']+=d['b']-d['a'];continue
    s=sn.get(r[0][2]['id'])
    if not s: tot['no snapshot wall']+=d['b']-d['a'];continue
    f=git('diff','--name-only',s['develop']+'...'+s['snapshot']).split()
    src={owner(x) for x in f if owner(x) and (x.endswith('.rs') or x.endswith('.toml'))}
    data={owner(x) for x in f if owner(x)}-src
    lock=any(x in('Cargo.lock','Cargo.toml','rust/Cargo.lock','rust/Cargo.toml') for x in f)
    asked=set(d['crates']);w=d['b']-d['a'];tot['wall']+=w;n+=1
    A1=asked&src;A2=asked-src
    tot['asked']+=len(asked);tot['asked with source moved']+=len(A1);tot['asked, no file of its own .rs/.toml moved']+=len(A2)
    if d.get('units'):
        need=clo(A1|data&asked)
        U=sum(x['secs'] for x in d['units'] if x.get('made',True))
        def nd(x):
            k=names.get(x['crate'])
            if k is None: return True   # third party or a lib name not a package
            if x['kind'].startswith('test'): return k in A1 or k in data
            return k in need
        z=sum(x['secs'] for x in d['units'] if x.get('made',True) and not nd(x))
        tot['unit s at opt-level 2']+=sum(x['secs'] for x in d['units'] if x.get('made',True) and '2' in str(x.get('profile')))
        tot['unit s at opt-level 2 avoidable']+=sum(x['secs'] for x in d['units'] if x.get('made',True) and '2' in str(x.get('profile')) and not nd(x))
        nk=sum(1 for x in d['units'] if x['crate'] not in names)
        un['units not matched to a dir']+=nk;un['units']+=len(d['units'])
        tot['U wall']+=w;tot['unit s']+=U;tot['unit s avoidable']+=z
        if U: tot['wall avoidable, by unit share']+=w*z/U
        if not A1: tot['wall of builds with no asked source moved']+=w
        if lock: tot['wall with Cargo.lock/toml moved']+=w
        rows.append((round(w),round(z/U,2) if U else 0,len(asked),len(A1),d['t0'][5:16],lock))
print(n,{k:round(v/60,1) if 'wall' in k or 'unit s' in k else v for k,v in tot.items()},un)
rows.sort(reverse=True);print(*rows[:22],sep='\n')
