# Each green make builder-checks with no CRATE= after an earlier green of the same builder: what the builder wrote between the two,
# from the transcripts (python3 -I runs.py <since> <until>, UTC).
import collections, glob, json, os, re, sys, datetime, statistics
SINCE, UNTIL = sys.argv[1:3]
T=lambda s: datetime.datetime.fromisoformat(s.replace("Z","+00:00")).timestamp()
began = T(SINCE+":00+00:00")
WR=re.compile(r"sed -i|>>?\s*[^&\s/]|python3|<<|tee |mv |cp |git checkout|rm |perl")
def cls(p):
    p=re.sub(r"^/diagram/\.worktrees/[^/]+/","",p)
    if p.startswith("/"): return None
    if re.match(r"specs/open/standalone-tasks/S\d+a?\.md$",p): return "own"
    if p.startswith("specs/"): return "specs"
    if p.startswith("docs/"): return "docs"
    return "code"
def bare(c):
    c=re.sub(r"<<-?\s*['\"]?(\w+)['\"]?([^\n]*)\n.*?\n\1(?=\n|$)",r"\2",c,flags=re.S)
    return re.sub(r"(?<!CRATE=)(\"(?:\\.|[^\"\\])*\"|'[^']*')","Q",c)
PATHS=re.compile(r"(?:/diagram/\.worktrees/[^/\s]+/)?((?:specs|docs|rust|scripts|tests|\.claude|\.settings|\.tooling|research|map-data)/[\w./-]+)")
C=collections.Counter(); alone=[]; total=0; secs=collections.defaultdict(list); sess=set()
for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram--worktrees-*/**/*.jsonl"), recursive=True):
    if os.path.getmtime(f)<began: continue
    calls={}; wrote=set(); green=False
    for line in open(f,errors="replace"):
        try: d=json.loads(line)
        except ValueError: continue
        ts=d.get("timestamp") or ""
        cont=(d.get("message") or {}).get("content")
        for b in cont if isinstance(cont,list) else []:
            if b.get("type")=="tool_use":
                i=b.get("input") or {}
                if b["name"] in("Edit","Write"):
                    k=cls(i.get("file_path","")); wrote|={k} if k else set()
                elif b["name"]=="Bash":
                    cmd=i.get("command","")
                    m=re.search(r"(?:^|[;&(\n]\s*|timeout \d+ )make builder-checks[^\n|;&]*",bare(cmd))
                    calls[b["id"]]=(ts,cmd,m and ("CRATE=" in m.group(0)),bool(m))
                    if WR.search(cmd): wrote|={k for k in map(cls,PATHS.findall(re.sub(r"SPECIFY_FEATURE_DIRECTORY=\S+","",cmd))) if k}
                    if "task-add" in cmd: wrote.add("task-add")
            elif b.get("type")=="tool_result" and b.get("tool_use_id") in calls:
                t0,cmd,crate,is_=calls[b["tool_use_id"]]
                if not is_: continue
                x=b.get("content") or ""; x=x if isinstance(x,str) else "\n".join(y.get("text","") for y in x)
                if "its check goes on" in x or b.get("is_error") or "stopped before compiling" in x or "builder-green: green, but" in x and "asked again" not in x: continue
                if green and not crate and SINCE<=t0<UNTIL:
                    total+=1; sess.add(f)
                    C["+".join(sorted(wrote)) or "nothing seen"]+=1
                    only=re.sub(r"\s+"," ",cmd)
                    if len(re.findall(r"\bmake\b",cmd))==1:
                        secs["own" if wrote<={"own"} else "other"].append(T(ts)-T(t0))
                green=True; wrote=set()
print(total,"greens with no crate after a green, in",len(sess),"sessions")
for k,v in C.most_common(20): print(v,k)
for k,v in secs.items(): print(k,"alone in the command:",len(v),"median s",round(statistics.median(v),1),"p90",round(sorted(v)[int(len(v)*.9)],1), "sum min", round(sum(v)/60,1))
