exec(open('main3.py').read().replace("print(s); out3","pass; out3"))
import heapq
out4=[]
def Z(*a):
    s=' '.join(str(x) for x in a); print(s); out4.append(s)
# wait seconds vs state
wk=[w for w in A if w['h']['slot'] in('wide','overflow','room')]
ev3=sorted([(a,1) for a,b in counted+room]+[(b,-1) for a,b in counted+room]);evt3=[e[0] for e in ev3];cum3=list(itertools.accumulate(e[1] for e in ev3))
ev2=ev;
tmw=collections.Counter()
for w in wk:
    t=w['a']
    while t<w['b']:
        t2=min(w['b'],t+1); mid=(t+t2)/2
        i=bisect.bisect_right(evt,mid)-1; n=cum[i] if i>=0 else 0
        tmw[min(n,2)]+=t2-t; t=t2
tt=sum(tmw.values());Z('## wide-kind A-wait seconds by counted wide holds held at that second (sampled 1 s):',{k:f"{v:.0f}s {100*v/tt:.0f}%" for k,v in sorted(tmw.items())})
# sim jobs
wby={id(w['h']):w for w in wk}
jobs=[]
for h in H:
    if h['slot'] in('wide','overflow','room') and h.get('e'):
        w=wby.get(id(h))
        arr=min(w['a'],h['a']) if w else h['a']
        jobs.append(dict(arr=arr,svc=h['e']-h['a'],kind=h['step'],obs=(h['a']-arr)))
jobs.sort(key=lambda j:j['arr'])
kmed={}
for k in set(j['kind'] for j in jobs): kmed[k]=S.median([j['svc'] for j in jobs if j['kind']==k])
for j in jobs: j['pred']=kmed[j['kind']]
Z('jobs',len(jobs),'observed wait total s (wait before mark)',round(sum(j['obs'] for j in jobs)),'kind medians',{k:round(v,1) for k,v in kmed.items()})
def sim(k,key):
    free=[0.0]*k; heapq.heapify(free); pend=[]; i=0; t=0.0; res=[]
    n=len(jobs); done=0
    # event loop: pick next server free time; choose among arrived jobs by key
    while done<n:
        f=heapq.heappop(free)
        t=max(f,t if False else f)
        if not pend and i<n and jobs[i]['arr']>t: t=jobs[i]['arr']
        else: t=max(t,f)
        while i<n and jobs[i]['arr']<=t: heapq.heappush(pend,(key(jobs[i]),i)); i+=1
        if not pend:
            t=jobs[i]['arr']
            while i<n and jobs[i]['arr']<=t: heapq.heappush(pend,(key(jobs[i]),i)); i+=1
        _,j=heapq.heappop(pend); job=jobs[j]
        res.append((job,t-job['arr']))
        heapq.heappush(free,t+job['svc']); done+=1
    return res
def rep(name,res):
    tot=sum(w for j,w in res); 
    by=collections.defaultdict(float);cnt=collections.Counter()
    for j,w in res:
        b=bk(j['svc']);by[b]+=w;cnt[b]+=1
    Z(f"  {name}: total wait {tot:.0f}s ({tot/60:.0f} min); jobs waiting>5s {sum(1 for j,w in res if w>5)}; by own bucket "+', '.join(f"{n}:{by[n]:.0f}s" for _,_,n in B))
for k in (2,3):
    Z('servers',k)
    rep('FIFO (arrival order)',sim(k,lambda j:j['arr']))
    rep('shortest-first, oracle (own duration known)',sim(k,lambda j:(j['svc'],j['arr'])))
    rep('express by kind-median prediction <30 s first, else FIFO',sim(k,lambda j:(0 if j['pred']<30 else 1,j['arr'])))
    rep('shortest-first by kind-median prediction',sim(k,lambda j:(j['pred'],j['arr'])))
open('part5.txt','w').write('\n'.join(out4))
print('sum svc s',sum(j['svc'] for j in jobs),'max',max(j['svc'] for j in jobs), 'window s',NOW-W0)
r=sim(2,lambda j:j['arr']); 
big=sorted(r,key=lambda x:-x[1])[:3]; print([(j['arr']-W0,j['svc'],w) for j,w in big])
print(sorted(round(w) for j,w in r)[::300])
