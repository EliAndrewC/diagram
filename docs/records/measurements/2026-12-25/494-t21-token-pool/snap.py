# correctness-tier snapshots as 477 T694's table.sh reads them (check tree's build + tool-build Phase union), T700 an ancestor = after
import json,subprocess,sys
from datetime import datetime,timezone
S='/tmp/494-t21-w/';T700='4f0020e880'
def P(s):
    s=s.replace('Z','+00:00');return datetime.fromisoformat(s).timestamp()
ck=[json.loads(l) for l in open(S+'checks.jsonl')]
run={}
for c in ck:
    if c['event']=='run':run.setdefault(c['id'],c)
ph=[]
for l in open(S+'phases.jsonl',errors='replace'):
    if '/check"' not in l:continue
    try:d=json.loads(l)
    except Exception:continue
    if d.get('make')=='check-tier' and d.get('clone')=='/diagram/.worktrees/check' and d.get('step') in('build','tool-build','slot-wait'):
        ph.append((d['t0'],P(d['t0']),P(d['t1']),d['step'],d.get('compiled') or 0,len(d.get('crates') or [])))
ph=sorted(set(ph))
def union(v):
    t=0;e=0
    for a,b in sorted(v):
        if b>e:t+=b-max(a,e);e=b
    return t
print('id','t0','wall_min','side','compile_s','units_compiled','lines','tokwait_s',sep='\t')
for c in ck:
    if c['event']!='snapshot' or c['utc']<'2026-12-16T12' or c['id'] not in run:continue
    a=P(c['utc']);b=P(run[c['id']]['utc'])
    v=[x for x in ph if a<=x[1]<=b+1]
    bl=[x for x in v if x[3]!='slot-wait']
    side='after' if subprocess.run(['git','-C','/diagram/.worktrees/light2','merge-base','--is-ancestor',T700,c['snapshot']],stderr=subprocess.DEVNULL).returncode==0 else 'before'
    print(c['id'],c['utc'],run[c['id']]['minutes'],side,round(union([(x[1],x[2]) for x in bl])),sum(x[4] for x in bl),len(bl),round(union([(x[1],x[2]) for x in v if x[3]=='slot-wait'])),sep='\t')
