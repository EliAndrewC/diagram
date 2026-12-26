import json,subprocess
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W={'before':('2026-12-15T12:00:00Z','2026-12-17T12:00:00Z'),'after':('2026-12-24T10:43:34Z','2026-12-26T10:43:34Z')}
L=[json.loads(l) for l in open('/diagram/.git/l7r-lane/lane.jsonl') if '"check' in l]
B=[(p(d['t0']),p(d['t1']),d) for d in map(json.loads,open('/tmp/standalone-s1934-tier.jsonl')) if d['step']=='build']
sn={d['id']:d for d in L if d['event']=='snapshot'}
for n,(A,Z) in W.items():
    A,Z=p(A),p(Z);v=[]
    for d in L:
        if d['event']!='run' or not A<=p(d['utc'])<Z: continue
        a,z=p(d['utc'])-d['minutes']*60-5,p(d['utc'])+5
        b=[x for x in B if a<=x[0]<z]
        if any((x[2].get('compiled')or 0)>0 for x in b):v.append(sum(x[1]-x[0] for x in b)/60)
    open(f'/tmp/standalone-s1934-{n}.txt','w').write(' '.join(f'{x:.2f}' for x in v));print(n,len(v),sum(v))
