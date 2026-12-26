# how the builders' first minutes and their report go, over the hand-ins under ten code lines: bytes of rules read before the first code edit, minutes to it, minutes after the hand-in
import json,re,glob,os
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[r for r in json.load(open('/tmp/claude-m580.json')) if r['code'] and 0<r['n']<10 and r['m'] is not None]
a=[];z=[];rul=[]
for r in R:
    t=r['tree'].split('/')[-1];A,B=f(r['take']),f(r['utc']);best=None
    for p in glob.glob(f'/home/agent/.claude/projects/-diagram--worktrees-{t}/*.jsonl'):
        if os.path.getmtime(p)<A: continue
        L=[json.loads(l) for l in open(p) if '"timestamp"' in l]
        L=[d for d in L if d.get('type') in('user','assistant')]
        if L and A-30<=f(L[0]['timestamp'])<=B: best=L
    if not best: continue
    calls={};rb=0;ed=None;last=None
    for d in best:
        ts=f(d['timestamp']);last=ts;c=d['message']['content'];c=c if isinstance(c,list) else []
        for b in c:
            if b['type']=='tool_use':
                i=json.dumps(b['input']);calls[b['id']]=i
                if ed is None and (b['name'] in('Edit','Write') and re.search(r'\.(rs|sh)"',i) or b['name']=='Bash' and re.search(r'(sed -i|perl -0?p?i|\.write\()',i)): ed=ts
            if b['type']=='tool_result' and 'builder/common' in calls.get(b['tool_use_id'],''):
                s=b.get('content');rb+=len(s if isinstance(s,str) else ''.join(x.get('text','') for x in (s or [])))
    if ed: a.append((ed-f(best[0]['timestamp']))/60)
    z.append((last-B)/60);rul.append(rb)
m=lambda v:sorted(v)[len(v)//2]
print(len(rul),'builders; to first edit median',round(m(a),1),'; after the hand-in',round(m(z),1),'; rule bytes read',m(rul))
