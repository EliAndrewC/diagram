import json,collections,statistics as st,sys
import os; W=os.environ['OUT']+'/'
R=[json.loads(l) for l in open(W+'runs.jsonl')]
by={r['f']:r for r in R}
G=collections.defaultdict(list)
for r in R:
    if r['who']=='builder' and r['task']:
        k=' '.join(r['task'][:2]); G[k].append(r)
kids=collections.defaultdict(list)
for r in R:
    if '/subagents/' in r['f']: kids[r['f'].split('/subagents/')[0]+'.jsonl'].append(r)
# tasks landed 21:00Z-03:55Z, from the usage log (last whole line)
U={}
for l in open('/diagram/.git/l7r-events/usage/usage.jsonl'):
    if '"tasks"' not in l or '"parts"' not in l: continue
    d=json.loads(l)
    if d.get('after'): continue
    for t in d['tasks']: U[d['feature']+' '+t]=d['utc']
rows=[]
for k,rs in G.items():
    u=U.get(k,'')
    if not('2026-12-28T21:00'<=u<'2026-12-29T03:55'): continue
    allr=rs+[c for r in rs for c in kids[r['f']]]
    rows.append((sum(r['price'] for r in allr)/1e3,k,len(rs),len(allr)-len(rs),sum(r['price'] for r in rs)/1e3,sum(r['n'] for r in allr),u,rs[0]['model'],[r['f'] for r in allr]))
rows.sort(reverse=True)
json.dump(rows,open(W+'tasks.json','w'))
if __name__=='__main__':
    p=[r[0] for r in rows];n=len(p)
    print(n,'tasks total M',sum(p)/1e3,'median',st.median(p))
    for i,r in enumerate(rows):
        if i<14 or abs(i-round(n*.1))<3 or abs(i-n//2)<4 or i>n-3: print(i,[x if not isinstance(x,float) else round(x) for x in r[:8]])
    miss=[k for k,u in U.items() if '2026-12-28T21:00'<=u<'2026-12-29T03:55' and k not in G]; print('missing',miss)
