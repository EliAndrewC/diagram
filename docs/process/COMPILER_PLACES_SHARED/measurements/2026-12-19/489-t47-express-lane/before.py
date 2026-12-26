# the task's two measures over rows.json's window: the pool trees' slot-wait minutes, and a one-crate test build's wall time, its waits in it
import json,sys
from datetime import datetime
S=sys.argv[1]; P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
rows=[r for r in json.load(open(S+'/rows.json')) if '/.worktrees/b' in (r.get('clone') or '') and r.get('t1')]
span=lambda r: P(r['t1'])-P(r['t0'])
print('slot-wait min %.0f'%(sum(span(r) for r in rows if r['step']=='slot-wait')/60),'in',sum(r['step']=='slot-wait' for r in rows),'waits,',len({r['clone'] for r in rows}),'trees')
for name,keep in (('rust-test',lambda r:r.get('make')=='rust-test'),('every make',lambda r:True)):
    x=sorted(span(r) for r in rows if r['step']=='build' and keep(r) and r.get('compiled') in(0,1) and len(r.get('crates') or [])==1)
    if x: print(name,'test builds of nothing or one crate',len(x),'wall s p50 %.1f p90 %.1f max %.0f'%(x[len(x)//2],x[int(.9*len(x))],x[-1]))
t=[r for r in rows if r['step']=='slot-tell']; b=[r for r in rows if r['step'] in('build','check')]
wrong=sum(any(q.get('crates')==r.get('crates') and q['clone']==r['clone'] and 0<=P(q['t0'])-P(r['t1'])<3 and (q.get('compiled') or 0)>1 for q in b) for r in t if r['code']==0)
print('told alone',sum(r['code']==0 for r in t),'of them compiled over one',wrong,'told nothing to compile',sum(r['code']==2 for r in t),'told wide',sum(r['code']==1 for r in t))
