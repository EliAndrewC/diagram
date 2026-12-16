import json,statistics as st,collections
rows=[]
for f in ['/diagram/.git/l7r-events/samples/mem-samples.1.jsonl','/diagram/.git/l7r-events/samples/mem-samples.jsonl']:
    for l in open(f):
        try: d=json.loads(l)
        except: continue
        s=d.get('shared') or {}
        if 'used' not in s: continue
        rows.append((d['utc'],s['used']/2**30,d['rustc'],len(d.get('held',[])),d['anon']/2**30))
G=2**30
print('samples',len(rows),rows[0][0],rows[-1][0])
def q(v,p): v=sorted(v); return v[min(len(v)-1,int(p*len(v)))]
by=collections.defaultdict(list)
for u,sh,r,h,a in rows:
    b= '0' if r==0 else '1-4' if r<=4 else '5-9' if r<=9 else '10-14' if r<=14 else '15-19' if r<=19 else '20-29' if r<=29 else '30+'
    by[b].append(sh)
print('rustc band  n  p50 p90 p99 max (shared used GiB)')
for b in ['0','1-4','5-9','10-14','15-19','20-29','30+']:
    v=by[b]; 
    if v: print(b,len(v),'%.2f %.2f %.2f %.2f'%(q(v,.5),q(v,.9),q(v,.99),max(v)))
# non-compile: rustc==0 by trees held
bh=collections.defaultdict(list)
for u,sh,r,h,a in rows:
    if r==0: bh[h].append(sh)
print('rustc=0 by trees held: n p50 p90 max')
for h in sorted(bh): v=bh[h]; print(h,len(v),'%.2f %.2f %.2f'%(q(v,.5),q(v,.9),max(v)))
# least squares used ~ a + b*rustc + c*held
import itertools
n=len(rows); X=[(1,r,h) for _,_,r,h,_ in rows]; Y=[sh for _,sh,_,_,_ in rows]
# normal equations 3x3
A=[[sum(x[i]*x[j] for x in X) for j in range(3)] for i in range(3)]; B=[sum(x[i]*y for x,y in zip(X,Y)) for i in range(3)]
import copy
M=[A[i]+[B[i]] for i in range(3)]
for i in range(3):
    p=M[i][i]
    for j in range(i,4): M[i][j]/=p
    for k in range(3):
        if k!=i:
            f=M[k][i]
            for j in range(i,4): M[k][j]-=f*M[i][j]
print('fit used = %.2f + %.3f*rustc + %.3f*trees'%(M[0][3],M[1][3],M[2][3]))
# GM case: from each reading, the next 5 min's peak
ts=[__import__('datetime').datetime.strptime(u,'%Y-%m-%dT%H:%M:%SZ').timestamp() for u,*_ in rows]
rise=[]; j=0
for i in range(n):
    while j<n and ts[j]<ts[i]: j+=1
    k=i; m=rows[i][1]
    while k<n and ts[k]<=ts[i]+300: m=max(m,rows[k][1]); k+=1
    rise.append(m-rows[i][1])
bands=collections.defaultdict(list)
for i in range(n):
    b=int(rows[i][1])
    bands[b].append(rows[i][1]+rise[i])
print('reading band -> next 5 min peak: n p50 p90 p99 max ; share reaching >=9.0')
for b in sorted(bands): v=bands[b]; print(b,len(v),'%.2f %.2f %.2f %.2f'%(q(v,.5),q(v,.9),q(v,.99),max(v)), '%.3f'%(sum(1 for x in v if x>=9.0)/len(v)))
print('rise p50 p90 p99 max', '%.2f %.2f %.2f %.2f'%(q(rise,.5),q(rise,.9),q(rise,.99),max(rise)))
print('samples >=9.0',sum(1 for r in rows if r[1]>=9.0),' >=8.6',sum(1 for r in rows if r[1]>=8.6))
