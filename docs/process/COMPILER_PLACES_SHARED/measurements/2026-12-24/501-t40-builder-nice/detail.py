import sys,importlib,random,math,collections,statistics as st; sys.path.insert(0,__file__.rsplit('/',1)[0])
import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): d=importlib.import_module('matched')
an=d.an; W=d.W; bef=d.bef; pc=d.pc
def effs(B,A,N=400,seed=1):
    ks=sorted({r[0] for r in B}&{r[0] for r in A},key=str); gb=collections.defaultdict(list);ga=collections.defaultdict(list)
    for r in B:gb[r[0]].append(r)
    for r in A:ga[r[0]].append(r)
    random.seed(seed);o=[]
    for _ in range(N):
        b=[];a=[]
        for i in range(len(ks)):
            k=random.choice(ks); b+=[((i,),)+r[1:] for r in gb[k]]; a+=[((i,),)+r[1:] for r in ga[k]]
        f=d.fit(b,a); o.append(f[0] if f else 0)
    return o
A8=(W[3][1],W[3][2]); B8=(W[1][1],W[1][2]); ALL=(W[3][1],W[4][2])
print('promotion against builders, builds, at like load (ratio of the two effects)')
for n,b,a in[('35 h before v 8 after',bef,A8),('35 h before v 8-9 after',bef,ALL),('8 v 8',B8,A8)]:
    R={}
    for m in('check-tier','builder-checks'):
        B=d.rows('build',m,*b);A=d.rows('build',m,*a);f=d.fit(B,A);R[m]=(f,effs(B,A,seed=len(m)))
        if f: s=sorted(R[m][1]); print(f"  {n:24}{m:15} keys {f[2]} n {f[3]} {pc(f[0])} [{pc(s[20])}..{pc(s[380])}] load exp {f[1]:.2f}")
    if all(R[m][0] for m in R):
        x=sorted(p-q for p,q in zip(R['check-tier'][1],R['builder-checks'][1])); print('   promotion relative to builders',pc(R['check-tier'][0][0]-R['builder-checks'][0][0]),f"[{pc(x[20])}..{pc(x[380])}]")
print('how far a build slows as load rises: exponent within each side')
def slope(R):
    g=collections.defaultdict(list)
    for r in R:g[r[0]].append((r[1],r[2]))
    X=[(y-st.mean(q[0] for q in v),l-st.mean(q[1] for q in v)) for v in g.values() if len(v)>1 for y,l in v]
    return sum(y*l for y,l in X)/sum(l*l for y,l in X),len(X)
for m in('check-tier','builder-checks'):
    for step in('build','test'):
        print(' ',m,step,'before %.2f (n %d)'%slope(d.rows(step,m,*bef)),'after %.2f (n %d)'%slope(d.rows(step,m,*ALL)))
print("promotion's run minutes by what they went on (each run waited on; a wide build of all crates or none)")
for n,a,b in W:
    R=[(an.ts(r['utc'])-r['minutes']*60,an.ts(r['utc'])) for r in an.runs if a<=an.ts(r['utc'])<b and r['minutes']<150]
    tot=sum(y-x for x,y in R); c=collections.Counter()
    ph=[p for p in an.u if p['make']=='check-tier' and p['step'] in('build','test','slot-wait')]
    for x,y in R:
        iv=[p for p in ph if p['a']<y and p['b']>x]
        t=x
        while t<y:
            k={p['step'] for p in iv if p['a']<=t<p['b']}
            c['slot wait' if 'slot-wait' in k else 'build' if 'build' in k else 'test' if 'test' in k else 'neither']+=2; t+=2
    print(f"  {n:22} {tot/60:5.0f} min",{k:f"{100*v/tot:.0f}%" for k,v in c.most_common()})
print('whole-pool runs, 60 crates or more tested, green or red'); 
import re
for n,a,b in W:
    v=[]
    for r in an.runs:
        if a<=an.ts(r['utc'])<b and r['minutes']<150:
            t=open(r['attempt'],errors='replace').read()
            if len(re.findall('test on ',t))>=60: v.append(r['minutes'])
    if v: print(f"  {n:22} n {len(v)} median {st.median(v):.1f} of {sorted(v)}")
