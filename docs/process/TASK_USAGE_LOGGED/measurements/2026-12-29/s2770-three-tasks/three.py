# the three tasks part by part, their tokens beside the usage log's, and what the 5-minute cache saved and lost since its landing
import json,sys,collections as C

from ttl import R,calls,p,W
T=json.load(open(W+'tasks.json'));tot=sum(t[0] for t in T)
G={'git':'code and git','code':'code and git','process pages':'process pages','rules and brief':'rules, brief, plan section','opening':'the opening','own words':'its own words, carried on','editing':'what editing scripts print','specs':'specs'}
log=C.defaultdict(int);last={}
for l in open('/diagram/.git/l7r-events/usage/usage.jsonl'):
    if '"parts"' in l and '"tasks"' in l:
        d=json.loads(l);k=(d['feature'],*d['tasks'])
        if d.get('after'): log[k]+=d['tokens']['total']
        elif isinstance(d['tokens'],dict): last[k]=d['tokens']['total']
def show(name,ts):
    q=C.Counter();s=0
    for t in ts:
        for f in t[8]:
            r=R[f]
            if r['who']!='builder': q['reviews']+=r['price']/1e3;continue
            q['written by the model']+=r['out']/1e3;q['cache lost and written again']+=r['again']/1e3
            for a,b in r['parts'].items(): q[G.get(a,'checks, hand-in, others')]+=(b[0]+b[1])/1e3
        s+=t[0]
    print(name,round(s),{a:f'{b:.0f} ({b/s:.0%})' for a,b in q.most_common()})
for k in('532 T24','532 T22','standalone S2570'):
    show(k,[t for t in T if t[1]==k]); a,b=k.split(); mine=sum(sum(R[f]['tot'].values()) for t in T if t[1]==k for f in t[8]); print('   tokens M here',round(mine/1e6,2),'log',round((last.get((a,b),0)+log[(a,b)])/1e6,2))
show('all 106',T)
S=[r for r in R.values() if r['who']=='builder' and '/subagents/' not in r['f'] and r['t0']>='2026-12-28T21:00']
w=lost=0;gap=n=0;ev=[]
for r in S:
    c=calls(r['f'])
    if not any(x['w5'] for x in c): continue
    n+=1;g=False
    w+=sum(x['w5'] for x in c)
    for a,b in zip(c,c[1:]):
        if p(b['t'])-p(a['end'])>270: g=True
        A=a['r']+a['w5']
        if b['r']<.6*A and A>30000: lost+=A-b['r']; ev.append((r['task'][1],A-b['r']))
    gap+=g
print('since the 5-minute cache:',n,'builders, over 270 s once:',gap,'; written M',w/1e6,'lost M',lost/1e6,'without T38',sum(x for t,x in ev if t!='T38')/1e6,len(ev))
print('price at 5 min M',w*1.25/1e6,'at an hour',(w-lost)*2/1e6+lost*.05/1e6,'could be, no gap',(w-lost)*1.25/1e6+lost*.05/1e6)
