exec(open('main3.py').read().replace("print(s); out3","pass; out3").replace("    s=' '.join(str(x) for x in a); print(s); out2","    s=' '.join(str(x) for x in a); out2"))
import heapq
out5=[]
def Y(*a):
    s=' '.join(str(x) for x in a); print(s); out5.append(s)
smallines=collections.defaultdict(list)
for p in sm: smallines[p['clone']].append(p)
def is_lane_class(h):
    if h['step'] not in('build','lint') or not h.get('e'): return False
    if h['slot'] in('small','overflow'): return True
    if h['slot'] in('wide','room'):
        p=h['p']; return p is not None and (h['d']<60 or one(h))
    return False
def jobs_for(steps):
    J=[]
    for h in H:
        if h['slot'] not in('small','overflow','wide','room') or not h.get('e') or h['step'] not in steps: continue
        ok = h['slot'] in('small','overflow') or (h['p'] is not None and (h['d']<60 or one(h)))
        if not ok: continue
        arr=h['a']
        if h['p']: arr=min(arr,h['p']['a'])
        for s in smallines[h['clone']]:
            if abs(s['b']-h['a'])<=1.5 or abs(s['a']-(h['p']['a'] if h['p'] else h['a']))<=0.5: arr=min(arr,s['a'])
        w=wby_all.get(id(h)); 
        if w: arr=min(arr,w['a'])
        J.append(dict(arr=arr,start=h['a'],end=h['e'],svc=h['e']-h['a'],slot=h['slot'],obs=h['a']-arr))
    return sorted(J,key=lambda j:j['arr'])
wby_all={id(w['h']):w for w in A}
def run(J,tag):
    Y('###',tag,'jobs',len(J),'by slot taken',dict(collections.Counter(j['slot'] for j in J)),'observed pre-take wait s',round(sum(j['obs'] for j in J)),'(small-lane/overflow spans incl.)')
    # concurrency at arrival (service intervals, observed timeline)
    iv=sorted([(j['start'],1) for j in J]+[(j['end'],-1) for j in J]);it=[x[0] for x in iv];cu=list(itertools.accumulate(x[1] for x in iv))
    def conc(t):
        i=bisect.bisect_right(it,t)-1;return cu[i] if i>=0 else 0
    c=collections.Counter(min(conc(j['arr']-1e-3),3) for j in J)
    Y('  arrivals finding 0/1/2/3+ lane-class builds in service (observed, any slot):',dict(sorted(c.items())),'-> would use 2nd place if >=1:',c[1]+c[2]+c[3],' 3rd place if >=2:',c[2]+c[3])
    tm=sweep([(j['start'],j['end']) for j in J]);tt=sum(tm.values())
    Y('  share of window with 0/1/2/3+ lane-class builds in service:',{k:f"{100*v/tt:.1f}%" for k,v in sorted(collections.Counter({min(k,3):0}).items())} if False else None)
    agg=collections.Counter()
    for k,v in tm.items(): agg[min(k,3)]+=v
    Y('   ',{k:f"{100*v/tt:.1f}%" for k,v in sorted(agg.items())})
    for w in (1,2,3):
        free=[0.0]*w;heapq.heapify(free);tot=0;n5=0;mx=0;pend=0
        for j in J:  # FIFO by arrival
            f=heapq.heappop(free);st=max(f,j['arr']);wt=st-j['arr'];tot+=wt;mx=max(mx,wt);n5+=wt>2
            heapq.heappush(free,st+j['svc'])
        Y(f"   lane width {w} replay (FIFO, lane alone, no overflow): total wait {tot:.0f}s, jobs waiting >2s {n5}, max {mx:.0f}s")
    return J,conc
J1,conc1=run(jobs_for(('build','lint')),'lane-class = test build/clippy: small+overflow takers and wide/room takers short(<60s) or one-crate')
J2,conc2=run(jobs_for(('build','lint','check')),'as above plus cargo-test runs (check) of those kinds')
J0,conc0=run([j for j in jobs_for(('build','lint')) if j['slot'] in('small','overflow')],'only builds that took the lane/overflow (slot-small class)')
# memory at moments
Y('## memory (sampler anon GiB; header prices a lane-class build <=1.42 GiB; kill ~9.3 GiB) by number of lane-class builds in service at the sample (set 1)')
for k in (0,1,2,3):
    xs=[r for r in rows if min(conc1(r['t']),3)==k]
    if not xs: continue
    a=sorted(r['anon']/2**30 for r in xs); u=sorted(r['shared']['used']/2**30 for r in xs if r.get('shared'))
    Y(f"  {k}{'+' if k==3 else ''} in service: samples={len(xs)} anon med={a[len(a)//2]:.2f} p90={a[int(.9*len(a))-1]:.2f} max={a[-1]:.2f} | shared.used (all containers) med={u[len(u)//2]:.2f} p90={u[int(.9*len(u))-1]:.2f} max={u[-1]:.2f}")
# conditional on 2+ lane-class and 2 counted wide held
xs=[r for r in rows if conc1(r['t'])>=2 and nh(r['t'])>=2]
if xs:
    a=sorted(r['anon']/2**30 for r in xs);Y(f"  >=2 lane-class AND both wide held: samples={len(xs)} anon med={a[len(a)//2]:.2f} max={a[-1]:.2f}")
xs=[r for r in rows if conc1(r['t'])>=2]
Y('   samples with anon>=5.4 GiB overall in window:',sum(1 for r in rows if r['anon']/2**30>=5.4),'of',len(rows),'; overall anon max',round(max(r['anon'] for r in rows)/2**30,2),'; shared.used max',round(max(r['shared']['used'] for r in rows if r.get('shared'))/2**30,2))
open('part6.txt','w').write('\n'.join(out5))
