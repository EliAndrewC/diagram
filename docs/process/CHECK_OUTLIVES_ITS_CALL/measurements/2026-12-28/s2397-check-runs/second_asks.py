# each run of make builder-checks beside the one before it, by the event log; the last line counts the second asks (run calls.py first)
import json,sys,collections,datetime,statistics
S,U=sys.argv[1:3];runs={}
P=lambda t:datetime.datetime.fromisoformat(t.replace("Z","+00:00")).timestamp()
for f in ["standalone-tasks","532-factory-own-project"]:
    for l in open(f"/diagram/.git/l7r-events/{f}.jsonl",errors="replace"):
        if '"make":"builder-checks"' not in l: continue
        try:d=json.loads(l)
        except ValueError: continue
        if d.get("ev")!="Phase" or d.get("run") is None or not S<=d["t0"]<U: continue
        r=runs.setdefault((d["clone"],d["run"],d.get("task")),[9e99,0,set(),set()])
        r[0]=min(r[0],P(d["t0"]));r[1]=max(r[1],P(d["t1"]));r[2].add(d["step"])
        if d.get("code") not in(0,None) and d["step"]!="slot-tell": r[3].add(d["step"])
by=collections.defaultdict(list)
for (c,n,t),r in runs.items(): by[c,t].append(r)
n=collections.Counter();ex=[]
for k,rs in by.items():
    rs.sort(key=lambda r:r[0])
    for a,b in zip(rs,rs[1:]):
        full=bool(b[2]&{"test","build"}); g=b[0]-a[1]
        q="overlap" if g<-1 else "<1" if g<1 else "<3" if g<3 else "<6" if g<6 else "<20" if g<20 else ">=20"
        n["prev "+("red" if a[3] else "green"),"this "+("tests" if full else "no tests"),q]+=1
        if g<3: ex.append((k[1],datetime.datetime.utcfromtimestamp(b[0]).strftime("%H:%M:%S"),round(g,1),sorted(a[3]),full,k[0]))
for k,v in sorted(n.items()):print(v,k)
for e in ex[:25]:print(e)
import bisect
calls=collections.defaultdict(list)
for c in json.load(open("calls.json")): calls[c["task"]].append(P(c["t"]))
g=[]
for (cl,t),rs in by.items():
    cs=sorted(calls.get(t,[]))
    if not cs: continue
    for a,b in zip(rs,rs[1:]):
        if a[3] or b[2]&{"test","build"} or t=="S2501": continue
        i=bisect.bisect_left(cs,a[1]-1.5)
        if i<len(cs) and cs[i]<=b[0]+.5: continue
        g.append((round(b[0]-a[1],1),t,round(b[1]-b[0],1),bool(b[3])))
g.sort();print("gaps",[x[0] for x in g])
k=[x for x in g if x[0]<=20];print("within 20 s:",len(k),"runs",len({x[1] for x in k}),"tasks, median s",statistics.median(x[2] for x in k),"sum min",round(sum(x[2] for x in k)/60,1),"red",[x for x in k if x[3]])
