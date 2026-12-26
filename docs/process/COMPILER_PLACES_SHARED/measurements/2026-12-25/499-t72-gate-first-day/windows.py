# waits, seconds and what the others lost, per window
import json,statistics as st,collections,math,importlib.util,re,os,subprocess
from datetime import datetime
def T(s): return datetime.fromisoformat(s+'+00:00').timestamp()
R=json.load(open('/tmp/499-t72-logs/rows.json'))
COMP=('build','check','lint','lint-fix','prewarm','tool-build','cover-build','guard-cases')
bt=lambda d:re.search(r'/\.worktrees/b\d+$',d.get('clone',''))
wins={'before 12-20 whole':('2026-12-20T00:00:00','2026-12-21T00:00:00'),
 'before 12-20 02:03-15:21':('2026-12-20T02:03:12','2026-12-20T15:21:00'),
 'trial day':('2026-12-21T02:03:12','2026-12-22T02:03:12'),
 'trial, gate builds ran 02:03-15:21':('2026-12-21T02:03:12','2026-12-21T15:21:00'),
 'kept tools 12-24T02:43 on':('2026-12-24T02:43:35','2026-12-25T13:20:00')}
W=[d for d in R if d['step']=='slot-wait' and bt(d)]
TB=[d for d in R if d['step']=='tool-build' and bt(d)]
C=[d for d in R if d['step'] in COMP and bt(d)]
byc=collections.defaultdict(list)
for w in W: byc[w['clone']].append(w); w['for']=None
for d in TB:
    c=[w for w in byc[d['clone']] if -1<=d['a']-w['b']<=5]
    d['w']=min(c,key=lambda w:abs(d['a']-w['b'])) if c else None
    if d['w']: d['w']['for']=d['name']
dur=lambda d:d['b']-d['a']
def q(x,p): x=sorted(x); return x[min(len(x)-1,int(p*len(x)))] if x else float('nan')
def line(n,x): print('  %-34s n %4d  sum %7.0f  mean %5.0f  median %5.0f  p90 %5.0f'%(n,len(x),sum(x),sum(x)/len(x) if x else 0,st.median(x) if x else 0,q(x,.9)))
for n,(a,b) in wins.items():
    a,b=T(a),T(b); I=lambda d:a<=d['a']<b
    print(n)
    kinds={'l7r-gate':lambda x:x=='l7r-gate','area programs':lambda x:x.startswith('l7r-gate-'),'l7r-guard':lambda x:x=='l7r-guard','l7r-rust':lambda x:x=='l7r-rust'}
    for k,f in kinds.items():
        s=[d for d in TB if I(d) and f(d['name'])]
        if s: line(k+' cargo s',[dur(d) for d in s]); line(k+' wait s (0 if no line)',[dur(d['w']) if d['w'] else 0 for d in s])
        l=[d['tokens_lent'] for d in s if d.get('tokens_lent') is not None]
        if l: print('   lent at most: n',len(l),'mean %.1f median %s'%(st.mean(l),st.median(l)))
    for s in ('build','lint','lint-fix','prewarm'): line(s+' s',[dur(d) for d in C if I(d) and d['step']==s])
    line('waits not a tool build',[dur(w) for w in W if I(w) and not w['for']])
    gw=[d['w'] for d in TB if I(d) and d['name']=='l7r-gate' and d['w']]
    ov=sum(max(0,min(g['b'],w['b'])-max(g['a'],w['a'])) for g in gw for w in W if w['clone']!=g['clone'] and w['for']!='l7r-gate')
    print('   other builder-tree waits overlapping a gate wait: %.0f s'%ov,'of',round(sum(dur(w) for w in W if I(w) and w['for']!='l7r-gate')))
    # company of each gate build
    al=[d for d in R if d['step'] in COMP and d['b']>a and d['a']<b]
    co=[(sum(max(0,min(d['b'],o['b'])-max(d['a'],o['a'])) for o in al if o['clone']!=d['clone'])/max(dur(d),1),dur(d)) for d in TB if I(d) and d['name']=='l7r-gate']
    if co: print('   other compiles beside a gate build: median %.1f'%st.median(x for x,_ in co)); 
    for lo,hi in ((0,2),(2,4),(4,99)):
        x=[s for c,s in co if lo<=c<hi]
        if x: line('gate s, %d-%d others'%(lo,hi),x)
