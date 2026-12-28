import json,glob,collections,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
names=('comments','format','check:spec-lint','check:comment-form','check:md-size')
R=collections.defaultdict(list); keys=None
byday=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l or 'builder-checks' not in l: continue
        try: v=json.loads(l)
        except Exception: continue
        if v.get('make')!='builder-checks' or v.get('step') not in names: continue
        d=v['t1'][:10]
        if d<'2026-12-24': continue
        h=d if d<'2026-12-28' else d+('a' if v['t1'][11:13]<'10' else 'b')
        R[(v['step'],h)].append((p(v['t1'])-p(v['t0']),v.get('cpu'),v.get('code',0),v.get('task'),v.get('findings'),v.get('log'),v['t1']))
        if keys is None or 'cpu' in v: keys=list(v)
print(keys)
for k in sorted(R):
    r=R[k]; c=[x[1] for x in r if isinstance(x[1],(int,float))]
    print(k,len(r),'runs',round(sum(x[0] for x in r)/60,1),'min median',round(st.median(x[0] for x in r),2),'cpu med',c and round(st.median(c),2),'red',sum(bool(x[2]) for x in r),len({x[3] for x in r if x[2]}))
for k in R:
    if k[0]!='comments':
        for x in R[k][-400:]:
            if x[2] and k[1]>='2026-12-24' and k[0]!='check:md-size': print(k,x[3],str(x[4])[:200],x[5],x[6])
