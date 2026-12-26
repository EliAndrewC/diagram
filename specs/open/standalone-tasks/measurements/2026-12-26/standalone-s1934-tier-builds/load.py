import json,collections,glob,bisect,statistics as st,math
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W={'before':('2026-12-15T12:00:00Z','2026-12-17T12:00:00Z'),'after':('2026-12-24T10:43:34Z','2026-12-26T10:43:34Z')}
M=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f):
        try:d=json.loads(l);M.append((p(d['utc']),d['load1'],d['anon'],d['rustc'],d['oom_kill'],d['max']))
        except Exception:pass
M.sort();T=[m[0] for m in M];print('samples',len(M),datetime.utcfromtimestamp(T[0]))
R=[json.loads(l) for l in open('/tmp/standalone-s1934-tier.jsonl')]
B=[(p(d['t0']),p(d['t1']),d) for d in R if d['step']=='build']
def s(a,b):
    i,j=bisect.bisect_left(T,a),bisect.bisect_right(T,b);return M[i:j]
G=2**30
for n,(A,Z) in W.items():
    A,Z=p(A),p(Z);b=[x for x in B if A<=x[0]<Z and (x[2].get('compiled')or 0)>0]
    ins=[m for x in b for m in s(x[0],x[1])];al=s(A,Z);iset=set(ins);out=[m for m in al if m not in iset]
    for k,q in(('in tier builds',ins),('all other',out)):
        an=sorted(m[2]/G for m in q)
        if an:print(n,k,len(an),'anon GiB median',round(st.median(an),2),'p95',round(an[int(.95*len(an))],2),'peak',round(an[-1],2),'load median',st.median(m[1] for m in q),'rustc median',st.median(m[3] for m in q),'max',max(m[3] for m in q))
    print(n,'oom_kill range',{m[4] for m in al} if len({m[4] for m in al})<6 else 'many','limit',{m[5]/G for m in al})
    # seconds a crate by load
    q=[]
    for x in b:
        m=s(x[0]-20,x[1]+20)
        if m and x[2]['compiled']>=20:q.append((st.mean(y[1] for y in m),(x[1]-x[0])/x[2]['compiled']))
    q.sort();k=len(q)//3
    for z in(q[:k],q[k:2*k],q[2*k:]):
        if z:print('  load',round(z[0][0]),'-',round(z[-1][0]),'builds',len(z),'s/crate median',round(st.median(y[1] for y in z),2))
# same unit, load terciles
c=collections.defaultdict(list)
for a,z,d in B:
    m=s(a-20,z+20)
    if not d.get('units') or not m: continue
    L=st.mean(y[1] for y in m)
    for u in d['units']:
        if u.get('secs',0)>2:c[(u['crate'],u['kind'],u.get('profile'))].append((L,u['secs']))
r=[]
lo=hi=0
for k,v in c.items():
    if len(v)<6: continue
    v.sort();n=len(v)//3;x,y=st.median(t for _,t in v[:n]),st.median(t for _,t in v[-n:]);r.append(y/x);lo+=x;hi+=y
print('units with 6+ builds',len(r),'busy/quiet third ratio median',round(st.median(r),2),'sum ratio',round(hi/lo,2))
mn=mt=0
for k,v in c.items():
    if len(v)>=6:mn+=len(v)*sorted(t for _,t in v)[len(v)//10];mt+=sum(t for _,t in v)
print('at each unit\'s quick tenth the same units take',round(mn/60),'of',round(mt/60),'unit min')
# loss vs new hash
seen={};U=collections.Counter();loss=collections.Counter()
for a,z,d in sorted(B,key=lambda x:x[0]):
    if not d.get('units'):continue
    f=[u for u in d['units'] if (u.get('why')or'none').startswith('none')]
    ls=0
    for u in d['units']:
        w=(u.get('why')or'none')
        if w.startswith('none'):
            k='seen hash (lost)' if u['unit'] in seen else w
            U[k]+=u.get('secs',0)/60
            ls+=u['unit'] in seen
        seen[u['unit']]=a
    if len(f)>=10:print(d['t0'][5:16],round(z-a),'s','none',len(f),'of',len(d['units']),'lost',ls,'crates',len(d['crates']))
print(U)
