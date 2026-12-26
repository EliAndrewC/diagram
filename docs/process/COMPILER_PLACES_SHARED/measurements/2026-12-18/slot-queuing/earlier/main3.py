exec(open('main2.py').read().replace("print(s); out2","pass; out2").replace("print(s); out.append","out.append"))
import io
out3=[]
def R(*a):
    s=' '.join(str(x) for x in a); print(s); out3.append(s)
N=int((NOW-W0)//60)
def ivs(sel): return [(max(h['a'],W0),min(h['e'],NOW)) for h in sel if h.get('e') and h['e']>W0]
counted=ivs([h for h in holds if h['slot'] in('wide','overflow')])
room=ivs([h for h in holds if h['slot']=='room'])
def sweep(intervals,t0=W0,t1=NOW):
    ev=[]
    for a,b in intervals:
        if b>a: ev+= [(a,1),(b,-1)]
    ev.sort(); cur=0; last=t0; tm=collections.Counter()
    for t,d in ev:
        t=min(max(t,t0),t1)
        tm[cur]+=t-last; last=t; cur+=d
    tm[cur]+=t1-last; return tm
tm=sweep(counted); tot=sum(tm.values())
R('## 6 utilization over',round(tot/3600,2),'h; counted wide holds (wide+overflow) held at once, share of time:',{k:f"{100*v/tot:.1f}%" for k,v in sorted(tm.items())})
tm2=sweep(counted+room);R('   with room slot counted too:',{k:f"{100*v/tot:.1f}%" for k,v in sorted(tm2.items())})
R('   room alone:',{k:f"{100*v/tot:.1f}%" for k,v in sorted(sweep(room).items())})
hm=sum(b-a for a,b in counted)/60;R('   counted wide hold-minutes',round(hm,1),'=',round(100*hm/(tot/60)/2,1),'% of 2 slots x window')
R('   unmatched wide holds with no end (excluded):',sum(1 for h in H if h['slot'] in('wide','overflow') and not h.get('e')),'of',sum(1 for h in H if h['slot'] in('wide','overflow')))
# per-minute waiters
def per_min(intervals):
    arr=[0.0]*(N+1);mx=[0]*(N+1)
    for a,b in intervals:
        a=max(a,W0);b=min(b,NOW)
        if b<=a: continue
        m=int((a-W0)//60)
        while m<=int((b-W0)//60) and m<=N:
            lo=max(a,W0+60*m);hi=min(b,W0+60*m+60)
            if hi>lo: arr[m]+=(hi-lo)/60
            m+=1
    return arr
isb=lambda c:c.split('/')[-1].startswith('b') and c.split('/')[-1][1:].isdigit()
wa=[(w['a'],w['b']) for w in A if isb(w['clone'])]
wa_all=[(w['a'],w['b']) for w in A]
wb=[(w['a'],w['b']) for w in waits if w['kind']=='B' and isb(w['clone'])]
pa=per_min(wa);pall=per_min(wa_all);pb=per_min(wb)
R('## 1a builders in a slot wait (type A = waiting for a slot; builder trees b1-b9)')
R('   builder-minutes blocked:',round(sum(pa),1),'; all clones incl coordinator/land/check:',round(sum(pall),1),'; window minutes',N)
R('   minutes with >=0.5 builder waiting (avg over the minute):',sum(1 for x in pa if x>=.5),' >=1:',sum(1 for x in pa if x>=1),' >=2:',sum(1 for x in pa if x>=2),'max',round(max(pa),2))
R('   type B (token-pool wait after take, also a slot-wait line) builder-minutes:',round(sum(pb),1))
# pool log replay
ev=[]
for l in open('/diagram/.git/builder-pool.log'):
    try:d=json.loads(l)
    except:continue
    ev.append(d)
st={};timeline=[];cap=None
for d in ev:
    if 'builders' in d: capv=d['builders']
    t=d.get('tree','')
    if not isb(t) : 
        continue
    e=d['event'];ts=T(d['utc'])
    if e in('take','adopt','rehold'): st[t]=1
    elif e in('release','discard','hand-release'): st[t]=0
    else: continue
    timeline.append((ts,sum(st.values()),capv))
# per minute held trees (value at start of each second sampling by 10s grid)
def at(ts):
    i=bisect.bisect_right([x[0] for x in timeline],ts)-1
    return timeline[i][1:] if i>=0 else (0,5)
tl_t=[x[0] for x in timeline]
held_m=[];free_m=[]
free_cap_min=0;free_phys_min=0;both=0;hs=collections.Counter()
for m in range(N):
    for s in range(6):
        ts=W0+60*m+10*s+5
        i=bisect.bisect_right(tl_t,ts)-1
        held,cp=timeline[i][1:]
        hs[held]+=1/6
        free_cap_min+=max(cp-held,0)/6; free_phys_min+=(9-held)/6
        if max(cp-held,0)>0 and pa[m]>0: both+=1/6
R('## 1b pool builder trees (replay of builder-pool.log take/release on b1-b9; final state matches builder-pool.json)')
R('   held-trees distribution (minutes):',{k:round(v) for k,v in sorted(hs.items())})
R('   free-under-cap tree-minutes (cap - held, cap 5 until 2026-12-17T23:19:16Z then 6):',round(free_cap_min),'; physical free of 9 b-trees tree-minutes:',round(free_phys_min))
R('   minutes with a free-under-cap tree AND >=1 builder in a slot wait:',round(both))
R('   count-refused events in window (cap full, a take refused):',sum(1 for d in ev if d['event']=='count-refused' and T(d['utc'])>=W0),'; memory-refused:',sum(1 for d in ev if d['event']=='memory-refused' and T(d['utc'])>=W0))
# csv
with open('perminute.csv','w') as f:
    f.write('minute_utc,builders_in_slot_wait,builders_in_token_wait,held_trees,cap,free_under_cap\n')
    for m in range(N):
        ts=W0+60*m+30;i=bisect.bisect_right(tl_t,ts)-1;held,cp=timeline[i][1:]
        f.write(f"{D.datetime.fromtimestamp(W0+60*m,D.timezone.utc):%Y-%m-%dT%H:%MZ},{pa[m]:.2f},{pb[m]:.2f},{held},{cp},{max(cp-held,0)}\n")
# sampler
rows=[]
for l in open('/diagram/.git/l7r-events/samples/mem-samples.jsonl'):
    try:d=json.loads(l)
    except:continue
    t=T(d['utc'])
    if W0<=t<=NOW: d['t']=t;rows.append(d)
cs=sorted(counted); import itertools
def nheld(t,iv=counted): return sum(1 for a,b in iv if a<=t<b)
starts=sorted(a for a,b in counted)
# faster via sweep arrays
ev=sorted([(a,1) for a,b in counted]+[(b,-1) for a,b in counted]); evt=[e[0] for e in ev]
cum=list(itertools.accumulate(e[1] for e in ev))
def nh(t):
    i=bisect.bisect_right(evt,t)-1
    return cum[i] if i>=0 else 0
g=collections.defaultdict(list)
prev=None
for r in rows:
    k=min(nh(r['t']),2); 
    d=dict(load=r['load1'],cpu=None,rustc=r['rustc'],anon=r['anon']/2**30,memfull=None)
    if prev and 5<=r['t']-prev['t']<=20:
        d['cpu']=(r['cpu_some_us']-prev['cpu_some_us'])/1e6/(r['t']-prev['t'])
        d['memfull']=(r['mem_full_us']-prev['mem_full_us'])/1e6/(r['t']-prev['t'])
    prev=r
    g[k].append(d)
R('## 6b sampler (10 s rows, load1 = 1-min load average; cores 22) by counted wide holds at sample time; n rows',len(rows))
def med(v): return S.median(v) if v else float('nan')
def p90(v): v=sorted(v);return v[int(.9*len(v))-1] if v else float('nan')
for k in (0,1,2):
    L=[d['load'] for d in g[k]];C=[d['cpu'] for d in g[k] if d['cpu'] is not None];RC=[d['rustc'] for d in g[k]];MF=[d['memfull'] for d in g[k] if d['memfull'] is not None]
    R(f"   {k} held: rows={len(L)} ({100*len(L)/len(rows):.0f}%) load1 mean={S.mean(L):.1f} med={med(L):.1f} p90={p90(L):.1f} | cpu_some stall s/s mean={S.mean(C):.2f} p90={p90(C):.2f} | rustc mean={S.mean(RC):.1f} | anon GiB mean={S.mean([d['anon'] for d in g[k]]):.2f} | mem_full s/s mean={S.mean(MF):.3f}")
Ld=[d['load'] for k in (0,1) for d in g[k]]; R('   not-both (0 or 1 held): load1 mean',round(S.mean(Ld),1),'med',med(Ld)); R('   both held (2): load1 mean',round(S.mean([d['load'] for d in g[2]]),1),'; share of rows load1>22 cores: both',round(100*sum(1 for d in g[2] if d['load']>22)/len(g[2])),'% vs not',round(100*sum(1 for x in Ld if x>22)/len(Ld)),'%')
open('part4.txt','w').write('\n'.join(out3))
pickle.dump((counted,room,waits,H),open('res3.pkl','wb'))
