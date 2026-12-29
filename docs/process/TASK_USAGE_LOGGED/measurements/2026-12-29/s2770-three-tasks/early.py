# starts made before the time or landing the task's own last builder named, from the lane's log; each with its price and what became of it
import json,re,collections as C,os
import os; W=os.environ['OUT']+'/'
R=[json.loads(l) for l in open(W+'runs.jsonl')]
runs=C.defaultdict(list)
for r in R:
    if r['who']=='builder' and r['task']: runs[' '.join(r['task'][:2])].append(r)
hold={};n=C.Counter();out=[];early=[]
L=[]
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    if '"run-early"' in l or '"run-dispatch"' in l or '"tick"' in l:
        try:d=json.loads(l)
        except ValueError:continue
        if d.get('utc','')>='2026-12-27T16:00':L.append(d)
for d in L:
    t=d.get('task')
    if d.get('move')=='run-early': hold[t]=d; early.append(d)
    elif d.get('move')=='run-dispatch' and t in hold:
        h=hold.pop(t)
        n['started again']+=1
        if h.get('until','')>d['utc']:
            x=[r for r in runs[t] if abs(__import__('datetime').datetime.fromisoformat(r['t0']+'+00:00').timestamp()-__import__('datetime').datetime.fromisoformat(d['utc'].replace('Z','+00:00')).timestamp())<900 ]
            out.append((d['utc'],t,h['until'],h['reads'],round(sum(r['price'] for r in x[:1])/1e3),re.sub(r'\s+',' ',x[0]['last'])[:140] if x else ''))
print('run-early holds',len(early),dict(n),'before their time',len(out),'k',sum(o[4] for o in out))
for o in out: print(o)
