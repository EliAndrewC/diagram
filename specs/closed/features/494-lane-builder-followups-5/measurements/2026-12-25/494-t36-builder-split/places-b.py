import json,collections,glob,re
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=collections.defaultdict(list); B=[]
for l in open('/tmp/494-t36-phases.jsonl'):
    d=json.loads(l)
    if d['step']=='slot-wait' and d['clone']: W[d['clone']].append((p(d['t0']),p(d['t1'])))
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"build"' not in l[:200] or not('2026-12-24T' in l or '2026-12-25T' in l): continue
        try:d=json.loads(l)
        except: continue
        if not '2026-12-24T08'<=d['t0']<'2026-12-25T08' or not re.search(r'/b\d+$',d.get('clone') or ''): continue
        s,e=p(d['t0']),p(d['t1']); m=max(0,e-s-sum(min(e,z)-max(s,y) for y,z in W[d['clone']] if z>s and y<e))/60
        B.append((m,len(d.get('crates') or []),d.get('compiled') or 0,','.join(x.split('/')[-1] for x in (d.get('crates') or [])[:3]),d.get('make'),d.get('code') or 0))
B.sort(reverse=True); T=sum(b[0] for b in B); print(len(B),round(T))
for lim in(1,3,5,10):
    q=[b[0] for b in B if b[0]>lim]; print('over',lim,'min',len(q),round(sum(q)),round(sum(q)/T,2))
c=collections.Counter(); n=collections.Counter(); m=collections.Counter()
for b in B: k='1 crate' if b[1]==1 else '2-8' if b[1]<=8 else '9+'; c[k]+=b[0]; n[k]+=1; m[b[4]]+=b[0]
print({k:(n[k],round(v)) for k,v in c.items()},m.most_common(4))
k2=collections.Counter()
for b in B:
    if b[1]==1:k2[b[3]]+=b[0]
print([(a,round(v)) for a,v in k2.most_common(8)])
print(B[:4])
