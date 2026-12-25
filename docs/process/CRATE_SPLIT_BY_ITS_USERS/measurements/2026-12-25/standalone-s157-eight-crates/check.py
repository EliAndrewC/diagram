# S157: the replay's crates against the count each build logged
import sys,os,pickle,time,statistics as st,collections as C
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from replay import *
sys.setrecursionlimit(9999)
t=time.time(); w=World('/diagram/.worktrees/b5','/diagram/.git',os.path.expanduser('~/.claude/jobs/dee7e504/tmp/ttt-1225/phase.jsonl'),'2026-12-22')
print('loaded',time.time()-t,len(w.B),w.gone, 'min',sum(b['min'] for b in w.B))
r=replay(w,{}); print('replayed',time.time()-t)
e=[(b['compiled'],x[1]) for b,x in zip(w.B,r) if b['compiled']]
print('n',len(e),'logged',sum(a for a,_ in e),'pred',sum(b for _,b in e),'median diff',st.median(a-b for a,b in e),'within3',sum(abs(a-b)<=3 for a,b in e))
print('modeled s',sum(x[0] for x in r))
for lo,hi in ((1,1),(2,3),(4,15),(16,99)):
    z=[(b['compiled'],x[1],b['min']) for b,x in zip(w.B,r) if b['compiled'] and lo<=b['compiled']<=hi]
    print(lo,hi,len(z),'log',sum(a for a,_,_ in z),'pred',sum(q for _,q,_ in z),'min',round(sum(q for _,_,q in z)),'pred median',st.median(q for _,q,_ in z))
print('zero',sum(b['compiled']==0 for b in w.B),'none',sum(b['compiled'] is None for b in w.B),'min',round(sum(b['min'] for b in w.B if b['compiled'] is None)))
print(C.Counter(b['day'] for b in w.B), {d:round(sum(b['min'] for b in w.B if b['day']==d)) for d in {b['day'] for b in w.B}})
