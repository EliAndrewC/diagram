# S1978: where the share of faults the plan review finds crosses the GM's bars (5% serious, 20% edge cases), each review at its own line count.
# usage: curve.py <dir of S1836's reviews.json, blocks.json, classes.py> <growth.json>
# Under a limit T: the share of the reviews of changes of fewer than T lines. At a size: a smooth curve on the log of the lines (a kernel of
# width .35 and .7, a logistic line, and the never-falling step curve). Drawn again 2,000 times, whole tasks at a time.
import json,sys,numpy as np
d,gr=sys.argv[1:3]; sys.dont_write_bytecode=True; sys.path.insert(0,d); from classes import CLASS
R=[r for r in json.load(open(d+'/reviews.json')) if r['code'] and r['n']>0]; B=json.load(open(d+'/blocks.json'))
cl={(b['commit'],b['t0'],b['task']):i for i,b in enumerate(B)}
idx=[cl.get((r['commit'],r['t0'],r['task'])) for r in R]; c=[None if i is None else CLASS[i] for i in idx]
G={g['i']:g for g in json.load(open(gr))}
def ratio(g): return g['before']/(g['before']+g['after'])
# a block whose lines are mostly typed after it (under .4) held other work then, or none: its size there cannot be read
known={i:ratio(g) for i,g in G.items() if g['checked'] and g['lines'] and g['before']+g['after']>=.7*g['lines'] and ratio(g)>=.4}
rng=np.random.default_rng(1978); pool={k:[v for i,v in known.items() if CLASS[i]==k] for k in 'SEP'}
N0=np.array([r['n'] for r in R],float)
def grown():
    # a block with no share of its own takes one drawn from the blocks of its class that have one
    n=N0.copy()
    for j,i in enumerate(idx):
        if i is not None: n[j]=max(1,round(n[j]*(known[i] if i in known else rng.choice(pool[CLASS[i]]))))
    return n
Y={a:np.array([x==a for x in c],float) for a in 'SE'}
tk={}
for j,r in enumerate(R): tk.setdefault(r['task'],[]).append(j)
T=[np.array(v) for v in tk.values()]
g=np.linspace(0,np.log(3000),500); X=np.exp(g)
def under(n,w,y,p):
    u=np.unique(n); ix=np.searchsorted(u,n); a=np.cumsum(np.bincount(ix,w,len(u))); s=np.cumsum(np.bincount(ix,w*y,len(u)))
    ok=np.where((a>0)&(s<p*a-1e-9))[0]
    return 0 if not len(ok) else np.inf if ok[-1]==len(u)-1 else u[ok[-1]+1]
def kern(h):
    def f(n,w,y):
        u,ix=np.unique(n,return_inverse=True); K=np.exp(-.5*((g[:,None]-np.log(u)[None,:])/h)**2)
        return (K@np.bincount(ix,w*y,len(u)))/(K@np.bincount(ix,w,len(u)))
    return f
def logit(n,w,y):
    L=np.log(n); A=np.c_[np.ones(len(n)),L]; b=np.array([np.log(.1),0.])
    for _ in range(25):
        q=1/(1+np.exp(-A@b)); b=b+np.linalg.solve((A*(w*q*(1-q))[:,None]).T@A,A.T@(w*(y-q)))
    return 1/(1+np.exp(-(b[0]+b[1]*g)))
def iso(n,w,y):
    u,ix=np.unique(n,return_inverse=True); W=np.bincount(ix,w,len(u)); S=np.bincount(ix,w*y,len(u)); st=[]
    for i in np.nonzero(W)[0]:
        a=[S[i],W[i],u[i]]
        while st and st[-1][0]*a[1]>=a[0]*st[-1][1]: b=st.pop(); a=[a[0]+b[0],a[1]+b[1],b[2]]
        st.append(a)
    lo=np.array([s[2] for s in st]); v=np.array([s[0]/s[1] for s in st]); return v[np.clip(np.searchsorted(lo,X,side='right')-1,0,None)]
