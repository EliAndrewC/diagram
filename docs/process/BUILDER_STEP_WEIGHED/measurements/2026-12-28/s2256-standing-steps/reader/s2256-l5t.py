import json,glob,re,os,collections,pickle
S="decide guard-messages task-add wait-reply plan-section plan-delta switches hooks-test builder-next".split()
rx={s:re.compile(r'\bmake\s+(?:-s\s+)?'+s+r'\b') for s in S}
calls={};out=[]
for f in glob.glob('/home/agent/.claude/projects/**/*.jsonl',recursive=True):
  if os.path.getmtime(f)<1798243200-86400*0: 
    if os.path.getmtime(f)<1798200000: continue
  pend={};role=None
  for l in open(f,errors='replace'):
    if role is None and '"type":"user"' in l:
      role='builder' if ('KIND=' in l and 'builder' in l[:6000]) else 'other'
    if '"tool_use"' not in l and '"tool_result"' not in l: continue
    try:v=json.loads(l)
    except:continue
    ts=v.get('timestamp','')
    c=(v.get('message') or {}).get('content')
    if not isinstance(c,list): continue
    for b in c:
      if b.get('type')=='tool_use' and b.get('name')=='Bash':
        cmd=b['input'].get('command','')
        hit=[s for s in S if rx[s].search(cmd)]
        if hit: pend[b['id']]=(ts,hit,cmd)
      elif b.get('type')=='tool_result' and b.get('tool_use_id') in pend:
        t,h,cmd=pend.pop(b['tool_use_id'])
        x=b.get('content'); x=x if isinstance(x,str) else '\n'.join(y.get('text','') for y in x or [])
        if t[:10] in('2026-12-26','2026-12-27'): out.append(dict(f=f,role=role,t=t,t2=ts,hit=h,cmd=cmd,out=x,err=b.get('is_error')))
seen=set();o2=[]
for o in out:
  k=(o['t'],o['cmd'])
  if k in seen: continue
  seen.add(k);o2.append(o)
pickle.dump(o2,open('/tmp/s2256-l5.pkl','wb'))
print(collections.Counter((h,o['role'],bool(o['err'])) for o in o2 for h in o['hit']))
