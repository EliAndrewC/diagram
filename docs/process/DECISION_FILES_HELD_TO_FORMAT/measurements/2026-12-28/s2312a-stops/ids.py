# Runs of make builder-checks refused for a task id in a why.md: how the id was last written in that session before the run.
# python3 -I ids.py <since> <until>
import collections, datetime, glob, json, os, re, sys
S,U=sys.argv[1:3]; b0=datetime.datetime.fromisoformat(S+":00+00:00").timestamp()
IDS=r"(?:F?\d{3}[ .]T\d+|S\d+)[a-z]?"; ALONE=rf"\({IDS}(?:(?:, and |, | and ){IDS})*\)"
rows=set()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"),recursive=True):
    try:
        if os.path.getmtime(f)<b0: continue
        lines=open(f,errors="replace")
    except OSError: continue
    calls={}; said=[]
    for line in lines:
        if '"tool_' not in line: continue
        try: d=json.loads(line)
        except ValueError: continue
        t=d.get("timestamp",""); c=(d.get("message") or {}).get("content")
        for b in c if isinstance(c,list) else []:
            if b.get("type")=="tool_use": calls[b["id"]]=(t,b["input"]); said.append((t,b["input"]))
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                t0,i=calls[b["tool_use_id"]]
                if not S<=t0<U or not re.search(r"make\s[^\n|;]*builder-checks",i.get("command","")): continue
                x=b.get("content") or ""; x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                m=re.findall(r"docs/process/(\w+)/why\.md:\d+: the task id (.+?) - why",x)
                if not m or "stopped before compiling" not in x: continue
                forms=[]
                for ident,n in m:
                    # the why.md is written by its name, or by a script that names the directory and why.md
                    w=[v for tt,v in said if tt<=t0 for v in v.values() if isinstance(v,str) and n in v and "why.md" in v]
                    w+= [json.dumps(v) for tt,v in said if tt<=t0 and "why.md" in v.get("file_path","") and n in json.dumps(v)]
                    alone=any(n in p for v in w for p in re.findall(ALONE,v))
                    forms.append("parentheses alone" if alone else "in words" if w else "not found")
                rows.add((t0,f[-13:-6],", ".join(n for _,n in m),"; ".join(forms)))
for r in sorted(rows): print(*r)
print(collections.Counter(r[3] for r in rows))
