# The failing tests of every red whole-crate test run of a pool tree's `make builder-checks` since 2026-12-14, read from the builders'
# transcripts (the kept outputs of rust-failed hold the last 50 alone). Run: python3 -I reds.py > reds.tsv
import json,glob,re,os
from datetime import datetime as D, timedelta
P=lambda t:D.fromisoformat(t.replace("Z","").split("+")[0])
red=[];seen=set()
for p in glob.glob("/diagram/.git/l7r-events/*.jsonl"):
    for l in open(p,errors="replace"):
        if '"builder-checks"' not in l or '"step":"test"' not in l:continue
        e=json.loads(l)
        if e["code"]==0 or e.get("only") or e["t0"]<"2026-12-14" or "/.worktrees/b" not in e["clone"]:continue
        k=(e["t0"],e["crates"][0],e["clone"])
        if k not in seen:seen.add(k);red.append((p.split("/")[-1][:3],e))
names={}                                  # (the kept file's name) -> failing tests, from any transcript line quoting it
files=[f for f in glob.glob(os.path.expanduser("~/.claude/projects/-diagram*/**/*.jsonl"),recursive=True) if os.path.exists(f) and os.path.getmtime(f)>D(2026,12,14).timestamp()]
out=[]
for f in files:
    for l in open(f,errors="replace"):
        if " stdout ----" not in l and "failing tests:" not in l:continue
        try:e=json.loads(l)
        except ValueError:continue
        c=(e.get("message") or {}).get("content")
        if not isinstance(c,list):continue
        for b in c:
            if b.get("type")!="tool_result":continue
            t=json.dumps(b.get("content"))
            n=set(re.findall(r"---- ([\w:]+) stdout ----",t))
            for m in re.findall(r"failing tests: ([\w:, ]+)",t):n|={x.strip() for x in m.split(",") if "::" in x}
            if n and e.get("timestamp"):out.append((e["timestamp"],e.get("cwd","")[-2:],n))
for f,e in sorted(red,key=lambda x:x[1]["t0"]):
    n=set();kept=e.get("failed","")
    if kept and os.path.exists(kept):
        m=re.search(r"^failing tests: (.*)$",open(kept,errors="replace").read(),re.M);n={x.strip() for x in m[1].split(",")} if m else set()
    how="kept" if n else "transcript"
    if not n:                             # the first result in that tree's transcript within 30 minutes of the run's end
        c=sorted(o for o in out if o[1]==e["clone"][-2:] and P(e["t1"])<=P(o[0])<=P(e["t1"])+timedelta(minutes=30))
        if c:n=c[0][2]
    print(e["t0"][:16],f,e.get("task"),e["clone"][-2:],e["crates"][0],how if n else "NOT FOUND",",".join(sorted(n)),sep="\t")
