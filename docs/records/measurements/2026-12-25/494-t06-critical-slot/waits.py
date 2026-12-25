# usage: python3 -I waits.py - the correctness tier's slot-wait minutes a run, by window; reads the usage log's Phase lines and lane.jsonl
import json,collections,glob,sys,statistics as st
from datetime import datetime
G='/diagram/.git/'
def ts(s): return datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[('12-10..12-16 before','2026-12-10T00:00','2026-12-17T00:00'),
   ('12-10..T676','2026-12-10T00:00','2026-12-17T03:31'),
   ('12-16 12:00..T676','2026-12-16T12:00','2026-12-17T03:31'),
   ('T676..T706','2026-12-17T03:31','2026-12-17T11:38'),
   ('T706..T22','2026-12-17T11:38','2026-12-20T05:38'),
   ('T22..12-22','2026-12-20T05:38','2026-12-23T00:00'),
   ('T22..12-24 whole','2026-12-20T05:38','2026-12-25T00:00'),
   ('12-23, 12-24','2026-12-23T00:00','2026-12-25T00:00')]
if len(sys.argv)>1: W=[('%s'%d,'%sT00:00'%d,'%sT24'%d) for d in sys.argv[1:]]
runs=[];open_={}
for l in open(G+'l7r-lane/lane.jsonl'):
    try:d=json.loads(l)
    except: continue
    if d.get('tier')!='check' or d.get('utc','')<'2026-12-09T12': continue
    if d['event']=='run': runs.append((d['utc'],ts(d['utc'])-60*d['minutes'],ts(d['utc'])+1,d['id'],d['code']))
waits=[]
for l in open('/tmp/494-t06-check.jsonl'):
    if '"slot-wait"' not in l or 'worktrees/check"' not in l: continue
    d=json.loads(l)
    if d.get('make')!='check-tier' or d.get('scratch'): continue
    waits.append((d['t0'],ts(d['t0']),ts(d['t1']),'cargo' if 'crates' in d else 'tool'))
waits.sort(key=lambda w:w[1])
def union(iv):
    t=0;e=-1
    for a,b in sorted(iv):
        a=max(a,e)
        if b>a:t+=b-a;e=b
    return t
print('window | runs | run min | waits cargo n/min | waits tool n/min | longest s | waited wall min (union in run) | share of run | a run mean / median / p90 | runs waited | outside any run min')
for n,a,b in W:
    R=[r for r in runs if a<=r[0]<b]
    w=[x for x in waits if a<=x[0]<b]
    per=[];ins=0
    for r in R:
        iv=[(max(x[1],r[1]),min(x[2],r[2])) for x in waits if x[1]<r[2] and x[2]>r[1]]
        per.append(union(iv)/60)
    def s(k): 
        q=[x[2]-x[1] for x in w if x[3]==k]; return '%d/%.1f'%(len(q),sum(q)/60)
    out=union([(x[1],x[2]) for x in w])/60-sum(per)
    rm=sum((r[2]-1-r[1])/60 for r in R)
    p=sorted(per)
    print(n,'|',len(R),'| %.0f'%rm,'|',s('cargo'),'|',s('tool'),'| %.0f'%max([x[2]-x[1] for x in w]or[0]),'| %.1f'%sum(per),'| %.1f%%'%(100*sum(per)/max(rm,.1)),'| %.2f / %.2f / %.2f'%(sum(p)/len(p),st.median(p),p[int(.9*len(p))]),'|',sum(x>0 for x in p),'| %.1f'%out)
