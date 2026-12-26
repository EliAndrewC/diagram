# builds of exactly one unit in builders' trees, crates built on both sides: median seconds before and in pool A (like for like)
import json,re,statistics as st
from datetime import datetime
from collections import defaultdict
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[('before','2026-12-16T07:14','2026-12-17T07:14'),('A','2026-12-17T19:00','2026-12-20T07:06')]
B=defaultdict(lambda:defaultdict(list));N=defaultdict(list)
for l in open('/tmp/494-t21-w/phases.jsonl',errors='replace'):
    if '"step":"build"' not in l or '.worktrees/b' not in l:continue
    try:d=json.loads(l)
    except Exception:continue
    c=d.get('crates') or [];u=d.get('compiled') or 0
    if not re.search(r'/b\d+$',d['clone']) or not u or len(c)!=1:continue
    for n,a,b in W:
        if a<=d['t0']<b:B[c[0],min(u,3)][n].append(P(d['t1'])-P(d['t0']));N[n].append((u,P(d['t1'])-P(d['t0'])))
r=[]
for k,v in B.items():
    if len(v['before'])>=3 and len(v['A'])>=3:r.append((k,len(v['before']),len(v['A']),st.median(v['before']),st.median(v['A'])))
print('crate+unit classes on both sides',len(r),'slower in A',sum(x[4]>x[3] for x in r),'median ratio %.2f'%st.median([x[4]/x[3] for x in r]))
for x in sorted(r,key=lambda x:-x[1])[:14]:print(x[0],x[1],x[2],'%.1f -> %.1f s'%x[3:])
for n,v in N.items():
    for lo,hi in((1,1),(2,5),(6,20),(21,999)):
        z=[t for u,t in v if lo<=u<=hi]
        if z:print(n,'units',lo,hi,'n',len(z),'median %.1f s'%st.median(z))
