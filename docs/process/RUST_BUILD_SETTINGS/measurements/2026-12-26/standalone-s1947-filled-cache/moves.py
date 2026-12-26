import json,glob,subprocess as P,collections,statistics as st,os
G=lambda *a:P.run(['git','-C','/diagram/.worktrees/coordinator',*a],capture_output=True,text=True).stdout
meta=json.loads(P.run(['cargo','metadata','--no-deps','--offline','--format-version','1','--manifest-path','/diagram/.worktrees/coordinator/rust/Cargo.toml'],capture_output=True,text=True).stdout)
root='/diagram/.worktrees/coordinator/'
pk={p['name']:os.path.dirname(p['manifest_path'])[len(root):] for p in meta['packages']}
lib={p['name'] for p in meta['packages'] if any('lib' in t['kind'] for t in p['targets'])}
deps={p['name']:{d['name'] for d in p['dependencies'] if d.get('path') and d['kind']!='dev'} for p in meta['packages']}
dev={p['name']:{d['name'] for d in p['dependencies'] if d.get('path')} for p in meta['packages']}
def up(s):
    s=set(s)
    while 1:
        n={k for k in deps if deps[k]&s}-s
        if not n:return s
        s|=n
def down(s):
    out=set();q=[d for k in s for d in dev[k]]+list(s)
    while q:
        k=q.pop()
        if k in out: continue
        out.add(k); q+=deps.get(k,())
    return out
mv=[]
for l in open('/diagram/.git/l7r-lane/lane.jsonl',errors='replace'):
    try:e=json.loads(l)
    except:continue
    if e.get('event')=='moved' and e.get('tier')=='check' and 'to' in e and 'from' in e: mv.append(e)
print(len(mv),json.dumps(mv[-1])[:500])
from bisect import bisect
rows=[]
for e in mv[-120:]:
    fs=G('diff','--name-only',e['from'],e['to']).split()
    ch=set()
    for f in fs:
        if '/tests/' in f or f.endswith('/tests.rs') or not f.startswith('rust/'): continue
        c=[k for k,d in pk.items() if f.startswith(d+'/')]
        if c: ch.add(max(c,key=lambda k:len(pk[k])))
    allch=set()
    for f in fs:
        c=[k for k,d in pk.items() if f.startswith(d+'/')]
        if c: allch.add(max(c,key=lambda k:len(pk[k])))
    moved=up(ch)&lib
    tested=down(allch)
    rows.append((len(moved),len(moved-tested),sorted(ch)))
for i,n in ((0,'moved libs'),(1,'left to the fill')):
    v=sorted(r[i] for r in rows); print(n,'n',len(v),'median',v[len(v)//2],'p75',v[len(v)*3//4],'p90',v[int(len(v)*.9)],'max',v[-1],'zero',v.count(0),'mean',sum(v)/len(v))
c=collections.Counter(k for r in rows for k in r[2]); print(c.most_common(15)); print(len(lib))
for k in ('l7r_gate_rustc','l7r_gate_lane','l7r_gate_checks','l7r_gate_land'): 
    if k in pk: print(k,len(up({k})&lib))
print(sorted((len(up({k})&lib)-1,k) for k in lib if 14<=len(up({k})&lib)<=24))
