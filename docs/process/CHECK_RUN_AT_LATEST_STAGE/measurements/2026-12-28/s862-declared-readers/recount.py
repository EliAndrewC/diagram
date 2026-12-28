# The repairs whose red test was in a crate the change did not touch and which moved a file that crate declared it reads, at that change
# (the plan reviewer's recount of `count.py`'s first table, S862): it reads the three forms a log has named a red crate in.
# Run: python3 -I recount.py <the repository>
import json,re,subprocess,tomllib,sys
T=sys.argv[1]
def g(*a): return subprocess.run(["git","-C",T,*a],capture_output=True,text=True).stdout
hit=lambda r,f: r=="." or f==r or (r.endswith("/") and f.startswith(r))
n=red_n=0
whole,other=set(),set()
for line in open("/diagram/.git/l7r-lane/repairs.jsonl"):
    r=json.loads(line)
    if r["utc"]<"2026-11-28" or not r.get("ejected"): continue
    n+=1
    try: log=open(re.sub(r" .*","",r.get("attempt","")),errors="replace").read()
    except OSError: continue
    red=set(re.findall(r'AGAIN \{"crate":"([^"]+)"',log))|set(re.findall(r"rust-checks: test on (\S+?): test result: FAILED",log))|set(re.findall(r"rust-checks: test FAILED on (\S+)",log))
    if not red: continue
    red_n+=1
    tests=sorted(set(re.findall(r'"failed":\["([^"]+)"',log))|set(re.findall(r"^test (\S+) \.\.\. FAILED",log,re.M))|set(re.findall(r"^---- (\S+) stdout",log,re.M)))
    for e in r["ejected"]:
        fs=[f for f in g("show","--format=","--name-only","--no-renames","-m","--first-parent",e).split("\n") if f and not f.startswith("specs/")]
        for c in sorted(red):
            if any(f.startswith(c+"/src") or f==c+"/Cargo.toml" for f in fs): continue
            try: l=tomllib.loads(g("show",f"{e}:{c}/Cargo.toml"))["package"].get("metadata",{}).get("l7r",{})
            except Exception: continue
            w=sorted({f for f in fs for x in l.get("reads",[]) if hit(x,f)})
            rd=l.get("readers",[])
            t=[x for x in tests if any(x.startswith(p) or x==p for p in rd)] if rd else tests
            if w and t:
                (whole if "." in l.get("reads",[]) else other).add(r["repair"])
                print(r["utc"][:16],r["repair"],r["batch"],e[:8],",".join(r["tasks"]),c,w[:3],t[:3])
print(n,"repairs;",red_n,"with a red crate read from a log")

print(len(whole),"in a crate that reads the whole tree;",len(other),"in another:",*sorted(other))
