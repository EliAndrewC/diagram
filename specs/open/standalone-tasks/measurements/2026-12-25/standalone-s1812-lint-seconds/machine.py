# Each tail lint's working seconds (its wait for a place taken out) beside the machine's samples of those seconds.
# python3 -I machine.py <rows.json> <samples dir>
import json,sys,glob,collections,bisect
from datetime import datetime
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=json.load(open(sys.argv[1]));X=[]
for f in glob.glob(sys.argv[2]+'/mem-samples.*.jsonl'):
    for l in open(f,errors='ignore'):
        if not '2026-12-18'<=l[8:18]<'2026-12-23':continue
        try:v=json.loads(l)
        except ValueError:continue
        h=v.get('host') or {}
        X.append((P(v['utc']),v['load1'],(h.get('cpu_some')or[0])[0],(h.get('io_full')or[0])[0],(h.get('mem_full')or[0])[0],v['rustc'],v['mem_full_us'],v['cpu_some_us'],v['anon']/2**30))
X.sort();ts=[x[0] for x in X];print('samples',len(X),'median gap',sorted(b-a for a,b in zip(ts,ts[1:]))[len(ts)//2])
out=[]
best=collections.defaultdict(list)
for r in rows:
    if r[3]==0 and r[4]==1:best[r[2]].append(r[0]-r[1])
base={c:sorted(v)[len(v)//4] for c,v in best.items() if len(v)>=4}
for r in rows:
    if r[3]!=0 or r[4]!=1 or r[2] not in base:continue
    i=bisect.bisect_left(ts,r[6]-5);j=bisect.bisect_right(ts,r[7]+5)
    if i==j:
        i=max(0,i-1);j=i+1
        if abs(ts[i]-r[6])>60:continue
    m=[sum(x[k] for x in X[i:j])/(j-i) for k in range(1,6)]
    out.append((r[0]-r[1],base[r[2]],m,r))
print('lints matched',len(out),'their s',round(sum(o[0] for o in out)),'their crates\' quarter-quickest',round(sum(o[1] for o in out)))
def corr(a,b):
    n=len(a);ma=sum(a)/n;mb=sum(b)/n
    return sum((x-ma)*(y-mb) for x,y in zip(a,b))/(sum((x-ma)**2 for x in a)*sum((y-mb)**2 for y in b))**.5
def rank(v):
    o=sorted(range(len(v)),key=v.__getitem__);r=[0]*len(v)
    for p,i in enumerate(o):r[i]=p
    return r
N=['load1','cpu_some10','io_full10','mem_full10','rustc']
rat=[o[0]/o[1] for o in out]
for k,n in enumerate(N):
    q=sorted(out,key=lambda o:o[2][k]);c=[]
    for z in range(4):
        part=q[len(q)*z//4:len(q)*(z+1)//4]
        c.append('%.1f:%.2fx(%.1fs)'%(sum(o[2][k] for o in part)/len(part),sum(o[0] for o in part)/sum(o[1] for o in part),sum(o[0] for o in part)/len(part)))
    print('%-11s rank corr %.2f  quarters '%(n,corr(rank([o[2][k] for o in out]),rank(rat))),'  '.join(c))
print('crossed: cpu_some10 under/over 5, disk or memory stalled (io_full10>=10 or mem_full10>=1)')
for cn,cf in(('cpu free',lambda m:m[1]<5),('cpu short',lambda m:m[1]>=5)):
    for sn,sf in(('no stall',lambda m:m[2]<10 and m[3]<1),('disk only',lambda m:m[2]>=10 and m[3]<1),('memory',lambda m:m[3]>=1)):
        p=[o for o in out if cf(o[2]) and sf(o[2])]
        if p:print('%-10s %-10s n %3d  %.2fx  %.1f s a lint, quick %.1f, over quick %5.0f s, load %.0f'%(cn,sn,len(p),sum(o[0] for o in p)/sum(o[1] for o in p),sum(o[0] for o in p)/len(p),sum(o[1] for o in p)/len(p),sum(o[0]-o[1] for o in p),sum(o[2][0] for o in p)/len(p)))
NICE=P('2026-12-21T20:40:13Z')
for n,f in(('before 501 T37',lambda o:o[3][6]<NICE),('after',lambda o:o[3][6]>=NICE)):
    p=[o for o in out if f(o)]
    if p:print(n,len(p),'%.2fx'%(sum(o[0] for o in p)/sum(o[1] for o in p)),'load %.0f'%(sum(o[2][0] for o in p)/len(p)),'runs',len({o[3][5] for o in p}),'over quick',round(sum(o[0]-o[1] for o in p)))
w=[o for o in out if o[3][5]!=73];print('without the one worst run: %d lints, %.2fx, %.1f s a lint'%(len(w),sum(o[0] for o in w)/sum(o[1] for o in w),sum(o[0] for o in w)/len(w)))
