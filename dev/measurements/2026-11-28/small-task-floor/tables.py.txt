#!/usr/bin/env python3
"""Tables for small-task-floor.md from analyze.py's data.json. Read-only."""
import json,statistics as st,re,sys,os
d=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'data.json')))
T=list(d); STEPS=list(d[T[0]]['steps'])
K=['model','advisor','make','tool','wait']
def tot(x): return sum(x[k] for k in K)
print("## per task, per step: wall minutes on the builder's own clock (each second once) | model turns | make runs (transcript count) | output tokens\n")
for t in T:
    S=d[t]['steps']; W=sum(tot(S[s]) for s in STEPS)
    print('### %s  transcript wall %.1f min (booked %.1f)\n'%(t,d[t]['wall']/60,W/60))
    print('| step | min | % | model s | advisor s | fg make s | fg shell/edit s | waiting s | turns | calls | make runs | out tokens |\n|---|---|---|---|---|---|---|---|---|---|---|---|')
    for s in STEPS:
        x=S[s]; print('| %s | %.1f | %.0f%% | %.0f | %.0f | %.0f | %.0f | %.0f | %d | %d | %d | %d |'%(s,tot(x)/60,100*tot(x)/W,x['model'],x['advisor'],x['make'],x['tool'],x['wait'],x['turns'],x['calls'],x['makeruns'],x['out']))
    print('| all | %.1f | | %.0f | %.0f | %.0f | %.0f | %.0f | %d | %d | %d | %d |\n'%(W/60,*[sum(S[s][k] for s in STEPS) for k in K],sum(S[s]['turns'] for s in STEPS),sum(S[s]['calls'] for s in STEPS),sum(S[s]['makeruns'] for s in STEPS),sum(S[s]['out'] for s in STEPS)))
print('## across the six: minutes a step\n')
print('| step | '+' | '.join(T)+' | median | min-max | median share | sum | share of sum |\n|---|'+'---|'*(len(T)+5))
G=sum(tot(d[t]['steps'][s]) for t in T for s in STEPS)
for s in STEPS:
    v=[tot(d[t]['steps'][s])/60 for t in T]; sh=[100*tot(d[t]['steps'][s])/sum(tot(d[t]['steps'][q]) for q in STEPS) for t in T]
    print('| %s | '%s+' | '.join('%.1f'%x for x in v)+' | %.1f | %.1f-%.1f | %.0f%% | %.1f | %.0f%% |'%(st.median(v),min(v),max(v),st.median(sh),sum(v),100*sum(v)*60/G))
v=[sum(tot(d[t]['steps'][s]) for s in STEPS)/60 for t in T]
print('| all | '+' | '.join('%.1f'%x for x in v)+' | %.1f | %.1f-%.1f | | %.1f | |\n'%(st.median(v),min(v),max(v),sum(v)))
print('## across the six: what the clock was doing (kind), minutes\n')
print('| kind | '+' | '.join(T)+' | median | min-max | share of sum |\n|---|'+'---|'*(len(T)+3))
for k in K:
    v=[sum(d[t]['steps'][s][k] for s in STEPS)/60 for t in T]
    print('| %s | '%k+' | '.join('%.1f'%x for x in v)+' | %.1f | %.1f-%.1f | %.0f%% |'%(st.median(v),min(v),max(v),100*sum(v)*60/G))
print()
print('## model seconds by the size of the turn (a turn = one API message; its seconds = the gaps before its blocks)\n')
print('| task | turns | model min | turns under 8 s: n, min, share | 8-30 s: n, min | over 30 s: n, min | median s a turn | output tokens |\n|---|---|---|---|---|---|---|---|')
for t in T:
    pm=d[t]['permsg']; tot_s=sum(a for a,b in pm)
    a=[x for x,_ in pm if x<8]; b=[x for x,_ in pm if 8<=x<30]; c=[x for x,_ in pm if x>=30]
    print('| %s | %d | %.1f | %d, %.1f, %.0f%% | %d, %.1f | %d, %.1f | %.1f | %d |'%(t,len(pm),tot_s/60,len(a),sum(a)/60,100*sum(a)/tot_s,len(b),sum(b)/60,len(c),sum(c)/60,st.median([x for x,_ in pm]),sum(o for _,o in pm)))
print()
print('## read-only turns (a turn whose calls are all shell reads or Read: no write, no make, no agent)\n')
W=re.compile(r'(>\s*[\w$/.]|sed -i|perl -\S*i|python3 -|cat >|git checkout|\bcp |mkdir|\bmv |\brm |tee )')
print('| task | read-only turns | their model s (the latency batching could save, upper bound) | longest run of consecutive read-only turns | runs of 3+ : n, turns in them | context a turn: median k tokens |\n|---|---|---|---|---|---|')
for t in T:
    calls=d[t]['calls']; by={}
    for c in calls: by.setdefault(c['mid'],[]).append(c)
    seq=[]
    for mid,cs in by.items():
        ro=all((c['tk'] in('shell','read')) and not W.search(c['d']) for c in cs)
        seq.append((ro,d[t]['permid'].get(mid,0)))
    n=sum(1 for r,_ in seq if r); ms=sum(p for r,p in seq if r)
    runs=[];cur=0
    for r,_ in seq:
        if r: cur+=1
        else:
            if cur: runs.append(cur)
            cur=0
    if cur: runs.append(cur)
    big=[r for r in runs if r>=3]
    print('| %s | %d of %d | %.0f | %d | %d, %d | %.0f |'%(t,n,len(seq),ms,max(runs or [0]),len(big),sum(big),st.median(d[t]['ctx'])/1000))

print()
print('## fixed pieces, seconds on the builder\'s clock\n')
print('| task | first plan-section call (fg s) | advisor calls: n, s | review: dispatch s, wait s after the turn ended | steps 5+6 min | steps 5-9 min | steps 1-3 min | builder-done fg s (runs) | builder-checks fg/bg runs |\n|---|---|---|---|---|---|---|---|---|')
for t in T:
    cs=d[t]['calls']; S=d[t]['steps']
    ps=[c for c in cs if 'plan-section' in c['mk']]
    adv=[c['tool'] for c in cs if c['name']=='ADVISOR']
    ag=[c['tool'] for c in cs if c['name']=='Agent']
    bd=[c['tool'] for c in cs if 'builder-done' in c['mk']]
    bc=[('%.0f%s'%(c['tool'],'bg' if c['bg'] else '')) for c in cs if 'builder-checks' in c['mk']]
    f=lambda ks: sum(tot(S[s]) for s in STEPS if s[0] in ks)/60
    print('| %s | %.0f | %d, %.0f | %.0f, %.0f | %.1f | %.1f | %.1f | %s | %s |'%(t,ps[0]['tool'] if ps else 0,len(adv),sum(adv),sum(ag),S['6 decide+review']['wait'],f('56'),f('56789'),f('123'),', '.join('%.0f'%x for x in bd),', '.join(bc)))
