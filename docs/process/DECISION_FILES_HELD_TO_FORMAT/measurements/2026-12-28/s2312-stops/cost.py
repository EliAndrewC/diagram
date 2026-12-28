# Per refused builder-checks run: seconds to the next run, turns between, causes alone or together; and how each new unnamed test was written.
import collections, glob, json, os, re, sys, datetime, statistics
S,U=sys.argv[1:3]
ts=lambda t: datetime.datetime.fromisoformat(t.replace("Z","+00:00")).timestamp()
b0=ts(S+":00Z")
C=[("rule","names no rule of its card"),("assert","stands on a line of its own"),("size","md-size: docs/")]
REF=r"check-process-idents: (\S+): \d+ tests? of the code citing (\w+) names no rule of its card: (.*?) - "
cost=collections.defaultdict(list); wrote=collections.Counter(); edits=collections.Counter(); seenid=set(); combos=collections.Counter()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"),recursive=True):
    if os.path.getmtime(f)<b0: continue
    ev=[];calls={}
    for line in open(f,errors="replace"):
        try:d=json.loads(line)
        except ValueError:continue
        c=(d.get("message") or {}).get("content"); t=d.get("timestamp","")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_use":
                if b["id"] in seenid: continue
                seenid.add(b["id"]); calls[b["id"]]=(t,b["name"],b["input"])
                ev.append(["use",t,b["name"],b["input"],b["id"]])
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                x=b.get("content") or ""; x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                ev.append(["res",t,b["tool_use_id"],x])
    texts=[]
    for i,e in enumerate(ev):
        if e[0]=="use":
            inp=json.dumps(e[3]); 
            if S<=e[1]<U and e[2] in("Edit","Write","Bash"):
                edits[e[2]]+=1
                if "#[test]" in inp: edits[e[2]+" with #[test]"]+=1
            texts.append((e[2],inp)); continue
        t0,n,inp=calls[e[2]]
        if n!="Bash" or not S<=t0<U or not re.search(r"make\s[^\n|;]*builder-checks",inp.get("command","")) or "stopped before compiling" not in e[3]: continue
        cs=[k for k,w in C if w in e[3]] or ["other"]; combos["+".join(cs)]+=1
        nxt=next((j for j in range(i+1,len(ev)) if ev[j][0]=="use" and ev[j][2]=="Bash" and re.search(r"make\s[^\n|;]*builder-checks",ev[j][3].get("command",""))),None)
        if nxt: cost["+".join(cs)].append((ts(ev[nxt][1])-ts(t0),sum(v[0]=="use" for v in ev[i:nxt])))
        for file,ident,names in re.findall(REF,e[3]):
            for nm in names.split(", "):
                w=[k for k,s in texts if f"fn {nm}(" in s and "#[test]" in s and k in("Edit","Write","Bash")]
                wrote[w[0] if w else "not written in this session"]+=1
print(edits);print(combos);print(wrote)
for k,v in cost.items(): print(k,len(v),"median s",round(statistics.median(a for a,_ in v)),"sum min",round(sum(a for a,_ in v)/60),"median calls",statistics.median(b for _,b in v))
