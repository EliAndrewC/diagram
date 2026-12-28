import json,glob,collections
runs=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"Phase"' not in l or 'builder-done' not in l: continue
    try:v=json.loads(l)
    except Exception:continue
    if v.get('make')!='builder-done' or v.get('t1','')[:10] not in('2026-12-26','2026-12-27'):continue
    runs[v.get('clone'),v.get('run'),v.get('sid')].append(v)
why=collections.Counter();mins=collections.Counter()
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
none=0;conf=0
for k,vs in runs.items():
  vs.sort(key=lambda v:v['t1'])
  prev=[]
  for v in vs:
    if v['step']=='end':
      if v.get('code'):
        r=[x['step'] for x in prev if x.get('code')]
        s=r[0] if r else 'none:last='+(prev[-1]['step'] if prev else '-')
        why[s]+=1;mins[s]+=(p(v['t1'])-p(v['t0']))/60
      prev=[]
    else: prev.append(v)
for s,n in why.most_common():print(n,round(mins[s],1),s)
