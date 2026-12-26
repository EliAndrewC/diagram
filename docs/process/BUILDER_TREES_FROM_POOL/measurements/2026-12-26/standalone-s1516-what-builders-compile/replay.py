# What of a builder's library compiles stood already built, at the same content with everything below at the same content, in another tree.
import json,glob,re,tomllib,collections,statistics as st,sys
from datetime import datetime
SINCE=sys.argv[1]; R='/diagram/.worktrees/b2/rust/'
ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
nz=lambda s:s.replace('-','_')
nd={}
for f in glob.glob(R+'**/Cargo.toml',recursive=True):
    d=tomllib.load(open(f,'rb'))
    if 'package' in d:
        nd[nz(d['package']['name'])]={nz(v.get('package',k) if isinstance(v,dict) else k) for k,v in d.get('dependencies',{}).items()}
def below(n,s):
    for x in nd.get(n,()):
        if x in nd and x not in s: s.add(x); below(x,s)
    return s
B={n:sorted(below(n,set())) for n in nd}
LIB=json.load(open('/tmp/s1516-libs.json')); hit=collections.Counter()
def mapped(r):
    for u in r['units']:
        if u.get('content'): hit[u['content'] in LIB]+=1; u['content']=LIB.get(u['content'],u['content'])
rows=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"build"' in l and '"units"' in l:
            r=json.loads(l)
            if r.get('units'): r['a'],r['b']=ts(r['t0']),ts(r['t1']); rows.append(r); mapped(r)
rows.sort(key=lambda r:r['b'])
print('rows',len(rows),rows[0]['t0'],rows[-1]['t1'])
state=collections.defaultdict(dict)       # clone -> crate -> content last built
stand=collections.defaultdict(dict)       # clone -> unit -> (content, closure): what stands there now
ever=collections.defaultdict(set)         # unit -> {(content, closure)}
def same(a,b,strict):
    if a[0]!=b[0]: return False
    return all(x==y if strict or (x and y) else True for x,y in zip(a[1],b[1])) and (not strict or None not in a[1])
pool=lambda c:re.search(r'/b\d+$',c)
first={}; snap={}; T=collections.defaultdict(lambda:collections.Counter())
for r in rows:
    c=r['clone']; U=[u for u in r['units'] if u.get('secs')]
    lib=lambda u:u['kind'].startswith('lib') and u['crate'].startswith('l7r') and u.get('content')
    if pool(c) and r['t0']>=SINCE:
        key=(c,r.get('task'))
        if first.get(c)!=r.get('task'):
            first[c]=r.get('task')
            snap[key]=({k:dict(v) for k,v in stand.items() if k!=c},{k:set(v) for k,v in ever.items()})
        live,evr=snap[key]
        w=r['b']-r['a']; tot=sum(u['secs'] for u in U) or 1; t=T[key]
        t['wall']+=w; t['units']+=len(U)
        for u in U: 
            if u.get('content'): state[c][nz(u['crate'])]=u['content']
        for u in U:
            s=w*u['secs']/tot
            if not u['crate'].startswith('l7r'): t['outside s']+=s; continue
            if not lib(u): t['tests s']+=s; continue
            t['lib s']+=s; t['lib n']+=1
            k=(u['content'],tuple(state[c].get(d) for d in B.get(nz(u['crate']),())))
            for nm,strict in (('strict',1),('upper',0)):
                if any(same(k,x,strict) for x in evr.get(u['unit'],())): t['ever '+nm]+=s; t['ever n '+nm]+=1
                if any(u['unit'] in v and same(k,v[u['unit']],strict) for v in live.values()): t['live '+nm]+=s; t['live n '+nm]+=1
                k2='/diagram/.worktrees/check'
                if k2 in live and u['unit'] in live[k2] and same(k,live[k2][u['unit']],strict): t['check '+nm]+=s; t['check n '+nm]+=1
    for u in U:
        if u.get('content'): state[c][nz(u['crate'])]=u['content']
    for u in U:
        if lib(u):
            k=(u['content'],tuple(state[c].get(d) for d in B.get(nz(u['crate']),())))
            stand[c][u['unit']]=k; ever[u['unit']].add(k)
A=collections.Counter()
for t in T.values(): A.update(t)
n=len(T); print('tasks',n,'compile min',round(A['wall']/60),'median a task',round(st.median(t['wall'] for t in T.values())/60,1))
for k in ('outside s','tests s','lib s'): print(k,round(A[k]/60),'min',f"{A[k]/A['wall']:.0%}")
print('libraries',A['lib n'])
for w in ('ever','live','check'):
    for q in ('strict','upper'):
        s=[t[f'{w} {q}']/60 for t in T.values()]
        print(w,q,'n',A[f'{w} n {q}'],f"min {A[f'{w} {q}']/60:.0f}",f"of all {A[f'{w} {q}']/A['wall']:.0%}",f"a task mean {st.mean(s):.2f} median {st.median(s):.2f}")
print('--- spread')
L=sorted(((t['live strict']/60,t['ever strict']/60,t['wall']/60,k[1]) for k,t in T.items()),reverse=True)
S=sum(x[0] for x in L); print('live: top 5 tasks hold',f"{sum(x[0] for x in L[:5])/S:.0%}",[(x[3],round(x[0],1),round(x[2],1)) for x in L[:5]])
print('tasks saving 1 min or more',sum(x[0]>=1 for x in L),'half a minute',sum(x[0]>=.5 for x in L),'of',len(L))
sm=[x for x in L if x[3] and x[3].startswith('S') and x[2]<=15]
print('standalone tasks of 15 compile min or less',len(sm),'median compile',round(st.median(x[2] for x in sm),1),'live mean',round(st.mean(x[0] for x in sm),2),'median',round(st.median(x[0] for x in sm),2),'ever mean',round(st.mean(x[1] for x in sm),2),'median',round(st.median(x[1] for x in sm),2))
