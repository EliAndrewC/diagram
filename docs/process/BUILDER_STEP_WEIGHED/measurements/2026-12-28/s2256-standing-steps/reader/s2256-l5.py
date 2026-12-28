import json,glob,collections
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
S="decide guard-messages task-add wait-reply plan-section plan-delta switches hooks-test builder-next".split()
ph=collections.defaultdict(lambda:[0,0.,0]); ev=collections.defaultdict(list); keys=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"make' not in l: continue
    try:v=json.loads(l)
    except: continue
    m=v.get('make')
    if m not in S or (v.get('t1') or v.get('t',''))[:10] not in('2026-12-26','2026-12-27'): continue
    if v['ev']=='Phase':
      a=ph[m,v['step']]; a[0]+=1; a[1]+=p(v['t1'])-p(v['t0']); a[2]+=bool(v.get('code',v.get('rc',0)))
    else:
      ev[m,v['ev'],'multi' if v.get('makes') else 'alone'].append(v.get('ms',0)/1000)
      keys.update((m,k) for k in v)
for k,a in sorted(ph.items()): print(k,a[0],round(a[1]/60,1),'min red',a[2])
for k,a in sorted(ev.items()):
  a.sort(); print(k,len(a),'sum min',round(sum(a)/60,1),'median s',a[len(a)//2],'p90',a[int(len(a)*.9)])
print(sorted(k for k in keys if k[1] in('rc','code','err','error','agent','agent_type','bg')))