def first(f,p): j=np.where(f>=p)[0]; return X[j[0]] if len(j) else np.inf
M=2000; D=[np.bincount(rng.integers(0,len(T),len(T)),minlength=len(T)) for _ in range(M)]
who=np.empty(len(R),int)
for t,v in enumerate(T): who[v]=t
say=lambda x:'none' if np.isinf(x) else f'{x:.0f}'
AT=(5,10,25,40,50,65,75,90,100,110,125,150,175,200,250,300,500,1000)
for title,sizes in (('lines as handed in',lambda:N0),('blocked changes at their lines when the block came',grown)):
    print(f'\n## {title}: {len(R)} reviews, {len(T)} tasks, serious {int(Y["S"].sum())}, edge {int(Y["E"].sum())}')
    one=np.ones(len(R)); pts=[sizes() for _ in range(1 if title=='lines as handed in' else 200)]; mid=lambda f:np.median([f(m) for m in pts],axis=0)
    draws=[(sizes(),d_[who].astype(float)) for d_ in D]
    for a,p,name in (('S',.05,'serious, 5%'),('E',.20,'edge cases, 20%')):
        print(f'\n| {name}: the first size that crosses it | point | 95% of the draws | draws that never cross |\n|---|---|---|---|')
        for nm,f in (('share UNDER the limit',None),('at a size, kernel .35',kern(.35)),('at a size, kernel .7',kern(.7)),('at a size, logistic',logit),('at a size, never-falling steps',iso)):
            g1=(lambda n,w:under(n,w,Y[a],p)) if f is None else (lambda n,w:first(f(n,w,Y[a]),p))
            v=np.sort([g1(m,w) for m,w in draws]); print(f'| {nm} | {say(mid(lambda m:g1(m,one)))} | {say(v[int(.025*M)])} to {say(v[int(.975*M)])} | {100*np.mean(np.isinf(v)):.0f}% |')
    print('\n| limit or size | reviews under | serious under | edge under | serious AT (kernel .35) | serious AT (logistic) | edge AT (kernel .35) |\n|---|---|---|---|---|---|---|')
    cur={(a,k):np.array([f(m,w,Y[a]) for m,w in draws]) for a in 'SE' for k,f in (('k',kern(.35)),('l',logit))}
    pt={(a,k):mid(lambda m:f(m,one,Y[a])) for a in 'SE' for k,f in (('k',kern(.35)),('l',logit))}
    ci=lambda q:f'({100*np.percentile(q,2.5):.0f}-{100*np.percentile(q,97.5):.0f})'
    for t in AT:
        j=np.argmin(abs(X-t)); cells=[]
        for a in 'SE': cells.append(f'{100*mid(lambda m:Y[a][m<t].mean()):.1f}% '+ci([(w*(m<t)*Y[a]).sum()/max(1,(w*(m<t)).sum()) for m,w in draws]))
        at=lambda a,k:f'{100*pt[a,k][j]:.1f}% '+ci(cur[a,k][:,j])
        print(f'| {t} | {mid(lambda m:(m<t).sum()):.0f} | {cells[0]} | {cells[1]} | {at("S","k")} | {at("S","l")} | {at("E","k")} |')
    for a,nm in (('S','serious'),('E','edge')):
        z=mid(lambda m:np.sort(m[Y[a]==1])); print(f'smallest changes with one, {nm}: {", ".join(f"{x:.0f}" for x in z[:6])}')
    print('largest change with no serious fault found:',int(N0[Y['S']==0].max()))
k=[known[i] for i in known if CLASS[i]=='S']; print('\nshare of its final lines a change blocked as serious held at the block:',len(k),'read, median',round(float(np.median(k)),2),'mean',round(float(np.mean(k)),2),'; edge',len(pool['E']),round(float(np.median(pool['E'])),2),round(float(np.mean(pool['E'])),2),'; paper',len(pool['P']),round(float(np.median(pool['P'])),2))
