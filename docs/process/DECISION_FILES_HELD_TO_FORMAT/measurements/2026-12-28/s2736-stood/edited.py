# Of the tests make builder-checks refused for naming no rule that stood before the session's work, those whose code or Asserts lines
# read otherwise in the commit read as now: at most so many had been edited. S2312a's old.py, with that comparison in place of its last
# count. python3 -I edited.py <repository> <since> <until> [<commit read as now>]
import collections, glob, json, os, re, subprocess, sys, datetime
R,S,U=sys.argv[1:4]; NOW=sys.argv[4] if len(sys.argv)>4 else "staging"
git=lambda *a: subprocess.run(["git","-C",R,*a],capture_output=True,text=True).stdout
b0=datetime.datetime.fromisoformat(S+":00+00:00").timestamp()
REF=r"check-process-idents: (\S+): \d+ tests? of the code citing (\w+) names no rule of its card: (.*?) - "
runs={};sessions=set();cache={}
def show(c,f):
    if (c,f) not in cache: cache[c,f]=git("show",f"{c}:{f}")
    return cache[c,f]
def told(text,n):
    ls=text.splitlines(); at=next((i for i,l in enumerate(ls) if re.search(rf"fn {n}\(",l)),None)
    if at is None: return None
    ind=re.match(r"\s*",ls[at])[0]; b=next((i for i in range(at+1,len(ls)) if ls[i]==ind+"}"),at)
    return [l.strip() for l in ls[at:b+1] if not l.strip().startswith("//")]+[l for l in comment(text,n).splitlines() if "Asserts" in l]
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
res=collections.Counter(); perrun=collections.Counter(); seen=set()
for t,f,m in sorted(runs.values()):
    base=git("rev-list","-1",f"--before={t}","staging").strip(); ages=set()
    for file,ident,names in m:
        for n in names.split(", "):
            old=re.search(rf"fn {n}\(",show(base,file)) is not None; ages.add(old)
            if (f,file,ident,n) in seen: continue
            seen.add((f,file,ident,n)); then,now=told(show(base,file),n),told(show(NOW,file),n)
            if old: res["gone" if now is None else "as it stood" if then==now else "edited"]+=1
    perrun["only old" if ages=={True} else "only new" if ages=={False} else "both"]+=1
print(len(sessions),"sessions ran it;",len(runs),"refused runs in",len({f for _,f,_ in runs.values()}),"sessions")
print(dict(perrun)); 
for k,v in res.most_common(): print(v,k)
