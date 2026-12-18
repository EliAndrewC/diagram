"""489 T92: the population of landed code tasks and a seeded sample. usage: sample.py <lane.jsonl> <since> <until> <n> <seed> <outdir>"""
import json,re,subprocess,sys,random,os,collections
from concurrent.futures import ThreadPoolExecutor
lane,since,until,n,seed,out=sys.argv[1:7]
def git(*a): return subprocess.run(["git",*a],capture_output=True,text=True,errors="replace").stdout
CODE=re.compile(r"\.(rs|sh|js|mjs|css|html|wgsl|yml|yaml)$|(^|/)(Makefile|Dockerfile)$|\.mk$|^\.claude/(workflows|settings)|Cargo\.toml$")
shas={}
for l in open(lane):
    try: r=json.loads(l)
    except ValueError: continue
    if r.get("event")=="landed" and since<=r["utc"]<until:
        for s in r["landed"]: shas.setdefault(s,(r["utc"],r["batch"]))
tasks={}; drop=collections.Counter()
def read(s): return git("log","-1","--format=%B",s),git("show","--format=","--name-only","-m","--first-parent",s)
with ThreadPoolExecutor(4) as ex: got=dict(zip(shas,ex.map(read,shas)))
def lines(a):
    """the task's line in the commit's parent, else in the commit"""
    s,feat,t=a
    for rev in (s+"^1",s):
        g=git("grep","-hE",rf"^- \[.\] {t}\b",rev,"--",f"specs/{feat}-*").strip().split("\n")[0]
        if g: return g
    return ""
want=[]
for s,(utc,b) in shas.items():
    body,names=got[s]; subj=body.split("\n")[0]
    files=[f for f in names.split("\n") if f]
    if subj.startswith("Revert"): drop["revert"]+=1; continue
    code=[f for f in files if CODE.search(f) and not f.startswith(("docs/records/","specs/"))]
    ids=[]
    for m in re.finditer(r"^Completes:(.*)$",body,re.M): ids+=re.findall(r"T\d+",re.sub(r"\(.*","",m[1]))  # a bracket names what was filed, not completed
    m=re.match(r"(\d{3}) (T\d+(?:(?:, ?| and |\+)T?\d+)*)",subj)
    feat=m[1] if m else None
    if m and not ids: ids=["T"+x for x in re.findall(r"T?(\d+)",m[2])]
    if not m:
        m2=re.search(r"\((\d{3}) (T\d+)\)",subj) or re.search(r"\b(\d{3}) (T\d+)\b",body)
        if m2: feat=m2[1]; ids=ids or [m2[2]]
    if not (feat and ids): drop["no task named"]+=1; continue
    if not code: drop["no code in the diff"]+=1; continue
    want+=[(s,feat,t,utc,b,len(ids)) for t in dict.fromkeys(ids)]
with ThreadPoolExecutor(4) as ex: lined=list(ex.map(lines,[w[:3] for w in want]))
for (s,feat,t,utc,b,nids),line in zip(want,lined):
    if True:
        k=re.search(r"\[kind: ([^\]]+)\]",line)
        if not line: drop["no task line found"]+=1; continue
        if "[measurement]" in line: drop["measurement tag"]+=1; continue
        key=f"{feat}-{t}"
        e=tasks.setdefault(key,dict(key=key,feat=feat,task=t,kind=k[1] if k else "untagged",line=line,commits=[]))
        e["commits"].append([s,utc,b,nids])
pop=sorted(tasks.values(),key=lambda e:e["key"])
print("landed commits",len(shas),"code tasks",len(pop),"dropped",dict(drop))
print("kinds",dict(collections.Counter(e["kind"] for e in pop)))
random.seed(int(seed)); 
if len(sys.argv)>7:  # a kept earlier draw: its keys still in the population stand, the rest drawn afresh from what is left
    by={e["key"]:e for e in pop}; kept=[by[e["key"]] for e in json.load(open(sys.argv[7])) if e["key"] in by]
    left=[e for e in pop if e not in kept]; new=random.sample(left,int(n)-len(kept)); smp=kept+new
    print("kept",len(kept),"drawn afresh",[e["key"] for e in new])
else: smp=random.sample(pop,min(int(n),len(pop)))
print("sample kinds",dict(collections.Counter(e["kind"] for e in smp)))
R="/diagram/.git/l7r-reports"; al=os.listdir(R)
for e in smp:
    e["reports"]=[f for f in al if re.match(rf"{e['feat']}-{e['task']}(?!\d)",f)]
    print(e["key"],e["kind"],len(e["line"]),[c[0][:10]+"/"+str(c[3]) for c in e["commits"]],e["reports"])
json.dump(pop,open(out+"/population.json","w"),indent=1); json.dump(smp,open(out+"/sample.json","w"),indent=1)
