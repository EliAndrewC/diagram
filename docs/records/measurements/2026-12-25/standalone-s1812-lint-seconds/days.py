# The machine's samples by day: how often memory stalled, the processor was short, and how many trees were held.
# python3 -I days.py <samples dir>
import json,sys,glob,collections
d=collections.defaultdict(list)
for f in glob.glob(sys.argv[1]+'/mem-samples*.jsonl'):
    for l in open(f,errors='ignore'):
        try:v=json.loads(l)
        except ValueError:continue
        if v['utc'][:10]<'2026-12-18':continue
        h=v.get('host')or{}
        d[v['utc'][:10]].append(((h.get('mem_full')or[0])[0],(h.get('io_full')or[0])[0],(h.get('cpu_some')or[0])[0],v['load1'],len(v.get('held')or()),(v.get('max')or 0)/2**30))
print('day samples mem_full10>=1 io_full10>=10 cpu_some10>=5 load held limitGiB(median)')
for k in sorted(d):
    r=d[k];n=len(r);m=sorted(x[5] for x in r)[n//2]
    print(k,n,*['%.0f%%'%(100*sum(x[i]>=t for x in r)/n) for i,t in((0,1),(1,10),(2,5))],'%.0f'%(sum(x[3] for x in r)/n),'%.1f'%(sum(x[4] for x in r)/n),'%.1f'%m)
