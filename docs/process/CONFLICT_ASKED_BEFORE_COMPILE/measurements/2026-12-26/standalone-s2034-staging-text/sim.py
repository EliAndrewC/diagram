# what filling staging's libraries would have saved the builders from 19:42Z, and cost: a fill for each landing on staging, or one after each promotion
import json,sys
from c import rows,deps,under,nz,short
from collections import Counter
import datetime,statistics as S
iso=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
seq=json.load(open('seq.json'))
FROM=iso('2026-12-26T19:42:00Z')
mean={}
for r in rows:
    for x in r.get('units') or []:
        if x['kind'].startswith('lib') and x.get('made',True) and not x.get('served') and nz(x['crate']) in deps: mean.setdefault(nz(x['crate']),[]).append(x.get('secs',0))
med=S.median([v for l in mean.values() for v in l]); mean={k:S.median(v) for k,v in mean.items()}
def sigs(m): return {n:(n,)+tuple(sorted((d,m.get(d)) for d in under(n)|{n})) for n in deps if n in m}
st=sorted([s for s in seq if s[0]=='staging'],key=lambda s:s[1]); 
# landings: each commit's new signatures
seen=set();land=[]
for _,t,c,m in st:
    g=sigs(m);new=[n for n in g if g[n] not in seen];seen|=set(g.values())
    if new and land is not None: land.append((t,c,{n:g[n] for n in new}))
W=[l for l in land[1:] if l[0]>=FROM]
print('landings with a new library',len(W),'libraries',sum(len(l[2]) for l in W),'median',S.median(len(l[2]) for l in W),'unit seconds',round(sum(mean.get(n,med) for l in W for n in l[2])))
# builders' unserved staging libraries, by signature
state={};miss=[];asked=set()
for r in sorted(rows,key=lambda r:r['t1']):
    s=short(r);stt=state.setdefault(s,{})
    for x in r.get('units') or []:
        if x.get('content'):stt[nz(x['crate'])]=x['content']
    if r['t0'][11:]<'19:42' or r['step'] not in('build','check'):continue
    for x in r.get('units') or []:
        n=nz(x['crate'])
        if not x['kind'].startswith('lib') or not x.get('made',True) or n not in deps:continue
        sig=(n,)+tuple(sorted((d,stt.get(d)) for d in under(n)|{n}))
        if s!='check':asked.add(sig)
        if s!='check' and not x.get('served') and r['step']=='build':miss.append((iso(r['t0']),iso(r['t1']),sig,x.get('secs',0),r.get('task')))
at={}
for t,c,new in land:
    for n,g in new.items(): at.setdefault(g,(t,c))
M=[m for m in miss if m[2] in at and at[m[2]][0]<=m[0]]
print('unserved by builders, whole text on staging',len(M),round(sum(m[3] for m in M)),'s; tasks',len({m[4] for m in M}))
print('ever asked for by a builder, of the landings\' libraries',sum(g in asked for l in W for g in l[2].values()))
for places in(4,8):
    free=0;done={}
    for t,c,new in land[1:]:
        # one filler: it takes the newest landing once it is free
        b=max(t,free);free=b+sum(mean.get(n,med) for n in new)/places
        for g in new.values():done.setdefault(g,free)
    ok=[m for m in M if done.get(m[2],0)<=m[0]]
    print('a fill at each landing,',places,'at once: served',len(ok),'of',len(M),round(sum(m[3] for m in ok)),'s')
# promotion fills staging's tip after its own
ends=[(iso(r['t0']),iso(r['t1'])) for r in rows if r['step']=='shared-fill' and r['t0'][11:]>'19:0']
done={};cost=0;had=set()
for a,b in ends:
    tip=[s for s in st if s[1]<=b]
    if not tip:continue
    dev=[s for s in st if s[1]<=a]
    g=sigs(tip[-1][3]);new={n:x for n,x in g.items() if x not in done and x not in set(sigs(dev[-1][3]).values())}
    k=sum(mean.get(n,med) for n in new);cost+=k
    for x in g.values():done.setdefault(x,b+k/4)
ok=[m for m in M if done.get(m[2],9e12)<=m[0]]
print('a fill of the tip after each of',len(ends),'promotions: served',len(ok),round(sum(m[3] for m in ok)),'s, at',round(cost),'s')
# net of what promotion then compiles itself, and how each tree came to stand on staging's text
chk={}
state={}
for r in sorted(rows,key=lambda r:r['t1']):
    if short(r)!='check':continue
    for x in r.get('units') or []:
        if x.get('content'):state[nz(x['crate'])]=x['content']
    for x in r.get('units') or []:
        n=nz(x['crate'])
        if x['kind'].startswith('lib') and x.get('made',True) and not x.get('served') and n in deps:
            chk.setdefault((n,)+tuple(sorted((d,state.get(d)) for d in under(n)|{n})),iso(r['t0']))
sp=[mean.get(n,med) for l in W for n,g in l[2].items() if g in chk and chk[g]>l[0]]
print('of the landings\' libraries promotion compiled itself later',len(sp),round(sum(sp)),'s')
def ga(*a):return subprocess.run(['git','-C','/diagram',*a],capture_output=True,text=True)
import subprocess
devlog=[]
for l in open('/diagram/.git/logs/refs/heads/develop'):
    a=l.split('\t')[0].split();devlog.append((int(a[-2]),a[1]))
runs={}
for m in M:runs.setdefault((m[0],m[4]),[0,0]);runs[(m[0],m[4])][0]+=1;runs[(m[0],m[4])][1]+=m[3]
tree={(iso(r['t0']),r.get('task')):short(r) for r in rows}
way=Counter();ws=Counter()
for k,v in sorted(runs.items()):
    b=tree[k];h=[]
    for l in open(f'/diagram/.git/worktrees/{b}/logs/HEAD'):
        p=l.rstrip('\n').split('\t');a=p[0].split();h.append((int(a[-2]),a[1],p[1] if len(p)>1 else ''))
    h=[x for x in h if x[0]<=k[0]]
    i=max(i for i,x in enumerate(h) if ' to task/' in x[2])
    d=[x for x in devlog if x[0]<=h[i][0]][-1][1]
    w='handed out on staging' if ga('merge-base','--is-ancestor',h[i][1],d).returncode else 'handed out on develop'
    if h[-1][1]!=h[i][1]: w+=', moved since'
    way[w]+=v[0];ws[w]+=v[1];print(b,k[1],datetime.datetime.utcfromtimestamp(k[0]).strftime('%H:%M'),v[0],round(v[1]),w,h[i][1][:8],h[-1][1][:8])
print(way,ws)
