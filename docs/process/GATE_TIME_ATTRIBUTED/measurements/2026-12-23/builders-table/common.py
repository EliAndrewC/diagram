import json,datetime,collections
def ts(s): return datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
L=[]
for l in open('/diagram/.git/builder-pool.log'):
    try:L.append(json.loads(l))
    except:pass
iv=[];op={}
for e in L:
    if e['utc']<'2026-12-23T12': continue
    t=e.get('tree','').split('/')[-1]; ev=e['event']
    if ev=='take': op[t]={'tree':t,'task':e['detail'],'start':ts(e['utc']),'end':None,'how':'running'}
    elif ev in('done','light-back','withdrawn','moot') and t in op: op[t]['how']=ev
    elif ev=='release' and t in op:
        o=op.pop(t);o['end']=ts(e['utc']); iv.append(o)
iv+=list(op.values())
NOW=ts('2026-12-23T22:10:00Z')
iv=[i for i in iv if (i['end'] or NOW)>=ts('2026-12-23T19:00:00Z')]
P=json.load(open('/home/agent/.claude/jobs/dee7e504/tmp/audit-compiles/phases.json'))
