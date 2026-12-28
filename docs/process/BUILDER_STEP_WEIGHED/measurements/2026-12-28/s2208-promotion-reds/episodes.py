import json,sys,collections
A,B=sys.argv[1:3]
ev=[]
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    try:d=json.loads(l)
    except: continue
    if d.get('tier')=='check' and A<=d.get('utc','')<B: ev.append(d)
reds=[d['id'] for d in ev if d.get('event')=='run' and not d.get('prefix') and d.get('code')]
reds=list(dict.fromkeys(reds))
from datetime import datetime as D
t=lambda s:D.fromisoformat(s.replace('Z','+00:00'))
for r in reds:
    e=[d for d in ev if d.get('id')==r]
    w=[d for d in e if d['event']=='run' and not d.get('prefix') and d.get('code')][0]
    i=ev.index(w)
    mv=next((d for d in ev[i:] if d['event']=='moved'),None)
    held=(t(mv['utc'])-t(w['utc'])).total_seconds()/60 if mv else -1
    s=[]
    for d in ev[ev.index(w)+1:]:
        if d.get('id')!=r: continue
        x=d['event']
        if x=='run': x='p%s=%s'%(d.get('prefix') or 'W',d.get('code'))
        elif x=='probe': x='dev=%s'%d.get('code')
        elif x=='attribute': x='attr:%s'%d.get('how')
        elif x=='recheck': x='tip=%s'%d.get('code')
        elif x=='test-again': x='again:%s'%('ok' if d.get('passed') else 'RED')
        elif x=='owed': x='owed:%s'%d.get('why')
        if not s or s[-1]!=x: s.append(x)
    print(r,w['utc'][5:16],'+'.join(w.get('red') or []),'min=%.1f'%(w.get('minutes') or 0),'held=%.0f'%held,'moved_by=%s'%(mv or {}).get('id'),' '.join(s)[:230])
