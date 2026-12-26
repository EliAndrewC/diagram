# usage: python3 -I memory.py - the shared slice's memory (anon + kernel) by rustc at once, with the critical slot held and without
import json,bisect,collections,glob
from datetime import datetime, timezone
ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
P=collections.defaultdict(list)
for l in open('/tmp/494-t06-spans.jsonl'):
    d=json.loads(l);P[(d['clone'],d['step'])].append((ts(d['t0']),ts(d['t1'])))
for v in P.values(): v.sort()
spans=[];un=0;tot=0
for l in open('/tmp/494-t06-crit.jsonl'):
    d=json.loads(l);t=ts(d['t0']);v=P[(d['clone'],d['step'])]
    tot+=1;i=bisect.bisect_left(v,(t-1,))
    if i<len(v) and v[i][0]-t<60: spans.append((t,v[i][1],d['clone'].split('/')[-1],d['step'],v[i][0]))
    else: un+=1
print('critical holds',tot,'with no closing line within 60 s',un,'first',datetime.fromtimestamp(min(s[0] for s in spans),timezone.utc).isoformat())
def merge(iv):
    o=[]
    for a,b in sorted(iv):
        if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
        else:o.append([a,b])
    return o
CH=merge([(a,b) for a,b,*_ in spans]);K=[x[0] for x in CH]
held=lambda t:(i:=bisect.bisect_right(K,t)-1)>=0 and CH[i][1]>=t
fs=sorted(glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'))
G=2**30;B=[(0,0),(1,4),(5,9),(10,14),(15,99)]
rows=[]
for f in fs:
    for l in open(f):
        try:d=json.loads(l)
        except: continue
        u=d.get('shared',{}).get('used') if isinstance(d.get('shared'),dict) else None
        rows.append((ts(d['utc']),u,d.get('rustc',0),len(d.get('held') or []),(d.get('shared') or {}).get('max') or d.get('limit')))
rows.sort();start=ts('2026-12-20T02:09:00Z');end=ts('2026-12-25T13:30:00Z')
def pc(v,p): v=sorted(v);return v[min(len(v)-1,int(p*len(v)))]/G if v else 0
def table(name,R):
    for a,b in B:
        v=[r[1] for r in R if r[1] and a<=r[2]<=b]
        if v: print(name,'|',f'{a}-{b}','|',len(v),'| %.2f | %.2f | %.2f | %.2f |'%(pc(v,.5),pc(v,.9),pc(v,.99),max(v)/G),sum(x>=9.0*G for x in v),'|',sum(x>=9.3*G for x in v))
    v=[r[1] for r in R if r[1]]
    if v: print(name,'| all |',len(v),'| %.2f | %.2f | %.2f | %.2f |'%(pc(v,.5),pc(v,.9),pc(v,.99),max(v)/G),sum(x>=9.0*G for x in v),'|',sum(x>=9.3*G for x in v))
print('window | rustc | samples | p50 p90 p99 max GiB | >=9.0 | >=9.3')

L10=10*G
lim=collections.Counter(round((r[4] or 0)/G,1) for r in rows if r[0]>=start);print('limits GiB since 12-20',lim.most_common(6))
table('before T676 (10 GiB)',[r for r in rows if r[0]<ts('2026-12-17T03:31:00Z') and r[4]==L10])
A=[r for r in rows if start<=r[0]<end and r[4]==L10 and r[1]]
table('critical held',[r for r in A if held(r[0])]);table('not held',[r for r in A if not held(r[0])])
# matched: same rustc band and same number of trees held, mean difference weighted by the held samples
cell=collections.defaultdict(lambda:[[],[]])
for r in A: cell[(min(r[2],20),r[3])][0 if held(r[0]) else 1].append(r[1]/G)
w=d9=0;n=0
for h,o in cell.values():
    if len(h)>=20 and len(o)>=20:
        n+=len(h);w+=len(h)*(sum(h)/len(h)-sum(o)/len(o));d9+=len(h)*(sum(x>=9 for x in h)/len(h)-sum(x>=9 for x in o)/len(o))
print('matched on rustc and trees: samples',n,'mean difference held - not %.3f GiB'%(w/n),'share >=9.0 difference %.2f points'%(100*d9/n))
# by day
for day in range(20,26):
    q=[r for r in A if datetime.fromtimestamp(r[0],timezone.utc).day==day]
    h=[r for r in q if held(r[0])];o=[r for r in q if not held(r[0])]
    if h and o: print('12-%d'%day,'held',len(h),'p50 %.2f p99 %.2f >=9.0 %.1f%%'%(pc([r[1] for r in h],.5),pc([r[1] for r in h],.99),100*sum(r[1]>=9*G for r in h)/len(h)),'| not',len(o),'p50 %.2f p99 %.2f >=9.0 %.1f%%'%(pc([r[1] for r in o],.5),pc([r[1] for r in o],.99),100*sum(r[1]>=9*G for r in o)/len(o)),'| rustc mean held %.1f not %.1f'%(sum(r[2] for r in h)/len(h),sum(r[2] for r in o)/len(o)))
