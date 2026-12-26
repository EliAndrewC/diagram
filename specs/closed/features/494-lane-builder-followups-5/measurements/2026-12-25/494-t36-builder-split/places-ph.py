import json,glob,collections
W=[('2026-12-16T00','2026-12-17T00'),('2026-12-17T12:30','2026-12-18T12:30'),('2026-12-24T08','2026-12-25T08')]
c=collections.defaultdict(lambda:[0,0.0]); ex={}
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
n=0
out=open('/tmp/494-t36-phases.jsonl','w')
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l[:400]: continue
        if not any(x in l for x in('2026-12-16T','2026-12-17T','2026-12-18T','2026-12-24T','2026-12-25T')): continue
        try:d=json.loads(l)
        except: continue
        if d.get('ev')!='Phase' or 't0' not in d or 't1' not in d: continue
        t=d['t0']
        for i,(a,b) in enumerate(W):
            if a<=t<b or a<=d.get('t1','')<b:
                k=(i,d.get('src'),d.get('step')); s=p(d['t1'])-p(d['t0'])
                c[k][0]+=1;c[k][1]+=s/60
                if k not in ex and s>5: ex[k]=l[:500]
        out.write(json.dumps({x:d.get(x) for x in('src','step','t0','t1','make','clone','name','held','sid','waited')})+'\n')
for k,v in sorted(c.items(),key=lambda x:(x[0][0],-x[1][1])):
    if v[1]>3: print(k,v[0],round(v[1]))
seen=set()
for k,l in ex.items():
    if k[1:] not in seen and k[1]!='map': seen.add(k[1:]); print(k,l[:330])
