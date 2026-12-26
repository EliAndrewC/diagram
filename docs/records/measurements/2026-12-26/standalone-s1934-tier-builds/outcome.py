import json,collections,subprocess,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W={'before':('2026-12-15T12:00:00Z','2026-12-17T12:00:00Z'),'after':('2026-12-24T10:43:34Z','2026-12-26T10:43:34Z')}
L=[json.loads(l) for l in open('/diagram/.git/l7r-lane/lane.jsonl') if '"check' in l]
R=[json.loads(l) for l in open('/tmp/standalone-s1934-tier.jsonl')]
B=[(p(d['t0']),p(d['t1']),d) for d in R if d['step']=='build']
def rust(cs):
    out=subprocess.run(['git','-C','/diagram/.worktrees/light1','log','--no-walk','--stdin','--format=@%H%x09%s','--name-only'],input='\n'.join(cs),capture_output=True,text=True).stdout
    n=0;nr=0
    for b in out.split('@')[1:]:
        f=b.split('\n')[1:];n+=1;nr+=any(x.endswith('.rs') for x in f)
    return n,nr
for n,(A,Z) in W.items():
    A,Z=p(A),p(Z)
    ch=sorted({c for d in L if d['event']=='snapshot' and A<=p(d['utc'])<Z for c in d.get('changes')or[]})
    k=rust(ch);b=[x for x in B if A<=x[0]<Z];w=sum(x[1]-x[0] for x in b)/60
    print(n,'changes found',k[0],'of',len(ch),'touching .rs',k[1],'build min',round(w),'per .rs change',round(w/k[1],2))
    runs=[(p(d['utc'])-d['minutes']*60-5,p(d['utc'])+5,d) for d in L if d['event']=='run' and A<=p(d['utc'])<Z]
    ids=collections.Counter();o=collections.Counter();oc=collections.Counter()
    fst=set()
    for a,z,d in sorted(runs,key=lambda x:x[0]):
        m=sum(x[1]-x[0] for x in b if a<=x[0]<z)/60
        k='red' if d['code'] else 'green'
        k+=' again' if d['id'] in fst else ' first'
        fst.add(d['id']);o[k]+=m;oc[k]+=1
    print('  by outcome',{k:(oc[k],round(v,1)) for k,v in o.items()})
    un=[x for x in b if not any(a<=x[0]<z for a,z,_ in runs)]
    e=collections.Counter()
    for x in un:
        q=[d for d in L if d['utc']<=x[2]['t0'] and d.get('tier')=='check'][-1] if x[1]-x[0]>20 else None
        if q:e[q['event']]+=(x[1]-x[0])/60
    print('  unplaced',round(sum(x[1]-x[0] for x in un)/60,1),'after event',e.most_common(6))
