# What the sampler saw: memory and rustc by how many compilers ran, and the highest samples with what stood on top: memory.py <extract.json>
import json,sys,collections
from datetime import datetime,timezone
S=json.load(open(sys.argv[1]))['samples']; q=lambda x,p: sorted(x)[min(len(x)-1,int(p*len(x)))]
by=collections.defaultdict(list)
for s in S: by[min(s[1],12)].append(s)
print('rustc  samples  anon GiB p50/p90/max  slice used p50/p90/max  load p50')
for k in sorted(by):
    v=by[k]; a=[x[2] for x in v]; u=[x[3] for x in v]
    print('%3d%s %6d   %.2f/%.2f/%.2f   %.2f/%.2f/%.2f   %.0f'%(k,'+' if k==12 else ' ',len(v),q(a,.5),q(a,.9),max(a),q(u,.5),q(u,.9),max(u),q([x[4] for x in v],.5)))
n=len(S); mx=sum(x[1] for x in S)/n; my=sum(x[2] for x in S)/n
b=sum((x[1]-mx)*(x[2]-my) for x in S)/sum((x[1]-mx)**2 for x in S); print('fit: anon = %.2f + %.3f x rustc'%(my-b*mx,b))
print('highest, one a 10 minutes:'); last=[]
for s in sorted(S,key=lambda s:-max(s[2],s[3])):
    if any(abs(s[0]-t)<600 for t in last): continue
    last.append(s[0])
    print(datetime.fromtimestamp(s[0],timezone.utc).strftime('%d %H:%M:%S'),'rustc %d anon %.2f used %.2f top %s %.2f GiB: %s'%(s[1],s[2],s[3],s[7],s[8],s[9]))
    if len(last)>7: break
