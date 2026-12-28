import json,re,pickle,collections as C
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
o=pickle.load(open('/tmp/s2256-l5.pkl','rb'))
fs={a['f'] for a in o if a['role']=='builder' and 'wait-reply' in a['hit']}
gaps=[];btw=[];tot=C.Counter();after=C.Counter()
for f in fs:
  last=None;n=0;first=False;w=None
  for l in open(f,errors='replace'):
    if '"tool_use"' not in l: continue
    try:v=json.loads(l)
    except:continue
    if v.get('timestamp','')[:10] not in('2026-12-26','2026-12-27'): continue
    for b in (v.get('message') or {}).get('content') or []:
      if not isinstance(b,dict) or b.get('type')!='tool_use': continue
      t=p(v['timestamp']); c=str(b['input'].get('command',''))
      if b['name'] in('Agent','Task'): last=t;n=0;first=True
      elif re.search(r'make\s+(-s\s+)?wait-reply',c):
        if first: gaps.append(t-last);btw.append(n);first=False
        w=True
      else:
        n+=1
        if w: after['hand-in' if 'builder-done' in c else 'other']+=1;w=False
gaps.sort();btw.sort();k=len(gaps)
print('dispatches waited on',k,'gap median s',gaps[k//2],'<60s',sum(g<60 for g in gaps),'>300s',sum(g>300 for g in gaps),'tool calls between: none',btw.count(0),'median',btw[k//2],'after wait',after)
