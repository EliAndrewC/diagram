# per task: each run's class in order, with hand-ins; and what the last green did not cover
import json,sys,collections
S,U=sys.argv[1:3];runs={};hand=collections.defaultdict(list)
for f in ["standalone-tasks","532-factory-own-project"]:
    for l in open(f"/diagram/.git/l7r-events/{f}.jsonl",errors="replace"):
        if '"Phase"' not in l or 'builder-' not in l: continue
        try:d=json.loads(l)
        except ValueError: continue
        t0=d.get("t0","")
        if not S<=t0<U: continue
        if d.get("make")=="builder-checks" and d.get("run") is not None:
            runs.setdefault((d.get("clone"),d["run"],d.get("task")),[]).append((t0,d["step"],d.get("code"),bool(d.get("crates"))))
        if d.get("src")=="hand-in" and d["step"]=="end": hand[d.get("task")].append((t0,"HAND"+("" if d.get("code")==0 else "-REFUSED")))
IGN={"slot-tell"}
by=collections.defaultdict(list);c=collections.Counter()
for (cl,r,t),st in runs.items():
    st.sort();names={s for _,s,_,_ in st};red={s for _,s,k,_ in st if k not in(0,None)}-IGN
    if names<={"run-start","run-keep","tool-start"}: k="empty"
    elif red&{"meets-staging"}: k="CONFLICT"
    elif red&{"check:process-idents","check:md-size","format","check:make-lists"} : k="DOCRED"
    elif red: k="TESTRED"
    elif names&{"test","build"}: k="green"
    elif not names&{"check:md-size"}: k="stands"
    elif "reach-pick" in names or "meets-staging" in names: k="docgreen+crate"
    else: k="docgreen"
    by[t].append((st[0][0],k));c[k]+=1
print(sum(c.values()),len(by),c.most_common())
after=collections.Counter()
for t in by:
    s=sorted(by[t]+hand.get(t,[]))
    ks=[k for _,k in s]
    for a,b in zip(ks,ks[1:]+["end"]): after[a,b]+=1
for k,v in after.most_common(30):print(v,k)
print(collections.Counter(k for t in hand for _,k in hand[t]))
