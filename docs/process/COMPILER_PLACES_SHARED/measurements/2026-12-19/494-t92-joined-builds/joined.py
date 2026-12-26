# `make builder-checks`' builds joined, replayed: joined.py <scratch dir with 489 T47's rows.json (its phase.py)>
# CLOSED LOOP: each builder-checks run starts when it did, and each of its jobs the observed gap after the one before it ended (its
# tests stand in the gaps); every other job arrives as observed. Four wide places, two of the lane, first in first out, told as 489 T47
# tells. JOINED: the jobs of one step (edited builds | dependents' checks | dependents' builds) and family are one wide job. `speed` is
# how much faster a joined build is than its parts' compiles one after another: 1 counts the waits alone. Nothing charged for tokens.
import json,sys,collections,heapq
from datetime import datetime
S=sys.argv[1]; P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
rows=json.load(open(S+'/rows.json')); by=collections.defaultdict(list)
for r in rows: r['a']=P(r['t0']); r['b']=P(r['t1']) if r.get('t1') else r['a']; by[r.get('clone')].append(r)
fam=lambda r:(r.get('crates') or ['?/?'])[0].split('/')[1:2]
fixed=[];runs=[]
for cl,l in by.items():
    if not cl: continue
    l.sort(key=lambda r:r['a']); W=[r for r in l if r['step']=='slot-wait']; mine=[]; seen=set(); prev=None; seg=0; names=set(); last=None
    for r in l:
        s=r['step']; own=r.get('make')=='builder-checks'
        if own and s=='format' and last!='format': seg+=1; names=set()
        if own and s!='slot-wait' and s!='slot-tell': last=s
        if s not in('build','check','tool-build','lint','cover-build') or r.get('nested') or r.get('make')=='check-tier': continue
        if s=='tool-build': near=[w for w in W if abs(w['b']-r['a'])<1.5]; arr=r['a']-sum(w['b']-w['a'] for w in near); d=r['b']-r['a']
        else: near=[w for w in W if w['a']>=r['a']-.5 and w['b']<=r['b']+.5]; arr=r['a']; d=r['b']-r['a']-sum(w['b']-w['a'] for w in near)
        d=max(d,.05); n=r.get('compiled'); k='lane' if s=='lint' else 'wide'
        if s=='build': k='none' if n==0 else 'lane' if n==1 else 'wide'
        elif s=='check': t=(cl,r.get('sid'),r.get('task')); k='lane' if t in seen else 'wide'; seen.add(t)
        elif s=='tool-build' and d<1.5: k='none'
        if not own or s not in('build','check'): fixed.append((arr,d,k)); continue
        c=(s,str(r['crates']))
        if c in names or s!=prev: seg+=1; names=set()
        names.add(c); prev=s
        mine.append((arr,r['b'],d,k,s,(seg,s,str(fam(r)))))
    cur=[]
    for j in mine:
        if cur and j[0]-cur[-1][1]>240: runs.append(cur); cur=[]
        cur.append(j)
    if cur: runs.append(cur)
def shape(run,joined,speed):
    # joined: False, 'all', or 'wide' - only a group holding a build that takes a wide place anyway
    wideg={j[5] for j in run if j[3]=='wide'}
    out=[];end=run[0][0]
    for j in run:
        gap=max(0,j[0]-end); end=j[1]
        if joined and out and out[-1][3]==j[5] and (joined!='wide' or j[5] in wideg): # the same step and family: into that call; its gap (a test run) still passes
            o=out[-1]; o[1]+=j[2]; o[4]+=gap; o[5]+=1; o[2]='wide' if 'none' not in(o[2],j[3]) or o[2]!=j[3] else 'none'
        else: out.append([gap,j[2],j[3],j[5],0,1])
    for o in out:
        if o[5]>1: o[1]/=speed
    return run[0][0],out
def sim(joined,speed=1,wide=4,lane=2):
    R=[shape(r,joined,speed) for r in runs]; free={'wide':wide,'lane':lane}; ev=[];q=[];seq=0;wait=0;fw=0;done=[0]*len(R);held=0
    def push(t,*x):
        nonlocal seq; seq+=1; heapq.heappush(ev,(t,seq,*x))
    for a,d,k in fixed:
        if k!='none': push(a,'fix',d,k,-1,0)
    for i,(t,o) in enumerate(R): push(t+o[0][0],'run',o[0][1],o[0][2],i,0)
    def nxt(t,i,n):
        o=R[i][1]; t+=o[n][4]
        if n+1<len(o): push(t+o[n+1][0],'run',o[n+1][1],o[n+1][2],i,n+1)
        else: done[i]=t-R[i][0]
    while ev:
        t,_,w,d,k,i,n=heapq.heappop(ev)
        if w=='end':
            free[k]+=1
            if i>=0: nxt(t,i,n)
        elif w=='nil': nxt(t,i,n)
        elif k=='none': push(t+d,'nil',0,k,i,n)
        else: q.append((t,d,k,i,n))
        left=[]
        for x in q:
            a,d,k,i,n=x; p='lane' if k=='lane' and free['lane'] else 'wide' if free['wide'] else None
            if not p: left.append(x); continue
            free[p]-=1; push(t+d,'end',0,p,i,n)
            if i>=0: wait+=t-a
            else: fw+=t-a
        q=left
    x=sorted(done); n=len(x); f=lambda v:'%.1f'%(v/60)
    return f'runs {n} wall sum {f(sum(x))} p50 {f(x[n//2])} p90 {f(x[int(.9*n)])} | their waits {f(wait)} | others waits {f(fw)} min'
J=[j for r in runs for j in r]; print('runs',len(runs),'jobs',len(J),'compile min',round(sum(j[2] for j in J)/60,1),collections.Counter(j[3] for j in J))
g=collections.Counter(); 
for r in runs: 
    for o in shape(r,'all',1)[1]: g[min(o[5],20)]+=1
print('calls after joining',sum(g.values()),'by crates joined (20=20+)',sorted(g.items()))
for wide in(4,3):
    print('wide places',wide); print('  crate by crate          ',sim(False,wide=wide))
    for how in('all','wide'):
        for sp in(1,1.1,1.17,1.25,1.5,2): print(f'  joined {how:<4} speed {sp:<5}',sim(how,sp,wide=wide))
