# Tests make builder-checks refused for naming no rule: whether each stood before the session's work, and how it stands now.
# python3 -I old.py <repository> <since> <until> [<commit read as now>]
import collections, glob, json, os, re, subprocess, sys, datetime
R,S,U=sys.argv[1:4]; NOW=sys.argv[4] if len(sys.argv)>4 else "staging"
git=lambda *a: subprocess.run(["git","-C",R,*a],capture_output=True,text=True).stdout
b0=datetime.datetime.fromisoformat(S+":00+00:00").timestamp()
REF=r"check-process-idents: (\S+): \d+ tests? of the code citing (\w+) names no rule of its card: (.*?) - "
runs={};sessions=set();cache={}
def show(c,f):
    if (c,f) not in cache: cache[c,f]=git("show",f"{c}:{f}")
    return cache[c,f]
def comment(text,n):
    ls=text.splitlines(); at=next((i for i,l in enumerate(ls) if re.search(rf"fn {n}\(",l)),None)
    if at is None: return None
    a=at
    while a and re.match(r"\s*(//|#\[)",ls[a-1]): a-=1
    ind=re.match(r"\s*",ls[at])[0]; b=next((i for i in range(at+1,len(ls)) if ls[i]==ind+"}"),at)
    return "\n".join(l for l in ls[a:b] if l.strip().startswith("//"))
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"),recursive=True):
    try:
        if os.path.getmtime(f)<b0: continue
        lines=open(f,errors="replace")
    except OSError: continue
    calls={}
    for line in lines:
        if '"tool_' not in line: continue
        try:d=json.loads(line)
        except ValueError:continue
        t=d.get("timestamp",""); c=(d.get("message") or {}).get("content")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_use" and b["name"]=="Bash" and S<=t<U and re.search(r"make\s[^\n|;]*builder-checks",b["input"].get("command","")): calls[b["id"]]=t; sessions.add(f)
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                x=b.get("content") or ""; x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                m=re.findall(REF,x)
                if m and "stopped before compiling" in x: runs[b["tool_use_id"]]=(calls[b["tool_use_id"]],f,m)
res=collections.Counter(); perrun=collections.Counter(); seen=set(); whys=[]
for t,f,m in sorted(runs.values()):
    base=git("rev-list","-1",f"--before={t}","staging").strip(); ages=set()
    for file,ident,names in m:
        ents=[e for e in json.loads(show(NOW,f"docs/process/{ident}/ident.json") or "{}").get("untested_by_design",[])]
        for n in names.split(", "):
            old=re.search(rf"fn {n}\(",show(base,file)) is not None; ages.add(old)
            if (f,file,ident,n) in seen: continue
            seen.add((f,file,ident,n)); c=comment(show(NOW,file),n)
            e=next((e for e in ents if e["tests"] in(file,f"{file}::{n}") or e["tests"].endswith("/") and file.startswith(e["tests"])),None)
            st="gone" if c is None else "entry" if e else "asserts it" if re.search(rf"Asserts.*{ident}\.",c) else "asserts another" if re.search(r"Asserts",c) else "neither"
            if e: whys.append((ident,e["tests"].rsplit("/",1)[-1],e["why"][:160]))
            res["old" if old else "new",st]+=1
    perrun["only old" if ages=={True} else "only new" if ages=={False} else "both"]+=1
print(len(sessions),"sessions ran it;",len(runs),"refused runs in",len({f for _,f,_ in runs.values()}),"sessions")
print(dict(perrun)); 
for k,v in res.most_common(): print(v,*k)
for w in sorted(set(whys))[:25]: print(w)
