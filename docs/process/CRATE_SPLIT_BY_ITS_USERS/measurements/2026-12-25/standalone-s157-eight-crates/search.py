# S157: for each of the eight crates, the ceiling (every knot of files a crate) and the best two-way cut found by climbing.
import sys,os,time,collections as C,multiprocessing as mp
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from replay import *
sys.setrecursionlimit(9999)
def knots(w,c):
    fs=[f for f in w.files[c] if not is_test(f) and f!='lib.rs' and not f.startswith('testkit')]
    g={f:{h for a,h,i in w.refs[c,f] if a==c and h in fs and h!=f} for f in fs}
    # a parent module and its children stay together only where they name each other
    idx,low,st,on,out={}, {}, [], set(), []
    def go(v):
        idx[v]=low[v]=len(idx); st.append(v); on.add(v)
        for u in g[v]:
            if u not in idx: go(u); low[v]=min(low[v],low[u])
            elif u in on: low[v]=min(low[v],idx[u])
        if low[v]==idx[v]:
            k=set()
            while True:
                u=st.pop(); on.discard(u); k.add(u)
                if u==v: break
            out.append(frozenset(k))
    for f in fs:
        if f not in idx: go(f)
    of={f:i for i,k in enumerate(out) for f in k}
    down={i:{of[h] for f in k for h in g[f]}-{i} for i,k in enumerate(out)}
    return out,down
def close(s,d):
    s=set(s); st=list(s)
    while st:
        for y in d[st.pop()]:
            if y not in s: s.add(y); st.append(y)
    return s
W=None
def one(a):
    c,base,mode=a; w=W; ks,down=knots(w,c); up=C.defaultdict(set)
    for i,d in down.items():
        for j in d: up[j].add(i)
    ln=lambda s: sum(w.lib[c,f] for i in s for f in ks[i])
    ev=lambda s: saved(w,base,replay(w,{c:{c+'_above':{f for i in s for f in ks[i]}}}))[0]
    if mode=='free':                              # the same, a new crate's fixed 0.95 s left out: the most any cut could spare
        import replay as R; old=R.sec; R.sec=lambda x,n: old(x,n)-(0.95 if x in EIGHT else 0)
        b0=replay(w,{}); cut={c:{f'{c}_{i}':k for i,k in enumerate(ks)}}; v=saved(w,b0,replay(w,cut))[0]; R.sec=old
        return c,'free',round(v)
    if mode=='ceiling':
        cut={c:{f'{c}_{i}':k for i,k in enumerate(ks)}}
        return c,'ceiling',len(ks),round(saved(w,base,replay(w,cut))[0]),max(ln([i]) for i in range(len(ks)))
    # climb: `s` is what goes above, closed upward; a step moves one knot up (with all above it) or down (with all below it)
    tot=ln(range(len(ks))); best=(0,frozenset()); seen={}; cur=frozenset(); val=0
    t0=time.time()
    while time.time()-t0<float(mode):
        steps={frozenset(cur|close([i],up)) for i in range(len(ks)) if i not in cur}|{frozenset(cur-close([i],down)) for i in cur}
        steps={x for x in steps if x not in seen and 0<ln(x)<tot}
        for x in steps:
            seen[x]=ev(x)
            if time.time()-t0>float(mode): break
        ok=[(seen[x],x) for x in steps if x in seen]
        if not ok: break
        v,x=max(ok,key=lambda q:q[0])
        if v<=val+.5: break
        cur,val=x,v
    s=cur; return c,'climb',round(val),len(seen),ln(s),tot,sorted(f for i in s for f in ks[i])
if __name__=='__main__':
    W=World('/diagram/.worktrees/b5','/diagram/.git',os.path.expanduser('~/.claude/jobs/dee7e504/tmp/ttt-1225/phase.jsonl'),'2026-12-22')
    base=replay(W,{}); t=time.time(); replay(W,{}); print('a replay',time.time()-t,flush=True)
    with mp.get_context('fork').Pool(6) as p:
        for r in p.imap_unordered(one,[(c,base,m) for m in sys.argv[1:] for c in EIGHT]): print(r,flush=True)
