# Per hour of the window: slot-wait minutes tied to jobs by class, and the sampler's over-9-GiB samples with what stood on top.
import json,sys,collections
from datetime import datetime,timezone
d=json.load(open(sys.argv[1])); lo=datetime.fromisoformat(sys.argv[2]+'+00:00').timestamp()
h=collections.defaultdict(lambda:collections.Counter())
for j in d['jobs']: h[int((j[0]-lo)//3600)][j[2]]+=j[5]/60
print('hour  wide  lane  crit  all-tied')
for k in sorted(h):
    c=h[k]; print('%2d %6.0f %5.0f %5.0f %6.0f'%(k,c['wide'],c['lane'],c['crit'],sum(c.values())))
S=d['samples']; print('samples',len(S),'oom_kill nonzero',sum(1 for s in S if s[10]))
for s in S:
    if max(s[2],s[3])>9: print(datetime.fromtimestamp(s[0],timezone.utc).strftime('%H:%M:%S'),'rustc',s[1],'anon %.2f used %.2f top %s %.2f GiB'%(s[2],s[3],s[7],s[8]),s[9][:70])
r=[s for s in S if s[1] in(7,8)]; print('7-8 rustc samples',len(r),'share %.1f%%'%(100*len(r)/len(S)))
