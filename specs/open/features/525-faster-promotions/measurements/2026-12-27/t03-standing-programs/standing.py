import json,sys,collections,statistics as S
from datetime import datetime as D
P=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=[]
for l in sys.stdin:
    if '"src":"rust"' not in l: continue
    try:r=json.loads(l)
    except: continue
    if r.get('step') in('slot-tell','build','test','kept-read','check') and r['t0']>='2026-12-25':
        rows.append(r)
print(collections.Counter(r.get('clone') for r in rows).most_common(8), collections.Counter(r.get('make') for r in rows).most_common(6))
c=sys.argv[1]
rows=sorted((r for r in rows if r['clone']==c),key=lambda r:P(r['t0']))
runs=[];last=0
for r in rows:
    if r['step']=='kept-read' or P(r['t0'])-last>600 or not runs: runs.append([])
    runs[-1].append(r); last=max(last,P(r['t1']))
ask=[];out=[]
for run in runs:
    first={}
    for r in run:
        if r['step']=='slot-tell': first.setdefault(r['crates'][0],r['code'])
    st={k for k,v in first.items() if v==2}
    b=[r for r in run if r['step']=='build']
    comp=[r for r in b if r.get('compiled',0)>0]
    if not comp or not st: out.append((len(first),len(st),None)); continue
    t0=min(P(r['t0']) for r in comp)
    a=[P(r['t1'])-P(r['t0']) for r in b if len(r['crates'])==1 and r['crates'][0] in st]
    ts=[P(r['t0']) for r in run if r['step']=='test' and r['crates'][0] in st]
    ask+=a
    out.append((len(first),len(st),round(sum(a),1),[round((t-t0)/60,1) for t in sorted(ts)],round((max(P(r['t1']) for r in b)-t0)/60,1), run[0]['t0'][:16]))
print(len(runs),'runs; with a build and a standing crate:',sum(1 for o in out if o[2] is not None))
for o in out:
    if o[2] is not None: print(o)
if ask: print('ask s: n',len(ask),'med',S.median(ask),'max',max(ask))
g=[o for o in out if o[2] is not None]
w=[max(0,t) for o in g for t in o[3]]
f=[max(0,o[3][0]) for o in g if o[3]]
s=sorted(o[2] for o in g)
print('SUM span',g[0][5],g[-1][5],'runs',len(runs),'with',len(g),'| crates standing med',S.median(o[1] for o in g),'| ask total s med',S.median(s),'p90',s[int(.9*len(s))],'max',s[-3:],'over30',sum(x>30 for x in s),'| first standing test start min after first compile med',S.median(f),'mean',S.mean(f),'over1',sum(x>1 for x in f),'n',len(f))
