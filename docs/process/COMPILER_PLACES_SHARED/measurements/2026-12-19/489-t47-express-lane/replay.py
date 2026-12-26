# The short jobs' waits replayed from the window's Phase lines: wide places 4, lane 2 or 3, told as before and as 489 T47 tells.
# Arrivals as observed (open loop), service as observed, polled in arrival order; no charge for tokens or memory.
import json,sys,re,collections,heapq
from datetime import datetime
S=sys.argv[1]; P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
rows=json.load(open(S+'/rows.json'))
by=collections.defaultdict(list)
for r in rows:
    r['a']=P(r['t0']); r['b']=P(r['t1']) if r.get('t1') else r['a']; by[r.get('clone')].append(r)
jobs=[]
for cl,l in by.items():
    if not cl: continue
    l.sort(key=lambda r:r['a']); W=[r for r in l if r.get('step')=='slot-wait']; tells=[r for r in l if r.get('step')=='slot-tell']; seen=set()
    for r in l:
        s=r.get('step')
        if s not in('build','check','tool-build','lint','cover-build') or r.get('nested') or r.get('make') in('check-tier',): continue
        if s=='tool-build': near=[w for w in W if abs(w['b']-r['a'])<1.5]; arr=r['a']-sum(w['b']-w['a'] for w in near); d=r['b']-r['a']
        else: near=[w for w in W if w['a']>=r['a']-.5 and w['b']<=r['b']+.5]; arr=r['a']; d=r['b']-r['a']-sum(w['b']-w['a'] for w in near)
        ww=sum(w['b']-w['a'] for w in near); n=r.get('compiled'); d=max(d,.05)
        old='lane' if s=='lint' else 'wide'; new=old
        if s=='build':
            t=[x for x in tells if x.get('crates')==r.get('crates') and 0<=r['a']-x['b']<3]
            if t and t[-1]['code']==0: old='lane'
            new='none' if n==0 else 'lane' if n==1 else 'wide'
        elif s=='check':
            k=(r.get('sid'),r.get('task')); new='lane' if (cl,k) in seen else 'wide'; seen.add((cl,k))
        elif s=='tool-build' and d<1.5: new='none'
        jobs.append((arr,d,old,new,s,ww))
jobs.sort()
print('jobs',len(jobs),'observed wait min %.0f'%(sum(j[5] for j in jobs)/60),'of jobs under 30 s %.0f'%(sum(j[5] for j in jobs if j[1]<30)/60))
def run(which,lane,wide=4):
    free={'wide':wide,'lane':lane}; ends=[]; q=[]; i=0; wait=[0]*len(jobs)
    while i<len(jobs) or q:
        t=min(jobs[i][0] if i<len(jobs) else 1e18, ends[0][0] if ends else 1e18)
        while ends and ends[0][0]<=t: free[heapq.heappop(ends)[1]]+=1
        while i<len(jobs) and jobs[i][0]<=t:
            if jobs[i][which]!='none': q.append(i)
            i+=1
        left=[]
        for k in q:
            c=jobs[k][which]; place='lane' if c=='lane' and free['lane'] else 'wide' if free['wide'] else None
            if place: free[place]-=1; wait[k]=t-jobs[k][0]; heapq.heappush(ends,(t+jobs[k][1],place))
            else: left.append(k)
        q=left
    sh=[w for w,j in zip(wait,jobs) if j[1]<30]; x=sorted(w+j[1] for w,j in zip(wait,jobs) if j[4]=='build' and j[1]<30)
    return 'all %6.0f min  under-30s jobs %6.0f  waits>2s %4d  max %4.0f s  short build wall p50 %.1f p90 %.1f'%(sum(wait)/60,sum(sh)/60,sum(w>2 for w in wait),max(wait),x[len(x)//2],x[int(.9*len(x))])
for wide in (4,3,2):
    for name,w,l in (('told as before, lane 2',2,2),('told by T47,    lane 2',3,2),('told by T47,    lane 3',3,3)): print('wide',wide,name,run(w,l,wide))
