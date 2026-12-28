import sys,json,glob,collections,bisect,statistics as S
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));sys.dont_write_bytecode=True
import after_failure as A
lane,red,tips,sub,hand=A.load();sec=A.sec
b=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if 'worktrees/check"' in l and '"step":"build"' in l:
            r=json.loads(l)
            if A.BEGIN<=r['t0']<=A.END and r['clone'].endswith('/check'):b.append((sec(r['t0']),sec(r['t1']),tuple(r.get('crates') or())))
b=sorted(set(b))
snaps=[(sec(r['utc']),r) for r in lane if r['event']=='snapshot']
runs={r['id']:r for r in lane if r['event']=='run' and not r.get('prefix')}
tot=again=0;n=0
for (t0,a),(t1,c) in zip(snaps,snaps[1:]):
    ra,rc=runs.get(a['id']),runs.get(c['id'])
    if not ra or not rc or not ra['code']:continue
    A1={x for s,e,cs in b if t0<=s<=sec(ra['utc']) for x in cs}
    w=[(e-s,cs) for s,e,cs in b if t1<=s<=sec(rc['utc'])]
    n+=1;tot+=sum(x for x,_ in w);again+=sum(x for x,cs in w if cs and set(cs)<=A1)
print('red batches with a next run',n,'build seconds in next',round(tot/60),'min, of crates the red batch had built too',round(again/60))
g=[r['minutes'] for r in runs.values() if not r['code']];print('all green',len(g),S.median(g),S.mean(g))
import subprocess,re,os
G=['git','--git-dir','/diagram/.git']
def out(*a):return subprocess.run(G+list(a),capture_output=True,text=True).stdout
def deps(c):
    d={}
    fs=[f for f in out('ls-tree','-r','--name-only',c,'rust/').split() if f.endswith('Cargo.toml')]
    p=subprocess.run(G+['cat-file','--batch'],input=''.join(f'{c}:{f}\n' for f in fs),capture_output=True,text=True).stdout
    cur=None;it=iter(fs)
    for l in p.splitlines():
        if re.match(r'^[0-9a-f]{40} blob \d+$',l):cur=os.path.dirname(next(it));d[cur]=set();continue
        for m in re.findall(r'path\s*=\s*"([^"]+)"',l):
            q=os.path.normpath(os.path.join(cur,m))
            d[cur].add(q)
    return d
def closure(d,x):
    s,t=set(),[x]
    while t:
        y=t.pop()
        if y in s:continue
        s.add(y);t+=d.get(y,())
    return s
same=moved=0;rows=[];wall=0
for (t0,a),(t1,c) in zip(snaps,snaps[1:]):
    ra,rc=runs.get(a['id']),runs.get(c['id'])
    if not ra or not rc or not ra['code']:continue
    A1={x for s,e,cs in b if t0<=s<=sec(ra['utc']) for x in cs}
    w=[(s,e,cs) for s,e,cs in b if t1<=s<=sec(rc['utc'])]
    ch=out('diff','--name-only',a['snapshot'],c['snapshot'],'--','rust/').split();d=deps(c['snapshot']);k=0;iv=[];oth=[]
    for s,e,cs in w:
        if cs and set(cs)<=A1:
            cl=set().union(*(closure(d,x) for x in cs))
            if any(f.startswith(y+'/') for f in ch for y in cl):moved+=e-s;oth.append((s,e))
            else:same+=e-s;k+=e-s;iv.append((s,e))
        else:oth.append((s,e))
    # wall time in which only such builds stood
    cuts=sorted({x for q in iv+oth for x in q})
    wl=sum(q-p for p,q in zip(cuts,cuts[1:]) if any(s<=p and q<=e for s,e in iv) and not any(s<=p and q<=e for s,e in oth));wall+=wl
    if k:rows.append((round(k/60,1),round(wl/60,1),a['id'],c['id']))
print('built in both: nothing they are built of moved',round(same/60,1),'min (alone standing',round(wall/60,1),'), something moved',round(moved/60,1));print(sorted(rows)[-8:])
