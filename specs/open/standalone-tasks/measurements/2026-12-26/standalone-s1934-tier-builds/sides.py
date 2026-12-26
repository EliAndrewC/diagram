import json,collections,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[json.loads(l) for l in open('/tmp/standalone-s1934-tier.jsonl')]
for d in R:d['a'],d['b']=p(d['t0']),p(d['t1'])
def merged(iv):
    w=e=0
    for a,b in sorted(iv):
        if b>e: w+=b-max(a,e);e=b
    return w/60
W={'before':('2026-12-15T12:00:00Z','2026-12-17T12:00:00Z'),'after':('2026-12-24T10:43:34Z','2026-12-26T10:43:34Z')}
for n,(A,B) in W.items():
    A,B=p(A),p(B);r=[d for d in R if A<=d['a']<B]
    print(n,'lines',len(r),'build side',round(merged([(d['a'],d['b']) for d in r if d['step'] not in('test','suite','guard-cases')]),1))
    for s in sorted({d['step'] for d in r}):
        x=[d for d in r if d['step']==s];print('  ',s,len(x),'sum',round(sum(d['b']-d['a'] for d in x)/60,1),'wall',round(merged([(d['a'],d['b']) for d in x]),1))
    b=[d for d in r if d['step']=='build']
    print('   build compiled>0:',sum((d.get('compiled')or 0)>0 for d in b),'crates compiled',sum(d.get('compiled')or 0 for d in b),'runs(pid)',len({d.get('run') for d in b}),'exit codes',collections.Counter(d['code'] for d in b))
    # biggest builds
    for d in sorted(b,key=lambda d:d['a']-d['b'])[:6]: print('   ',d['t0'],round(d['b']-d['a']),d.get('compiled'),len(d['crates']),d.get('name'),d['clone'][-6:])
    # overlap wait inside build
    w=[d for d in r if d['step']=='slot-wait']
    inb=0
    for x in w:
        inb+=any(y.get('run')==x.get('run') and y['a']<=x['a']+.01 and y['b']>=x['b']-.01 for y in b)
    print('   waits inside a build line of the same run',inb,'of',len(w))
