# is a wrongly-wide one-crate build preceded, in its tree, by a passed build whose path dependencies cover the ones that moved?
import json,sys,os,re,collections,glob
from datetime import datetime
S=sys.argv[1]; R=os.getcwd()+'/'
P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
deps={}
for m in glob.glob(R+'rust/**/Cargo.toml',recursive=True):
    if '/target/' in m: continue
    d=os.path.dirname(m); t=open(m).read()
    deps[os.path.relpath(d,R)]={os.path.relpath(os.path.normpath(os.path.join(d,p)),R) for p in re.findall(r'path\s*=\s*"([^"]+)"',t) if os.path.exists(os.path.join(d,p,'Cargo.toml'))}
def clo(c):
    s=set();q=[c]
    while q:
        for e in deps.get(q.pop(),()):
            if e not in s: s.add(e);q.append(e)
    return s
C={c:clo(c) for c in deps}
rows=json.load(open(S+'/rows.json')); ex=json.load(open(S+'/ex.json'))
b=collections.defaultdict(list)
for r in rows:
    if r.get('step') in('build','prewarm') and r.get('code')==0 and len(r.get('crates') or [])==1: b[r['clone']].append((P(r['t0']),r['crates'][0],r.get('compiled')))
for l in b.values(): l.sort()
tot=collections.Counter()
for t0,cl,c,mk,d,w,task in ex:
    a=P(t0); need=C.get(c)
    if need is None: tot['crate gone']+=1; continue
    cov=set()
    for (x,k,n) in b[cl]:
        if a-3600<=x<a and k in C: cov|=C[k]
    tot['covered' if need<=cov else 'partly (%d left)'%min(3,len(need-cov))]+=1
print(tot, 'crates',len(deps))
# tool builds
W=collections.defaultdict(list)
for r in rows:
    if r.get('step')=='slot-wait': W[r['clone']].append((P(r['t0']),P(r['t1'])))
t=collections.defaultdict(list)
for r in rows:
    if r.get('step')=='tool-build':
        a,z=P(r['t0']),P(r['t1']); cl=r['clone'].split('/')[-1]; near=[q-p for p,q in W[r['clone']] if abs(q-a)<1.5]
        t['b*' if re.match(r'b\d',cl) else cl,r.get('name')].append((z-a,sum(near),bool(r.get('nested'))))
for k,v in sorted(t.items(),key=lambda x:-len(x[1])):
    x=sorted(a for a,_,_ in v); print(k,len(v),'p50 %.1f p90 %.1f'%(x[len(x)//2],x[int(.9*len(x))]),'<30s',sum(y<30 for y in x),'wait min %.1f'%(sum(w for _,w,_ in v)/60),'wait of <30s %.1f'%(sum(w for y,w,_ in v if y<30)/60),'nested',sum(n for *_,n in v))
q=[(y,w) for v in t.values() for y,w,_ in v if y<30]; print('tool builds under 30 s',len(q),'waited min %.0f'%(sum(w for _,w in q)/60))
