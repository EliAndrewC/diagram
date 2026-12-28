import json,glob,collections
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=collections.defaultdict(list);first={};conf=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"Phase"' in l and '"hand-in"' in l:
      try:v=json.loads(l)
      except Exception:continue
      if v.get('src')!='hand-in':continue
      d=v['t1'][:10];first[v['step']]=min(first.get(v['step'],'9'),d)
      if v.get('make')=='builder-done' and d in('2026-12-26','2026-12-27') and v['step'] in('found','ready','end'):R[v.get('clone')].append(v)
print('first line of',{k:first.get(k) for k in('end','direct','found')})
g=[]
for vs in R.values():
  vs.sort(key=lambda v:v['t1'])
  for a,b in zip(vs,vs[1:]):
    if a['step']=='found' and b['step']=='ready': g.append(max(0,p(b['t0'])-p(a['t1'])))
g.sort();print('found->ready gap: runs',len(g),'sum min %.1f median %.2f p90 %.2f'%(sum(g)/60,g[len(g)//2],g[int(.9*len(g))]))
D=collections.Counter()
import re
for l in open('/diagram/.git/builder-pool.log',errors='replace'):
  if 'hand-in-conflict' in l:
    m=re.search(r'20\d\d-\d\d-\d\d',l);D[m.group(0) if m else l[:200]]+=1
print(sorted(D.items())[-8:])
