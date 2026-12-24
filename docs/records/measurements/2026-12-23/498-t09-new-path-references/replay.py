import re,subprocess,collections,sys
def git(*a): return subprocess.run(["git",*a],capture_output=True).stdout.decode("utf8","replace")
N=re.compile(r'specs/(?:(?:open|closed)/(?:features|standalone-tasks)/)?(?:[0-9]{3}-|S[0-9]+)')
P=re.compile(r'specs/(?:<[^>]*>|\*|NNN|\[[^\]]*\]|\$\{?[A-Za-z_(]|\{[^}]*\})')
R=re.compile(r'specs/\)?\(?(?:\(|\\[a-z])')
X=re.compile(r'^docs/(?:records|generated)/|^docs/process/(?:.*/)?(?:history\.md$|refs\.json$|measurements/)|(?:^|/)fixtures/|^specs/(?:.*/)?(?:gm-)?request(?:\.md$|/[^/]+\.md$)|^specs/(?:.*/)?(?:plan-review(?:\.json$|/)|gm-review\.jsonl?$|arbiter\.jsonl$)|^rust/guard/shared/records/src/features/lookup(?:\.rs$|/)')
def refs(p,l):
    code=p.startswith(("rust/","scripts/","Makefile",".claude/"))
    s={m.start() for q in ([N,P,R] if code else [N,P]) for m in q.finditer(l)}
    q=[m.span() for m in re.finditer(r'"[^"\n]*"',l) if ' ' in m.group()] if p.endswith((".md",".html",".txt")) or l.strip().startswith(("//","#")) else []
    return [re.split(r'[\s`"\',;]',l[i:])[0].rstrip('.:)') for i in sorted(s) if not any(a<=i<b for a,b in q)]
commits=git("log","--no-merges","--since="+sys.argv[1],"--format=%h %s","develop").splitlines()
bad=0;where=collections.Counter();ex=collections.defaultdict(list)
for c in commits:
    h=c.split()[0]; A=[];D=collections.Counter();p=o=''
    inh=False
    for r in git("show","--format=","-U0","--no-renames","-Gspecs/",h).split("\n"):
        if r.startswith("diff --git"): inh=False
        elif r.startswith("@@"): inh=True
        elif not inh:
            if r.startswith("+++ b/"): p=r[6:]
            if r.startswith("--- a/"): o=r[6:]
        elif r.startswith("+"):
            if X.search(p): continue
            t=re.search(r'/tests(\.rs|/)|^tests/|/test-',p) and not r[1:].strip().startswith(("//","#"))
            if not t: A+= [(p,w) for w in refs(p,r[1:])]
        elif r.startswith("-"): D.update(refs(o,r[1:]))
    n=[]
    for p,w in A:
        if D[w]>0: D[w]-=1
        else: n.append((p,w))
    if n:
        bad+=1
        for p,w in n:
            k=re.sub(r'\d+','N',"/".join(p.split("/")[:1]+["…"]+p.split("/")[-1:])); where[k]+=1
            if len(ex[k])<3: ex[k].append((h,p[-60:],w[:80]))
print(len(commits),"commits",bad,"red",sum(where.values()),"refs")
for k,v in where.most_common(28): print(v,k,ex[k])
