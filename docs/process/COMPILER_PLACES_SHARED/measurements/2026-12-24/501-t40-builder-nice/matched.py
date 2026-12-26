# matched by crate: log(seconds) = (tier, crate set, crates compiled) + b log(load) + effect of T37 on each tier; stdlib only
import sys,random; sys.path.insert(0,__file__.rsplit('/',1)[0])
import importlib; an=importlib.import_module('windows')
import math,statistics as st,collections
W=an.W; bef=(W[0][1],W[2][2]); 
AFT={'D 8':(W[3][1],W[3][2]),'D+E 8-9':(W[3][1],W[4][2]),'F 6':(W[5][1],W[5][2])}
def rows(step,make,a,b):
    o=[]
    for p in an.u:
        if p['step']!=step or p['make']!=make or p['code']!=0 or p['only'] or not(a<=p['a']<b): continue
        s,_=an.net(p)
        if step=='build' and not p['comp'] or s<2: continue
        l=an.at(p['a'],p['b'],1)
        if not l>0: continue
        o.append(((make,p['crates'],p['comp'] if step=='build' else 0),math.log(s),math.log(l),p['a']))
    return o
def fit(B,A,noload=False):
    # within-key demeaning, OLS of y on (after, load)
    g=collections.defaultdict(list)
    for r in B: g[r[0]].append((r[1],0.0,r[2]))
    for r in A: g[r[0]].append((r[1],1.0,r[2]))
    X=[];n=[0,0];k=0
    for v in g.values():
        if len({x[1] for x in v})<2: continue
        k+=1; m=[st.mean(c) for c in zip(*v)]
        for x in v: X.append(tuple(a-b for a,b in zip(x,m))); n[int(x[1])]+=1
    if k<3: return None
    s=lambda i,j:sum(x[i]*x[j] for x in X)
    if noload: return s(0,1)/s(1,1),0,k,n
    d=s(1,1)*s(2,2)-s(1,2)**2
    return (s(0,1)*s(2,2)-s(0,2)*s(1,2))/d,(s(0,2)*s(1,1)-s(0,1)*s(1,2))/d,k,n
def boot(B,A,N=300):
    ks=sorted({r[0] for r in B}&{r[0] for r in A},key=str); gb=collections.defaultdict(list);ga=collections.defaultdict(list)
    for r in B:gb[r[0]].append(r)
    for r in A:ga[r[0]].append(r)
    random.seed(1);o=[]
    for _ in range(N):
        b=[];a=[]
        for i in range(len(ks)):
            k=random.choice(ks); b+=[((i,),)+r[1:] for r in gb[k]]; a+=[((i,),)+r[1:] for r in ga[k]]
        f=fit(b,a)
        if f:o.append(f[0])
    o.sort(); return o[int(.05*len(o))],o[int(.95*len(o))]
pc=lambda x:f"{100*(math.exp(x)-1):+.0f}%"
for step in('build','test'):
    for name,(a,b) in AFT.items():
        for make in('check-tier','builder-checks'):
            B=rows(step,make,*bef);A=rows(step,make,a,b); f=fit(B,A)
            if not f: print(step,name,make,'too few');continue
            r=fit(B,A,True); lo,hi=boot(B,A)
            print(f"{step:6}{name:8} {make:15} keys {f[2]:3} n {f[3][0]:4}/{f[3][1]:4}  raw {pc(r[0]):>5}  at like load {pc(f[0]):>5} [90% {pc(lo)}..{pc(hi)}]  load exponent {f[1]:.2f}")
# median load of the spans
for make in('check-tier','builder-checks'):
    print(make,'median load before',round(math.exp(st.median(r[2] for r in rows('build',make,*bef))),1),'after D',round(math.exp(st.median(r[2] for r in rows('build',make,*AFT['D 8']))),1))
