import sys,statistics as S,collections
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));sys.dont_write_bytecode=True
import after_failure as A
lane,red,tips,sub,hand=A.load()
sec=A.sec
L=[r for r in lane if r['event'] not in('lock-wait','lock-waited','rebuild','rebuilt','move','promoted','direct','kept')]
g=collections.defaultdict(list)
for a,b in zip(L,L[1:]):
    st=sec(b['utc'])-60*b.get('minutes',0) if b['event'] in('run','probe','recheck') and ('minutes' in b) else sec(b['utc'])
    n=lambda r:r['event']+('-red' if r['event']=='run' and r['code'] and not r.get('prefix') else '')+('-p'if r.get('prefix') else '')
    if a['event']=='run' and not a.get('prefix') and not a['code']:continue
    g[n(a)+' > '+n(b)].append((max(0,st-sec(a['utc'])),b.get('id')or b.get('batch')))
for k,v in sorted(g.items(),key=lambda x:-sum(y[0] for y in x[1]))[:24]:
    x=[y[0] for y in v];print(f"{k:34}{len(v):4} sum {sum(x)/60:7.1f} min  median {S.median(x):6.0f} s max {max(v)}")
