# 497 T93: rank the six crates by what a cut would save over a week of develop's commits (optimistic: each top-level module its own piece)
# usage: rank.py <tree> <since> <rev> [<git repo>, else the tree]
import os,re,glob,collections,subprocess,sys
root,since,rev_=sys.argv[1:4]
gitroot=sys.argv[4] if len(sys.argv)>4 else root
crates={}
for m in glob.glob(root+"/rust/**/Cargo.toml",recursive=True):
    t=open(m).read()
    nm=re.search(r'(?m)^name\s*=\s*"([^"]+)"',t)
    if not nm or "[package]" not in t: continue
    d=os.path.dirname(m)
    deps=set(re.findall(r'(?m)^(l7r_\w+)\s*=',t.split("[dev-dependencies]")[0]))
    src={}
    if os.path.isdir(d+"/src"):
        for b,_,fs in os.walk(d+"/src"):
            for f in fs:
                if f.endswith(".rs"): src[os.path.join(b,f)]=open(os.path.join(b,f)).read()
    crates[nm.group(1)]=(d,deps,src)
lines={c:sum(s.count("\n") for s in v[2].values()) for c,v in crates.items()}
rev=collections.defaultdict(set)
for c,(d,deps,_) in crates.items():
    for x in deps: rev[x].add(c)
def up(seed):
    s=set(seed);st=list(seed)
    while st:
        x=st.pop()
        for y in rev[x]:
            if y not in s: s.add(y);st.append(y)
    return s
is_test=lambda p: bool(re.search(r"(^|/)(tests?|testkit)(/|\.rs$|_)",p))
for C in ["l7r_guard_run_state","l7r_records","l7r_gate_measure_time","l7r_queue","l7r_gate_checks","l7r_gate_lane_batch"]:
    d=crates[C][0]; rel=os.path.relpath(d,root)
    names={}
    for D in rev[C]:
        got=set()
        for p,s in crates[D][2].items():
            if is_test(p): continue
            for m in re.findall(C+r"::(\w+)",re.sub(r"(?m)//.*$","",s)): got.add(m)
            if re.search(r"use\s+"+C+r"::\{",s): got.add("*")
        names[D]=got
    out=subprocess.run(["git","-C",gitroot,"log","--no-merges","--since",since,"--format=@%h","--name-only",rev_,"--",rel+"/src"],capture_output=True,text=True,check=True).stdout
    n=0;before=after=own_save=0
    for b in out.split("@")[1:]:
        ps=[p for p in b.split("\n")[1:] if p.startswith(rel+"/src/") and p.endswith(".rs")]
        if not ps: continue
        n+=1
        mods={p[len(rel)+5:].split("/")[0].removesuffix(".rs") for p in ps}
        lib=[p for p in ps if not is_test(p)]
        own=lines[C]
        own_save+=max(0,own-15000)
        if not lib: continue
        allup=up({C})-{C}
        before+=sum(lines[x] for x in allup)
        if mods & {"lib","main"}: hit=set(rev[C])
        else: hit={D for D in rev[C] if "*" in names[D] or names[D]&mods}
        a=up(hit) if hit else set()
        after+=sum(lines[x] for x in a)
    print(f"{C}: {lines[C]/1000:.1f}k lines, {n} commits, own saved {own_save/1e6:.2f}M lines, dependents {before/1e6:.2f}M -> {after/1e6:.2f}M (saved {(before-after)/1e6:.2f}M), total saved {(own_save+before-after)/1e6:.2f}M")
