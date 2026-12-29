# the patterns seen in the three tasks, counted over the evening's tasks
import json,re,collections as C,statistics as st
import os; W=os.environ['OUT']+'/'
R={r['f']:r for r in map(json.loads,open(W+'runs.jsonl'))}
T=json.load(open(W+'tasks.json')); tot=sum(t[0] for t in T)
print('tasks',len(T),'k',round(tot),'without the dearest',round(tot-T[0][0]))
runs=[(t[1],R[f]) for t in T for f in t[8]]
who=C.Counter();wn=C.Counter()
for k,r in runs: who[r['who']]+=r['price']/1e3; wn[r['who']]+=1
for a,b in who.most_common(): print('  who',a,wn[a],round(b),f'{b/tot:.1%}')
B=[(k,r) for k,r in runs if r['who']=='builder']; bt=sum(r['price'] for k,r in B)/1e3
print('builders: out %.0f reads %.0f writes %.0f again %.0f of %.0f'%(*[sum(r[x] for k,r in B)/1e3 for x in('out','reads','writes','again')],bt))
P=C.defaultdict(lambda:[0,0,0])
for k,r in B:
    for a,b in r['parts'].items():
        for i in range(3):P[a][i]+=b[i]/1e3
for a,b in sorted(P.items(),key=lambda z:-z[1][0]-z[1][1]): print(f'  part {a:22} write {b[0]:7.0f} read {b[1]:7.0f} = {(b[0]+b[1])/tot:.1%} of all; tokens a run {b[2]/len(B):.1f}k')
print('\n== cache lost (again)')
for name,sel in (('hand-started (subagent)',[x for x in B if '/subagents/' in x[1]['f']]),('runner-started',[x for x in B if '/subagents/' not in x[1]['f']])):
    print(name,len(sel),'runs, again k',round(sum(r['again'] for k,r in sel)/1e3),'price',round(sum(r['price'] for k,r in sel)/1e3),[(k,round(r['again']/1e3)) for k,r in sel if r['again']>2e4])
print(' other agents again',C.Counter({}) or {w:round(sum(r['again'] for k,r in runs if r['who']==w)/1e3) for w in who if w!='builder'})
print('\n== second and later builders')
bt2=C.defaultdict(list)
for k,r in B: bt2[k].append(r)
later=0
for k,rs in bt2.items():
    rs.sort(key=lambda r:r['t0'])
    if len(rs)>1:
        later+=sum(r['price'] for r in rs[1:])/1e3
        print(k,[(round(r['price']/1e3),r['n'],max(s[1] for s in r['seq'])//1000,re.search(r'STATE:[^\n]{0,130}',r['last']) and re.search(r'STATE:[^\n]{0,130}',r['last'])[0]) for r in rs])
print('later builders k',round(later),f'{later/tot:.1%}')
print('\n== single calls whose text cost most to the end (life), builders')
def lifes(r):
    s=r['seq'];n=len(s)
    for i in range(n-1):
        g=s[i+1][1]-s[i][1]-s[i][2]
        if g<=0: continue
        z=sum(c[3]+40 for c in s[i][4]) or 1
        for c in s[i][4]: yield i,g*(c[3]+40)/z,g*(c[3]+40)/z*(2+.05*(n-i-2))/1e3,c
L=[(v,k,i,g,c) for k,r in B for i,g,v,c in lifes(r)]
L.sort(key=lambda x:-x[0])
for v,k,i,g,c in L[:30]: print(round(v),k,i+1,round(g),c[1],' '.join(c[2].split())[:170])
h=[0]*5
for v,k,i,g,c in L: h[0 if g<1000 else 1 if g<3000 else 2 if g<6000 else 3 if g<10000 else 4]+=v
print('life by size <1k,<3k,<6k,<10k,more',[round(x) for x in h])
print('\n== price by context'); 
q=C.Counter()
for k,r in B:
    for s in r['seq']: q[min(s[1]//50000*50,300)]+=s[3]/1e3
print({a:round(b) for a,b in sorted(q.items())})
print('\n== before the first edit')
