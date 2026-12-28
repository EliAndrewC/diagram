# Each refused test that its session had written: at its last write before the refusal, did it say Asserts, and was the file named plainly?
import collections,glob,json,os,re,sys,datetime
S,U=sys.argv[1:3]
b0=datetime.datetime.fromisoformat(S+"+00:00").timestamp()
REF=r"check-process-idents: (\S+): \d+ tests? of the code citing (\w+) names no rule of its card: (.*?) - "
k=collections.Counter();seen=set();ex=[];perrun=collections.Counter();how=collections.Counter()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"),recursive=True):
    if os.path.getmtime(f)<b0: continue
    calls={};last={};done=set()
    for line in open(f,errors="replace"):
        try:d=json.loads(line)
        except ValueError:continue
        t=d.get("timestamp","");c=(d.get("message") or {}).get("content")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_use" and b["id"] not in seen:
                seen.add(b["id"]);calls[b["id"]]=(t,b["name"],b["input"])
                if b["name"] not in("Bash","Edit","Write"):continue
                i=b["input"];x=i.get("command") or i.get("new_string") or i.get("content") or ""
                for m in re.finditer(r"fn (\w+)\(",x):
                    pre=x[:m.start()][-900:]
                    if "#[test]" not in pre[-120:]: continue
                    doc=pre.split("}\n")[-1]; body=re.split(r"\n\s*}\n|#\[test\]",x[m.end():])[0]
                    a=re.findall(r"Asserts ([^\n]*)",doc+"\n"+body)
                    last[m[1]]=(a,b["name"],x,b["id"])
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                t0,n,i=calls[b["tool_use_id"]]
                if n!="Bash" or not S<=t0<U or not re.search(r"make\s[^\n|;]*builder-checks",i.get("command","")):continue
                x=b.get("content") or "";x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                if "stopped before compiling" not in x:continue
                kinds=set()
                for file,ident,ns in re.findall(REF,x):
                    for nm in ns.split(", "):
                        if nm not in last: kind="not written whole here"
                        else:
                            a=last[nm][0]
                            kind="said none" if not a else ("said the asked decision's" if any(ident+"." in s for s in a) else "said another's only")
                            if kind=="said none" and (f,nm) not in done:
                                p=os.path.basename(file); how[("path plain" if p in last[nm][2] else "path in a variable or by cd")]+=1
                        if (f,nm,ident) not in done: k[kind]+=1
                        done.add((f,nm));done.add((f,nm,ident));kinds.add(kind)
                if kinds: perrun["+".join(sorted(kinds))]+=1
print("tests",dict(k));print("runs",dict(perrun));print("said none:",dict(how))
