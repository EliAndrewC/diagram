import json,glob,bisect,statistics as st,datetime as D
def ts(s): return D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
L=[l.rstrip('\n').split('\t') for l in open(__import__('sys').argv[1])]
T=[ts(l[0]) for l in L]; 
def load(a,b):
    i,j=bisect.bisect_left(T,a-6),bisect.bisect_right(T,b+6)
    r=L[i:j]
    if not r: return None
    return [st.mean(float(x[k]) for x in r) for k in (1,2,3,4)]
R={}
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l or '"2026-12-2' not in l: continue
        try:v=json.loads(l)
        except: continue
        if v.get('t0','')<'2026-12-26T00' or v.get('make')!='builder-checks' or v.get('code',0)!=0: continue
        a,b=ts(v['t0']),ts(v['t1']); q=load(a,b)
        if q: R.setdefault(v['step'],[]).append((a,b-a,q))
def rank(x):
    o=sorted(range(len(x)),key=lambda i:x[i]); r=[0]*len(x)
    for k,i in enumerate(o): r[i]=k
    return r
def sp(x,y): return st.correlation(rank(x),rank(y))
for s in ('check:process-idents','check:md-size','check:spec-lint','tool-start','check:comment-form'):
    r=R.get(s,[])
    if len(r)<30: print(s,len(r)); continue
    d=[x[1] for x in r]
    print(s,len(r),'median %.2f'%st.median(d),'spearman cpu/io/mem/load1',[round(sp(d,[x[2][k] for x in r]),2) for k in range(4)])
    for lo,hi in((0,5),(5,15),(15,25),(25,40),(40,101)):
        g=[x[1] for x in r if lo<=x[2][0]<hi]
        if g: print('  cpu %d-%d n=%d median %.2f'%(lo,hi,len(g),st.median(g)))
    for h in ('02','03'):
        a=ts('2026-12-28T%s:00:00Z'%h); g=[x for x in r if a<=x[0]<a+3600]
        if g: print('  hour',h,len(g),'median %.2f'%st.median(x[1] for x in g),'load',[round(st.median(x[2][k] for x in g),1) for k in range(4)])
print('FIT')
for s in ('check:md-size','check:spec-lint','check:comment-form','check:process-idents'):
    r=R[s]; pts=[]
    r.sort(key=lambda x:x[2][0]); k=len(r)//12
    for i in range(12):
        g=r[i*k:(i+1)*k]; pts.append((st.mean(x[2][0] for x in g),st.median(x[1] for x in g)))
    b,a=st.linear_regression([p[0] for p in pts],[p[1] for p in pts])
    print(s,'a=%.3f b=%.4f K=%.1f'%(a,b,a/b),[(round(x),round(y,2)) for x,y in pts])
