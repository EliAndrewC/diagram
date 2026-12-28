# clock from the hand-in's `end` line to its `lane-start` line, and to the answer of the call (PostToolUse), by run
import json,collections
from datetime import datetime
sec=lambda s: datetime.fromisoformat(s.replace("Z","+00:00")).timestamp()
R=collections.defaultdict(dict); post=collections.defaultdict(list)
for l in open('/diagram/.git/l7r-events/standalone-tasks.jsonl'):
    if 'builder-done' not in l: continue
    r=json.loads(l)
    if r['t']<'2026-12-28T04': continue
    if r['ev']=='Phase' and r.get('make')=='builder-done':
        d=R[r.get('task'),r['run']]
        if r['step']=='end': d['end']=sec(r['t1']); d['code']=r['code']; d['all']=sec(r['t1'])-sec(r['t0'])
        if r['step']=='lane-start': d['ls0']=sec(r['t0']); d['ls1']=sec(r['t1'])
    elif r['ev']=='PostToolUse': post[r.get('task')].append(sec(r['t']))
x=[];y=[];per={}
for (t,_),d in R.items():
    if 'end' in d and 'ls0' in d and d['ls0']>=d['end']:
        x.append(d['ls0']-d['end']); p=[q for q in post[t] if q>=d['ls1']]
        z=(round(d['all'],1),round(x[-1],1),round(min(p)-d['ls1'],1) if p else None)
        if z[2] is not None: y.append(z[2])
        per[t]=z
x.sort();y.sort();print(len(x),'hand-ins; end to lane-start: median',x[len(x)//2],'p90',x[int(len(x)*.9)],'sum min',sum(x)/60,'; lane-start to answer median',y[len(y)//2])
for t in 'S1404 S1494 S1503 S2239 S2249 S1921 S2308 S1988 S2001'.split(): print(t,'(steps, end to lane-start, to the answer)',per.get(t))
