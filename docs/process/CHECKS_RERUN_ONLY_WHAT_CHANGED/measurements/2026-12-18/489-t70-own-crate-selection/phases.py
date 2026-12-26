# The test phases of the window, by tree, target and crate. Run: python3 -I phases.py
import json,glob,collections
from datetime import datetime as D
E="/diagram/.git/l7r-events/"; A,B="2026-12-17T21:00","2026-12-18T15:17"
seen=set(); R=[]
for p in glob.glob(E+"*.jsonl"):
    for l in open(p,errors="replace"):
        if '"Phase"' not in l or '"step":"test"' not in l: continue
        try:e=json.loads(l)
        except ValueError: continue
        if not(A<=e["t0"]<B): continue
        k=(e["t0"],e["t1"],str(e.get("crates")),e.get("clone"))
        if k in seen: continue
        seen.add(k); R.append(e)
d=lambda e:(D.fromisoformat(e["t1"][:-1])-D.fromisoformat(e["t0"][:-1])).total_seconds()
pool=lambda e:"/.worktrees/b" in e.get("clone","")
def table(rows,key,n=40):
    c=collections.defaultdict(lambda:[0,0,0])
    for e in rows:
        v=c[key(e)];v[0]+=1;v[1]+=d(e);v[2]+=e["code"]!=0
    for k,v in sorted(c.items(),key=lambda x:-x[1][1])[:n]:print(f"{k}: runs {v[0]}, {v[1]:.0f} s, red {v[2]}")
    print()
table(R,lambda e:("pool" if pool(e) else "other",e.get("make"),"only" if e.get("only") else "whole"))
table([e for e in R if pool(e) and not e.get("only")],lambda e:(e.get("make"),tuple(e.get("crates",[]))))
print(collections.Counter(e.get("clone") for e in R)); print(collections.Counter(k for e in R for k in e))
