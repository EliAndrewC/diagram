# the builders' calls of make builder-checks, from their transcripts, into calls.json in the current directory
import collections,datetime,glob,json,os,re,sys
S,U=sys.argv[1:3];b0=datetime.datetime.fromisoformat(S+":00+00:00").timestamp()
out=[]
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/*.jsonl")):
    if os.path.getmtime(f)<b0: continue
    calls={};task="?";ed=[];seen=set()
    for line in open(f,errors="replace"):
        if task=="?":
            m=re.search(r"BUILDER-BRIEF (\S+) (\w+)",line)
            if m: task=m[2]
        if '"tool_' not in line: continue
        try:d=json.loads(line)
        except ValueError:continue
        t=d.get("timestamp","");c=(d.get("message") or {}).get("content")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_use" and b["id"] not in seen:
                seen.add(b["id"]);calls[b["id"]]=(t,b["name"],b["input"])
                s=json.dumps(b["input"])
                if b["name"] in("Edit","Write"): ed.append(b["input"].get("file_path",""))
                elif b["name"]=="Bash" and re.search(r"sed -i|<<|write|>>? ",s): ed+=re.findall(r"(?:docs|specs|rust|scripts|tests|\.claude|\.settings|research|l7r)/[\w./-]+\.\w+",s)
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                t,nm,i=calls.pop(b["tool_use_id"]);cmd=i.get("command","") if nm=="Bash" else ""
                if not S<=t<U or not re.search(r"make\s[^\n|;]*builder-checks",cmd):continue
                x=b.get("content") or"";x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                out.append(dict(t=t,task=task,crate="CRATE=" in cmd,out=x,ed=ed,cmd=cmd));ed=[]
json.dump(out,open("calls.json","w"))
print(len(out),len({o["task"] for o in out}))
