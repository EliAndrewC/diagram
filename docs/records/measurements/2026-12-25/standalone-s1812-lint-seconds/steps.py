# Which logged step lay beside each tail lint's seconds, its telling and its waits apart; the slowest runs and lints.
# python3 -I steps.py <rows.json> <land lines>
import json,sys,collections
from datetime import datetime
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=json.load(open(sys.argv[1]));f=sys.argv[2]
rows.sort(key=lambda r:r[6]);S=collections.defaultdict(list);seen=set()
for l in open(f,errors='ignore'):
    if l in seen:continue
    seen.add(l)
    try:v=json.loads(l)
    except ValueError:continue
    if not '2026-12-18'<=v.get('t0','')<'2026-12-23':continue
    S[v['step']].append((P(v['t0']),P(v['t1']),(v.get('crates')or['?'])[0],v.get('code'),v))
for s in S:S[s].sort(key=lambda x:x[0])
def U(x):
    o=[]
    for a,b in sorted((r[0],r[1]) for r in x):
        if o and a<=o[-1][1]:o[-1][1]=max(o[-1][1],b)
        else:o.append([a,b])
    return o
def ov(a,b,u):return sum(max(0,min(b,d)-max(a,c)) for c,d in u)
tot=sum(r[0] for r in rows)
print('lint s',round(tot))
for s in S:
    if s=='lint':continue
    u=U(S[s]);print('%-12s lines %5d  s inside the tail lints %7.0f'%(s,len(S[s]),sum(ov(r[6],r[7],u) for r in rows)))
tell=[t for t in S['slot-tell'] if any(r[6]<=t[0]<=r[7] and r[2]==t[2] for r in rows)]
d=sorted(t[1]-t[0] for t in tell);print('tell n',len(d),'sum',round(sum(d)),'median',d[len(d)//2],'p90',d[len(d)*9//10],'max',d[-1])
uw=U(S['slot-wait']);ut=U(S['slot-tell'])
print('neither',round(sum(r[0]-ov(r[6],r[7],U(S['slot-wait']+S['slot-tell'])) for r in rows)))
by=collections.defaultdict(list)
for r in rows:by[r[5]].append(r)
print('run crates lint wait tell rest/crate start')
from datetime import timezone
for i,R in sorted(by.items(),key=lambda x:-sum(r[0] for r in x[1]))[:14]:
    w=sum(ov(r[6],r[7],uw) for r in R);t=sum(ov(r[6],r[7],ut) for r in R);s=sum(r[0] for r in R)
    print(i,len(R),round(s),round(w),round(t),round((s-w-t)/len(R),1),datetime.fromtimestamp(R[0][6],timezone.utc).isoformat()[:16])
print('biggest net lints')
for r in sorted(rows,key=lambda r:r[1]-r[0])[:15]:print(round(r[0]-r[1]),r[2],r[3],r[4],'tell',round(ov(r[6],r[7],ut)),datetime.fromtimestamp(r[6],timezone.utc).isoformat()[:19])
