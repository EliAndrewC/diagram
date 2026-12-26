# The landing's lint after the coverage beside it had ended, split by units compiled again.
# grep -h 'worktrees/land"' <git common dir>/l7r-events/*.jsonl | grep '"Phase"' > <land lines>
# python3 -I split.py <land lines> <from> <to> <rows.json, written>
import json,sys,collections
from datetime import datetime
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
f,lo,hi,kept=sys.argv[1:5]
L=[];W=[];C=[];O=[];T=[]
seen=set()
for l in open(f,errors='ignore'):
    if l in seen: continue
    seen.add(l)
    try:v=json.loads(l)
    except ValueError:continue
    if v.get('src')!='rust' or not lo<=v.get('t0','')<hi:continue
    a,b,s=P(v['t0']),P(v['t1']),v['step']
    if s=='lint':L.append((a,b,(v.get('crates')or['?'])[0],v['code'],v.get('compiled')))
    elif s in('slot-wait','slot-small'):W.append((a,b,s))
    elif s in('cover-build','cover-run'):C.append((a,b))
    elif s=='slot-tell':T.append((a,b,(v.get('crates')or['?'])[0],tuple(v.get('wide')or()),v['code']))
    elif s!='format':O.append((a,b,s))
L=sorted(set(L));runs=[]
for r in L:
    if runs and r[0]-runs[-1][-1][1]<120:runs[-1].append(r)
    else:runs.append([r])
def union(x):
    o=[]
    for a,b in sorted((r[0],r[1]) for r in x):
        if o and a<=o[-1][1]:o[-1][1]=max(o[-1][1],b)
        else:o.append([a,b])
    return o
def ov(a,b,U):return sum(max(0,min(b,d)-max(a,c)) for c,d in U)
WU=union([w for w in W]);WU2=union([w for w in W if w[2]=='slot-wait'])
rows=[]
for i,r in enumerate(runs):
    a,b=r[0][0],max(x[1] for x in r)
    cov=[c for c in C if c[0]<b and c[1]>a-1800]
    if not cov:continue
    end=max(c[1] for c in cov)
    if end>=b:continue
    for x in r:
        if x[0]>=end: rows.append((x[1]-x[0],ov(x[0],x[1],WU2),x[2],x[3],x[4],i,x[0],x[1]))
print('whole crates in tail',len(rows),'runs',len({r[5] for r in rows}))
def show(name,R):
    if not R:return
    s=sum(r[0] for r in R);w=sum(r[1] for r in R);u=sum(r[4] or 0 for r in R)
    n=sorted(r[0]-r[1] for r in R)
    print('%-14s n %4d  s %6.0f wait %6.0f net/crate %5.1f median %5.1f units/crate %4.1f net s/unit %4.1f'%(name,len(R),s,w,(s-w)/len(R),n[len(n)//2],u/len(R),(s-w)/max(u,1)))
show('all',rows);show('green',[r for r in rows if r[3]==0]);show('red',[r for r in rows if r[3]])
show('no count',[r for r in rows if r[4] is None])
for lo_,hi_ in((0,0),(1,1),(2,2),(3,4),(5,8),(9,15),(16,30),(31,999)):
    show('units %d-%d'%(lo_,hi_),[r for r in rows if r[4] is not None and lo_<=r[4]<=hi_])
# what the telling says is moved
k=collections.Counter()
for a,b,c,w,code in T:
    if any(r[6]<=a and b<=r[7]+1 and r[2]==c for r in rows):
        k['tellings']+=1
        k['alone' if code==0 else 'wide']+=1
        for x in w:k['why: '+x.split(': ',1)[-1]]+=1
print(k.most_common(12))
json.dump(rows,open(kept,'w'))
