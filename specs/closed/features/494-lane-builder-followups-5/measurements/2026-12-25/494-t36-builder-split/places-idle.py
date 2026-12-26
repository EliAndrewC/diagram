import json,glob,bisect,collections
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
S=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f):
        if '2026-12-24' not in l and '2026-12-25' not in l and '2026-12-1' not in l: continue
        try:d=json.loads(l)
        except: continue
        t=d.get('t') or d.get('utc'); 
        if t: S.append((p(t),d.get('rustc')))
S.sort(); T=[x[0] for x in S]; print(len(S),S[-1])
for n,a,b in [('before','2026-12-16T00','2026-12-17T00'),('after','2026-12-17T12:30','2026-12-18T12:30'),('now','2026-12-24T08','2026-12-25T08')]:
    c=collections.Counter()
    for l in open('/tmp/494-t36-phases.jsonl'):
        d=json.loads(l)
        if d['step']!='slot-wait' or not a<=d['t0']<b or 'worktrees/b' not in (d['clone'] or ''): continue
        i=bisect.bisect_left(T,p(d['t0'])); j=bisect.bisect_right(T,p(d['t1']))
        for k in range(i,j):
            r=S[k][1]; r=r if isinstance(r,int) else (r or {}).get('n') if isinstance(r,dict) else None
            c[r]+=1
    tot=sum(c.values()) or 1
    print(n,tot,{k:round(100*v/tot) for k,v in sorted(c.items(),key=lambda x:(x[0] is None,x[0] or 0))})
