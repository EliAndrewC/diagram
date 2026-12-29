# Each make builder-checks run that a check compiling nothing ended red: its refusal lines, by kind.
# python3 -I reds.py <from> <to> [show <kind>]     (UTC, 2026-12-28T13:02)
import collections, glob, json, os, re, sys
import datetime; S,U=sys.argv[1:3]; B0=datetime.datetime.fromisoformat(S+":00+00:00").timestamp(); show=sys.argv[4] if len(sys.argv)>4 else None
seen=set(); runs=0; kinds=collections.Counter(); alone=collections.Counter(); sess=collections.defaultdict(set); all_=0; ex=[]
by=collections.Counter()
def kind(l):
    m=re.match(r"check-process-idents: (.*)",l)
    if m:
        b=m[1]
        if re.match(r"(no problem|written:|wrote|\d+ problem|the hand-in|clean|this tree changes|not refused)",b): return None
        for w,k in [("names no rule of its card","test names no rule"),("untested_by_design entry","untested entry"),("the setting ","setting uncited"),("cites .* bare","cited bare"),("names no feature or task","task id"),("bold label","bold label"),("has no rule","no such rule"),("no rule of","no such rule"),("is stale|has no refs","refs")]:
            if re.search(w,b): return "idents: "+k
        b=re.sub(r"\S*[/`.]\S*|\b[A-Z]{2,}(_[A-Z]+)+\S*|\d+|\"[^\"]*\"","#",b)
        return "idents: "+b[:90]
    if re.match(r"(check-)?md-size: ",l) and not re.search(r"no problem|: ok|within",l): return "size"
    if "stands on a line of its own" in l: return "assert"
    if re.match(r"(check-)?(feature-sets|make-lists|split-ties|builder-steps|audit-register): ",l) and "skipped" not in l and "changed, " not in l: return l.split(":")[0]+" "+re.sub(r"\S*/\S*|\d+","#",l[:90])
    if "meets-staging" in l or "conflicts with staging" in l: return "meets-staging"
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"),recursive=True):
    calls={}
    if os.path.getmtime(f)<B0: continue
    try: lines=open(f,errors="replace")
    except OSError: continue
    for line in lines:
        if '"tool_' not in line: continue
        try:d=json.loads(line)
        except ValueError:continue
        c=(d.get("message") or {}).get("content"); t=d.get("timestamp","")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_use": calls[b["id"]]=(t,b["name"],b["input"])
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                t0,n,i=calls[b["tool_use_id"]]
                if n!="Bash" or not S<=t0<U or b["tool_use_id"] in seen: continue
                if not re.search(r"make\s[^\n|;]*builder-checks",i.get("command","")): continue
                seen.add(b["tool_use_id"]); all_+=1
                x=b.get("content") or ""; x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                if "stopped before compiling" not in x: continue
                runs+=1; ks=collections.OrderedDict()
                for l in x.splitlines():
                    k=kind(l.strip())
                    if k: ks.setdefault(k,l)
                if not ks: ks["unread"]=x[-700:]
                s=os.path.basename(f)[:8]
                for k,l in ks.items():
                    kinds[k]+=1; sess[k].add(s)
                    if show and show in k: ex.append((t0,re.sub(r".*worktrees-","",f)[:4],s,l[:900]))
                if len(ks)==1: alone[next(iter(ks))]+=1
print(all_,"calls,",runs,"stopped before compiling")
for k,v in kinds.most_common(): print(v,"alone",alone[k],"sessions",len(sess[k]),k)
for e in sorted(ex): print(*e)
