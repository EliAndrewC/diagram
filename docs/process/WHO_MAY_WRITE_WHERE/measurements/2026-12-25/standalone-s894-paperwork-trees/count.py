# S894: the session's filings, the document agents' commits, the lock collisions and the trees' lives, from extract.py's output.
# Usage: count.py <calls.jsonl>. T is the commit of 477 T656's paperwork trees.
import sys,json,re,collections as C,statistics as S,os
from datetime import datetime as DT
ts=lambda s:DT.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[json.loads(l) for l in open(sys.argv[1])]; R.sort(key=lambda r:r['t0'])
CO='/diagram/.worktrees/coordinator'
def coord(r):
    c=r['cmd']; other=re.search(r'/diagram/\.worktrees/(?!coordinator)|(cd|-C) /tmp|paperwork-',c)
    return not other and (r['cwd'].startswith(CO) or CO in c)
main=lambda r:r['file'].startswith('-diagram/') and '/subagents/' not in r['file']
DOC={'spec-cycle','spec-amend','verdict-apply','close-out-runner','tier-cycle','workflow-subagent'}
T=ts('2026-12-18T07:17:09Z')
print('kinds in coord tree',C.Counter(('after' if ts(r['t0'])>T else 'before',r['kind']) for r in R if coord(r) and not main(r)).most_common(24))
LOCK=re.compile(r'make [^\n;&|]*(file-staged|task-add|\btick\b|ledger-owed)')
COM=re.compile(r'git (-C \S+ )?commit')
for w,a in(('before',lambda t:t<=T),('after',lambda t:t>T)):
    X=[r for r in R if coord(r) and a(ts(r['t0']))]
    ses=[r for r in X if main(r) and LOCK.search(r['cmd'])]
    fg=[r for r in ses if not r['bg'] and 'moved to the background' not in r['res'] and 'running in background' not in r['res'][:300]]
    d=sorted(ts(r['t1'])-ts(r['t0']) for r in fg)
    q=lambda p:round(d[int(p*(len(d)-1))],1)
    docs=[r for r in X if r['kind'] in DOC and (LOCK.search(r['cmd']) or COM.search(r['cmd']))]
    ov=[];
    for r in fg:
        s,e=ts(r['t0']),ts(r['t1'])
        o=[min(e,ts(x['t1']))-s for x in docs if LOCK.search(x['cmd']) and ts(x['t0'])<s<ts(x['t1'])]
        if o: ov.append((r['t0'][5:19],round(max(o),1),round(e-s,1)))
    print(w,'session filings',len(ses),'foreground',len(fg),'median',q(.5),'p90',q(.9),'max',d[-1],'| doc agents commits/filings in coord',len(docs),C.Counter(r['kind'] for r in docs),'| overlapped',len(ov),'upper-bound wait s',round(sum(o[1] for o in ov),1),ov[:12])

OWN=lambda r:'paperwork-' in r['cmd'] or '/paperwork-' in r['cwd']
D=C.defaultdict(C.Counter)
for r in R:
    if r['kind'] in DOC and COM.search(r['cmd']):
        D[r['t0'][:10]]['own' if OWN(r) else 'coord' if coord(r) else 'other']+=1
print('doc agents commit calls by day'); [print(k,dict(D[k])) for k in sorted(D)]
print('who else ran in the coordinator tree at each collision')
W=['12-12T19:27:32','12-15T21:04:10','12-16T21:04:00','12-22T16:00:16','12-23T03:15:22','12-23T17:36:41','12-23T19:00:39','12-24T14:26:41','12-24T22:21:11']
for w in W:
    me=[r for r in R if r['t0'][5:19]==w and re.search('index.lock|held past',r['res'])][0]
    s0,e0=ts(me['t0'])-2,ts(me['t1'])
    print(w,me['kind'],[(x['kind'],'main' if main(x) else '',x['t0'][11:19],x['t1'][11:19],'bg' if x['bg'] else '',x['cmd'][-90:].replace(chr(10),' ')) for x in R if x is not me and coord(x) and ts(x['t0'])<e0 and (ts(x['t1'])>s0 or (x['bg'] and ts(x['t0'])>s0-400))])
print('--- totals')
import datetime
own=C.defaultdict(list)
for w,a in(('before',lambda t:t<=T),('after',lambda t:t>T)):
    X=[r for r in R if a(ts(r['t0'])) and r['kind'] in DOC and COM.search(r['cmd'])]
    print(w,'doc commits own/coord/other',C.Counter('own' if OWN(r) else 'coord' if coord(r) else 'other' for r in X))
    ses=[r for r in R if a(ts(r['t0'])) and coord(r) and main(r) and LOCK.search(r['cmd'])]
    fg=[r for r in ses if not r['bg'] and 'running in background' not in r['res'][:300]]
    span=(ts(ses[-1]['t0'])-ts(ses[0]['t0']))/86400
    print(w,'days',round(span,2),'filings/day',round(len(ses)/span),'fg minutes/day',round(sum(ts(r['t1'])-ts(r['t0']) for r in fg)/60/span,1),'bg share',round(1-len(fg)/len(ses),2))
last=[r['t0'] for r in R if r['kind'] in DOC and COM.search(r['cmd']) and coord(r)][-1]; print('last doc commit call in coord',last)
mk,dr={},{}
for r in R:
    for m in re.finditer(r"^paperwork-tree: \S+/paperwork-(\S+) made at staging's",r['res'],re.M): mk.setdefault(m[1],[]).append(ts(r['t0']))
    for m in re.finditer(r"^paperwork-tree: \S+/paperwork-(\S+) dropped",r['res'],re.M): dr.setdefault(m[1],[]).append((ts(r['t0']),r))
life=[];idle=[]
use=C.defaultdict(list)
for r in R:
    for n in set(re.findall(r'paperwork-([\w.-]+)',r['cmd']+' '+r['cwd'])): use[n].append(r)
for n,ds in dr.items():
    for t,r in ds:
        ms=[m for m in mk.get(n,[]) if m<t]
        if ms:
            life.append((t-max(ms))/3600)
            u=[ts(x['t1']) for x in use[n] if x is not r and max(ms)<ts(x['t1'])<t and not main(x)]
            if u: idle.append((t-max(u))/60)
q=lambda d,p:round(sorted(d)[int(p*(len(d)-1))],2)
nd=sum(len(v) for v in dr.values())
print('made seen',sum(len(set(v)) for v in mk.values()),'dropped seen',nd,'life h med/p90/max',len(life),q(life,.5),q(life,.9),max(life),'| last work to drop min',len(idle),q(idle,.5),q(idle,.9),max(idle),'over 60 min',sum(i>60 for i in idle))
rf=[r for r in R if re.search(r'^paperwork-tree: refused.*(holds|lacks|uncommitted)',r['res'],re.M)]
print('drop refusals for held work',len(rf)); [print(r['t0'][5:16],re.search(r'^paperwork-tree: refused.*',r['res'],re.M)[0][:260]) for r in rf]
ev=sorted([(m,1) for v in mk.values() for m in set(v)]+[(t,-1) for v in dr.values() for t,_ in v]); 
