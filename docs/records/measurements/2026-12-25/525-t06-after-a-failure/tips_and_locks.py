import sys,bisect,statistics as S,collections
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));sys.dont_write_bytecode=True
import after_failure as A
lane,red,tips,sub,hand=A.load();sec=A.sec
at=[t for t,_ in tips]
rc=[r for r in lane if r['event']=='recheck'];print('rechecks',len(rc),'green',sum(r['code']==0 for r in rc),'minutes',round(sum(r['minutes'] for r in rc),1),'median',S.median(r['minutes'] for r in rc))
print(collections.Counter(' '.join(c['target'].split()[:1])+(' ONLY' if 'ONLY' in c['target'] else '') for r in rc for c in r['checks']))
L=[r for r in lane if r['event'] in('snapshot','moved','stop','start','restart','run','eject')]
v=[]
for a,b in zip(L,L[1:]):
    if a['event']=='moved' and not a.get('prefix') and b['event']=='snapshot':
        # the first arrival on staging after the snapshot before was cut
        p=next(r for r in reversed(lane[:lane.index(a)]) if r['event']=='snapshot')
        k=bisect.bisect_right(at,sec(p['utc']))
        came=at[k] if k<len(at) else 9e18
        v.append((sec(b['utc'])-max(sec(a['utc']),came),b['id'],len(b['changes'])))
v=[x for x in v if x[0]>=0]
x=sorted(y[0] for y in v);print('green to next snapshot, from the first arrival:',len(x),'sum',round(sum(x)/60,1),'median',S.median(x),'p90',x[int(.9*len(x))],'max',max(v))
w=[r for r in lane if r['event']=='lock-waited'];own=[r for r in w if '/l7r-cargo-target/b' in r['lock']]
print('lock-waited',len(w),'on a builder tree',len(own),round(sum(r['seconds'] for r in own)/60,1),'min; others',[(r['lock'][-60:],r['seconds'],r['utc']) for r in w if r not in own])
