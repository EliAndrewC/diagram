# How many tokens of the lane's own: the window's jobs replayed as T47 tells them (`replay.py`'s jobs), four wide places and two of the lane,
# each lane build wanting a first token at its start. THE WORST CASE: while any long build runs, every common token is held to its end, so
# a lane build starts only on one of the lane's own; with no long build running a common one is free. Nothing charged to the long builds.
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

def share(own,wide=4,lane=2):
    free={'wide':wide,'lane':lane}; ends=[]; q=[]; i=0; held=0; longs=0; toks=[]; want=n=wants=two=0; waited=[]; at={}; run=0; last=None; busy=collections.Counter()
    need={}
    while i<len(jobs) or q or ends or toks:
        t=min(jobs[i][0] if i<len(jobs) else 1e18, ends[0][0] if ends else 1e18)
        if last is not None: busy[min(run,4),longs>0]+=t-last
        last=t
        while ends and ends[0][0]<=t:
            _,place,k=heapq.heappop(ends); free[place]+=1
            if jobs[k][3]=='lane':
                run-=1; held-=at.pop(k)
            else: longs-=1
        while i<len(jobs) and jobs[i][0]<=t:
            if jobs[i][3]!='none': q.append(i)
            i+=1
        left=[]
        for k in q:
            c=jobs[k][3]; place='lane' if c=='lane' and free['lane'] else 'wide' if free['wide'] else None
            if not place: left.append(k); continue
            free[place]-=1
            if c=='lane': toks.append((k,place,t)); run+=1; n+=1; two+=run>1; wants+=longs>0
            else: longs+=1; heapq.heappush(ends,(t+jobs[k][1],place,k))
        q=left; keep=[]
        for k,place,since in toks:
            if longs==0 or held<own: at[k]=int(longs>0); held+=at[k]; waited.append(t-since); heapq.heappush(ends,(t+jobs[k][1],place,k))
            else: keep.append((k,place,since))
        toks=keep
    x=sorted(waited); tot=sum(busy.values())
    return 'own %d: lane builds %d, %d starting beside a long build, %d beside another lane build; waited for a token %.0f min, %d over 2 s, p90 %.1f max %.0f s; window with 1/2/3+ lane builds beside a long one %s'%(own,n,wants,two,sum(x)/60,sum(w>2 for w in x),x[int(.9*len(x))],x[-1],'/'.join('%.1f%%'%(100*sum(v for (r,l),v in busy.items() if l and (r==m or m==3 and r>3))/tot) for m in (1,2,3)))
for own in (0,1,2,3): print(share(own))
