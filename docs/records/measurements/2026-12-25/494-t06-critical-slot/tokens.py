# usage: python3 -I tokens.py - whose mark was the last on the two reserved tokens as each of the tier's waits began (holds.jsonl's Token lines)
import json,collections,os,bisect
from datetime import datetime
ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
D=os.path.expanduser('~/.cache/l7r-build-slots/')
T={'token-0':[],'token-1':[]};n=collections.Counter();first=None
for f in('holds.1.jsonl','holds.jsonl'):
    for l in open(D+f):
        if '"ev":"Token"' not in l: continue
        d=json.loads(l);n[d['token']]+=1;first=first or d['t0']
        if d['token'] in T:T[d['token']].append((ts(d['t0']),d['clone'].split('/')[-1],d.get('make'),d['pid']))
print('Token marks from',first,dict(n))
W=[]
for l in open('/tmp/494-t06-check.jsonl'):
    if '"slot-wait"' in l and 'worktrees/check"' in l:
        d=json.loads(l)
        if d.get('make')=='check-tier' and first<=d['t0']<'2026-12-25': W.append((ts(d['t0']),ts(d['t1']),d['t0'][:10]))
def who(k,t):
    v=T[k];i=bisect.bisect_right(v,(t,))-1
    if i<0:return '?'
    c=v[i][1];return 'tier' if c=='check' else 'lane' if c.startswith('lane') else 'refresh' if c in('coordinator','diagram') else 'builder'
c=collections.Counter();q=collections.Counter()
for a,b,_ in W:
    k=tuple(sorted((who('token-0',a),who('token-1',a))));c[k]+=(b-a)/60;q[k]+=1
print('waits',len(W),'min %.1f'%sum((b-a)/60 for a,b,_ in W))
for k,v in c.most_common():print(' + '.join(k),q[k],'%.1f'%v)
