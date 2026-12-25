# S157: each dependency on one of the eight dropped alone: the minutes it would spare, and how few names it rests on
import sys,os,time,collections as C,multiprocessing as mp
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import replay as R; from replay import *
sys.setrecursionlimit(9999); g0=R.graph; W=base=None
def one(e):
    def g(w,cut):
        x=g0(w,cut); x[1][e[0]]=x[1][e[0]]-{e[1]}; return x
    R.graph=g; v=saved(W,base,replay(W,{}))[0]; R.graph=g0; return v,e
if __name__=='__main__':
    W=World('/diagram/.worktrees/b5','/diagram/.git',os.path.expanduser('~/.claude/jobs/dee7e504/tmp/ttt-1225/phase.jsonl'),'2026-12-22')
    base=replay(W,{}); _,dep,_,_,why=g0(W,{})
    E=[(a,b) for a in dep for b in dep[a] if b in EIGHT and any(a in dep[z] for z in dep)]
    with mp.get_context('fork').Pool(5) as p: rows=sorted(p.imap_unordered(one,E),reverse=True)
    for v,(a,b) in rows[:45]:
        it=C.Counter((g.removesuffix('.rs'),i) for f,g,i in why[a,b]); print(f'{v:6.0f} min  {a} -> {b}: {len(it)} names of {len({g for g,_ in it})} files:',' '.join(f'{g}::{i}' for g,i in list(it)[:9]))
