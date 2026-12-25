# how many task titles of the task files speak of time, memory or processor and have no type Speed-up; argv: "list" prints them
import glob,re,os,sys
Q=re.compile(r"\bseconds\b|\b(?:\d+|under a|than a|within a|per|half a)[ -]second\b|\bminutes?\b|\bslow(?:er|est|ly|ness)?\b|\bfast(?:er|est)?\b|\bprocessors?\b|\bmemory\b|(?:\b|\d)[MG]B\b|\d (?:ms|s|min)\b",re.I)
n=sp=hit=both=0
for f in sorted(glob.glob('specs/*/standalone-tasks/S*.md')+glob.glob('specs/*/features/*/tasks/*.md')):
    t=open(f).read()
    m=re.search(r'^title: (.*)$',t,re.M); ty=re.search(r'^type: (.*)$',t,re.M); b=re.search(r'^benefit: (.*)$',t,re.M)
    if not m or not ty: continue
    n+=1
    line=m[1]+(' '+b[1] if b else '')
    q=Q.search(line); s='Speed-up' in ty[1]
    sp+=s; both+=bool(q and s)
    if q and not s:
        hit+=1
        if len(sys.argv)>1: print(os.path.basename(f), '|', q[0], '|', line[max(0,q.start()-60):q.end()+50])
print(f"typed task files {n}; type Speed-up {sp}, of them with a word {both}; a word and no Speed-up {hit}")
