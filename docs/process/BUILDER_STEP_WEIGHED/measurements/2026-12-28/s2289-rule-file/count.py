# Briefs a day, and what the rule file each names said, read from the builders' transcripts: a tool result that holds the file's heading.
# Then the seconds from each call that names the rule file, the placement checklist or the field, up to the first edit, to the next turn.
import json,glob,re,sys,collections,os
from datetime import datetime
ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=collections.defaultdict(lambda:collections.defaultdict(lambda:[0,0,0.0]))
gap=collections.defaultdict(list)
seen=set()
for f in glob.glob(os.path.expanduser('~/.claude/projects/-diagram*/**/*.jsonl'),recursive=True):
  if os.path.getmtime(f)<ts('2026-12-26T00:00:00Z'): continue
  rows=[]
  for l in open(f,errors='replace'):
    try: v=json.loads(l)
    except: continue
    if v.get('type') in('user','assistant') and v.get('timestamp'): rows.append(v)
    if len(rows)>150: break
  if not rows: continue
  first=next((r for r in rows if r['type']=='user'),None)
  if not first: continue
  b=json.dumps(first.get('message',{}).get('content',''))
  m=re.search(r'BUILDER-BRIEF ([^\n\\]+?)(?: KIND|\\n)',b)
  if not m: continue
  day=first['timestamp'][:10]
  k=(m[1],first['timestamp'])
  if k in seen: continue
  seen.add(k)
  a=next((r for r in rows if r['type']=='assistant'),None)
  if a: gap[day].append(ts(a['timestamp'])-ts(first['timestamp']))
  rule='RULE: read' in b
  kind='no line'; secs=0.0; calls=0; ids={}
  if rule:
    kind='unread'
    for r in rows:
      c=r['message'].get('content')
      if not isinstance(c,list): continue
      stop=False
      for x in c:
        if x.get('type')=='tool_use':
          s=json.dumps(x['input'])
          if x['name'] in('Edit','Write') and 'rule' not in s: stop=True
          if re.search(r'task-rules|-rule\.md|placement-checklist|rule-confirmed|rule: (serves|changes|adds|none)',s): ids[x['id']]=ts(r['timestamp'])
        if x.get('type')=='tool_result':
          t=json.dumps(x.get('content'))
          if 'its process rule' in t and kind=='unread':
            kind=('its own rule changed' if re.search(r'has other words; |is on the card no longer|stands on the card, and did not',t) else 'a rule added near' if re.search(r'rules added to|its files cite, added since',t) else 'history alone') if re.search('CHANGED SINCE (THE TASK|ITS RULE)',t) else 'nothing changed' if 'Nothing of it has changed' in t else 'asks unsettled or unread' if re.search('is unsettled|cannot be read',t) else 'rule alone'
          if x['tool_use_id'] in ids:
            secs+=ts(r['timestamp'])-ids[x['tool_use_id']]; calls+=1
            # the turn that reads the reply
            nxt=next((q for q in rows if q['type']=='assistant' and q['timestamp']>r['timestamp']),None)
            if nxt: secs+=ts(nxt['timestamp'])-ts(r['timestamp'])
      if stop: break
  e=R[day][kind]; e[0]+=1; e[1]+=calls; e[2]+=secs
for d in sorted(R):
  g=sorted(gap[d]); print(d,'briefs',sum(e[0] for e in R[d].values()),'first turn: median %.1f s, sum %.0f min'%(g[len(g)//2],sum(min(x,60) for x in g)/60))
  for k,e in sorted(R[d].items()): print('   %-26s builders %4d calls %4d minutes %.1f'%(k,e[0],e[1],e[2]/60))
