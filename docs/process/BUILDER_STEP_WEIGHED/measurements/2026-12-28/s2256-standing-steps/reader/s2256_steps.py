import json,glob,collections
D=collections.defaultdict(collections.Counter);C=collections.defaultdict(collections.Counter);S=collections.defaultdict(float)
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=('direct','slot-wait','slot-tell','slot-small','tool-build','build','test','format','tool-wait','lane-start','end','generate','page','render','resume','settle','apply','ready','found')
last={};durs=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"Phase"' not in l or 'builder-done' not in l: continue
    try:v=json.loads(l)
    except Exception:continue
    if v.get('make')!='builder-done':continue
    s=v['step'];d=v.get('t1','')[:10]
    if s in W:
      D[s][d]+=1; S[s,d]+=(p(v['t1'])-p(v['t0']))/60
      if d in('2026-12-26','2026-12-27'):C[s][v.get('rc',v.get('code',0))]+=1;durs[s].append(p(v['t1'])-p(v['t0']))
      last[s]=v
for s in W:
  print(s,{d:(n,round(S[s,d],1)) for d,n in sorted(D[s].items())[-9:]},'codes26-27',dict(C[s]))
  x=sorted(durs[s]); 
  if x: print('   median %.2f p95 %.2f max %.1f'%(x[len(x)//2],x[int(len(x)*.95)],x[-1]))
print(json.dumps(last.get('direct')),json.dumps(last.get('lane-start')))
