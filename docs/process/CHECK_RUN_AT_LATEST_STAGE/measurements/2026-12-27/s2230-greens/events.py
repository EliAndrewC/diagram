import json,collections,statistics,sys
R=collections.OrderedDict()
for l in open("/diagram/.git/l7r-events/standalone-tasks.jsonl"):
    if '"make":"builder-checks"' not in l: continue
    try:d=json.loads(l)
    except ValueError: continue
    r=R.setdefault((d.get("clone"),d.get("run")),dict(t0=d.get("t0") or d["t"],t1=d["t"],steps={},task=d.get("task")))
    if d.get("t0"): r["t0"]=min(r["t0"],d["t0"])
    r["t1"]=max(r["t1"],d["t"]); r["steps"][d.get("step")]=max(d.get("code") or 0,r["steps"].get(d.get("step"),0))
import datetime
T=lambda s: datetime.datetime.fromisoformat(s.replace("Z","+00:00")).timestamp()
for a,b in [("2026-12-26T17:00","2026-12-27T03:00"),("2026-12-27T03:00","2026-12-28T01:50"),("2026-12-28T01:50","2026-12-28T04:00")]:
    X=[r for r in R.values() if a<=r["t0"]<b]
    n=[r for r in X if not any("test" in str(s) for s in r["steps"]) and "check:comment-form" in r["steps"]]
    g=[r for r in n if not any(v for s,v in r["steps"].items() if str(s).startswith("check:"))]
    d=[T(r["t1"])-T(r["t0"]) for r in g]
    print(a,b,len(X),"runs of",len({r["task"] for r in X}),"tasks;",len(n),"compiled nothing,",len(g),"green; median s",round(statistics.median(d),1) if d else None,"sum min",round(sum(d)/60,1))
