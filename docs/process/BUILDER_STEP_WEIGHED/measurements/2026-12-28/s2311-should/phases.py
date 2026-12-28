# The phases of make crate-checks over one crate since 2026-12-15 that ended green at a one-minute load under 22, seconds by the clock; and which of the
# steps apply, resume, carry, swap, keep and end each quiet hand-in since 2026-12-26 went through. Usage: phases.py <events dir>
import json,glob,sys,bisect,statistics,collections
from datetime import datetime
ev=sys.argv[1]
t=lambda s: datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
since='2026-12-15'
load=[]
for f in glob.glob(ev+'/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:o=json.loads(l)
        except ValueError: continue
        if o.get('utc','')>=since and 'load1' in o: load.append((t(o['utc']),o['load1']))
load.sort(); at=[a for a,_ in load]
def ld(x):
    i=bisect.bisect(at,x)-1
    return load[i][1] if i>=0 and x-at[i]<120 else 999
cc=collections.defaultdict(list); done=collections.defaultdict(set)
for f in glob.glob(ev+'/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"ev":"Phase"' not in l: continue
        try:o=json.loads(l)
        except ValueError: continue
        if o['t']<since: continue
        if o.get('make')=='crate-checks' and len(o.get('crates') or [])==1 and ld(t(o['t']))<22 and not o.get('code'):
            cc[o['step']].append(t(o['t1'])-t(o['t0']))
        if o.get('make')=='builder-done' and o.get('src')=='hand-in' and '2026-12-26'<=o['t']<'2026-12-28T08:20' and 'worktrees' in o.get('clone','') and ld(t(o['t']))<22: done[(o['clone'],o.get('run'))].add(o['step'])
s=0
for k,v in sorted(cc.items()):
    m=statistics.median(v); print(k,len(v),'p10',round(statistics.quantiles(v,n=10)[0],2) if len(v)>1 else '','median',round(m,2),'max',round(max(v),1)); 
c=collections.Counter()
for v in done.values(): c[tuple(x for x in('apply','resume','carry','swap','keep','end') if x in v)]+=1
print(c.most_common())
