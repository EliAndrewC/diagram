# S2151: the sampler's steps down by the reading behind each, the builder-hours they took, and what used the thing up at the step.
# Read-only. argv: the git common directory, the end (UTC, YYYY-MM-DDTHH:MM:SSZ).
import json,glob,sys,re,bisect,collections,statistics as st
from datetime import datetime
G=sys.argv[1];END=sys.argv[2]
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
def reason(w):
    # the reading a step is owed to: the ones a step still answers first (adjust.rs, Reason::ALL), then the retired ones
    if 'memory limit lowered' in w:return 'limit'
    if 'process slots:' in w:return 'slots'
    if 'another container (' in w:
        over=[float(c)>2 for c in re.findall(r'([\d.]+) cores',w)]
        if any(over):return 'other-cpu'
        if 'shared memory cap' not in w:return 'other-io (retired)'
    if 'shared memory cap' in w or 'memory reading' in w:return 'memory in use (retired)'
    if 'build-slot waits' in w:return 'slot waits (retired)'
    return 'host io (retired)'
GIVEN=(('memory step',('limit','memory in use (retired)')),('process-slot step',('slots',)),('busy-container step',('other-cpu','other-io (retired)')),
  ('host-io step',('host io (retired)',)),('slot-wait step',('slot waits (retired)',)))
R=[]
for l in open(G+'/l7r-lane/lane.jsonl'):
    if '"builders-auto"' in l:
        d=json.loads(l)
        if d['utc']<=END:R.append(d)
S=[]
for f in glob.glob(G+'/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f):
        d=json.loads(l)
        if d['utc']<=END:S.append((P(d['utc']),d))
S.sort(key=lambda x:x[0]);T=[s[0] for s in S]
# Builder-hours: each step down stands until a step up gives it back; one that names its reading gives back that one, else the oldest.
out=[];done=[];gone=0
# What ends a step beside a step up: the sampler's own end (its count is read only while it lives) and a recorded count set by hand.
ends=[(P(l[:20]),None) for l in open(G+'/l7r-events/samples/sampler.log') if ' ended' in l[:60]]
hand=[]
for l in open(G+'/l7r-lane/lane.jsonl'):
    if '"knob":"builders"' in l:
        d=json.loads(l);hand.append((P(d['utc']),int(d['to'])))
E=sorted(ends+hand,key=lambda x:x[0]);prev=0
for d in R:
    t=P(d['utc']);n=int(d['to'])-int(d['from'])
    # the count the record steps from says how many were still out; the surplus ended at the first such event since the last step
    while len(out)>max(0,d['ceiling']-int(d['from'])):
        e=[x for x,_ in E if prev<x<=t];gone+=1;o=out.pop(0);o[1]=max(o[0],e[0] if e else t);done.append(o)
        if not e:print('no event ends a step out at',d['utc'])
    if n<0:
        for _ in range(-n):out.append([t,None,reason(d['why']),d])
    else:
        named=[r for w,r in GIVEN if w in d['why']]
        for _ in range(n):
            if not out:break
            i=next((i for i,o in enumerate(out) if named and o[2] in named[0]),0)
            o=out.pop(i);o[1]=t;done.append(o)
    prev=t
still=len(out)
for o in out:o[1]=P(END);done.append(o)
print('ended by the sampler\'s end or a count set by hand, not a step up:',gone)
print('steps',len(R),', down',sum(int(d['to'])<int(d['from']) for d in R))
print('still out',still,'; first and last record',R[0]['utc'],R[-1]['utc'])
print('\nreading | steps down | builder-hours | median min | longest min')
by=collections.defaultdict(list)
for a,b,r,_ in done:by[r].append((b-a)/60)
for r,v in sorted(by.items(),key=lambda x:-sum(x[1])):print(r,'|',len(v),'|',round(sum(v)/60,1),'|',round(st.median(v),1),'|',round(max(v),1))
print('all |',sum(map(len,by.values())),'|',round(sum(map(sum,by.values()))/60,1))
print('\nEach step of the three readings still in force: minutes; share of the samples meanwhile with as many trees held as the count left; at the step: slots, GiB, compilers, the top names (processes/threads) and each name\'s rise over its median in the ten minutes before')
top=lambda d:{p['comm']:(p['procs'],p['threads']) for p in d.get('pid_top') or []}
lead=collections.Counter();rise=collections.Counter()
for a,b,r,d in sorted(done,key=lambda x:x[0]):
    if 'retired' in r:continue
    line=[d['utc'],r,'%s->%s'%(d['from'],d['to']),round((b-a)/60,1)]
    if a<T[0]:print(*line,'no sample kept');continue
    w=[x for _,x in S[bisect.bisect_left(T,a):bisect.bisect_right(T,b)]]
    full=sum(len(x['held'])>=int(d['to']) for x in w)
    i=bisect.bisect_right(T,a+1)-1;x=S[i][1];h=[y for _,y in S[bisect.bisect_left(T,a-600):i]]
    line+=['full %d/%d'%(full,len(w)),(x.get('pids')or{}).get('current'),round(x['mem_use']['used']/2**30,1),'rustc %s'%x.get('rustc')]
    now=top(x);low=lambda y:min((v[1] for v in top(y).values()),default=0)
    # a name under the five named counts as the fifth name's threads, so its rise is the least it can be
    med={c:st.median([top(y).get(c,(0,low(y)))[1] for y in h]) if h else None for c in now}
    line+=[' '.join('%s %d/%d(%s)'%(c,*v,'?' if med[c] is None else '%+d'%(v[1]-med[c])) for c,v in now.items())]
    if r=='slots':
        lead[max(now,key=lambda c:now[c][1])]+=1;rise[max(now,key=lambda c:now[c][1]-med[c])]+=1
        after=[y['pids']['current']<=.7*y['pids']['max'] for _,y in S[i:] if y.get('pids')]
        line+=['back under 0.7 after %d s'%(T[i+after.index(True)]-T[i])]
    print(*line,sep=' | ')
print('\nslots: the largest name at the step',dict(lead),'; the largest rise',dict(rise))
o=[(d['pids']['current'],top(d).get('sccache',(0,0))[1]) for _,d in S if d['utc']>'2026-12-25T15' and (d.get('pids')or{}).get('current',0)>1433]
print('samples over 1,433 since the compiler cache, 2026-12-25T15Z:',len(o),'; still over without its threads:',sum(a-b>1433 for a,b in o))
print('\nProcess slots of the samples kept, by name: mean threads where it is among the five named, and share of samples')
tot=collections.Counter();n=collections.Counter();k=0
for _,d in S:
    if d.get('pid_top') and (d.get('pids')or{}).get('current',0)>1433:
        k+=1
        for c,(p,t) in top(d).items():tot[c]+=t;n[c]+=1
print('samples over 1,433 slots:',k)
for c,v in tot.most_common(12):print(c,'|',round(v/n[c]),'|',round(100*n[c]/k),'%')
per=[(top(d)['claude'][1]/top(d)['claude'][0]) for _,d in S if 'claude' in top(d)];print('threads a claude process, median',round(st.median(per),1))
per=[(top(d)['sort'][1]/top(d)['sort'][0]) for _,d in S if 'sort' in top(d)];print('threads a sort process, median',round(st.median(per),1))
per=[(top(d)['chrome-headless'][1]/5) for _,d in S if 'chrome-headless' in top(d)];print('chrome-headless threads, median over samples naming it',round(5*st.median(per)))
