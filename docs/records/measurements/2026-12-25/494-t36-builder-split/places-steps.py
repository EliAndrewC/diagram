import json,collections,statistics as st,subprocess
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[('before','2026-12-16T00','2026-12-17T00'),('after','2026-12-17T12:30','2026-12-18T12:30'),('now','2026-12-24T08','2026-12-25T08')]
C={'build','tool-build','cover-build','check','lint','lint-fix','lint-joined','link-heal'}
for n,a,b in W:
    c=collections.defaultdict(list); w=collections.defaultdict(list); nm=collections.Counter()
    rows=[json.loads(l) for l in open('/tmp/494-t36-phases.jsonl')]
    rows=[d for d in rows if d['src']=='rust' and a<=d['t0']<b and d['make']!='prewarm' and (d['clone'] or '').split('/')[-1].startswith('b') and 'worktrees' in d['clone']]
    waits=[(d['clone'],p(d['t0']),p(d['t1'])) for d in rows if d['step']=='slot-wait']
    byc=collections.defaultdict(list)
    for x in waits: byc[x[0]].append(x)
    for d in rows:
        if d['step'] in C:
            s,e=p(d['t0']),p(d['t1']); own=sum(min(e,z)-max(s,y) for _,y,z in byc[d['clone']] if z>s and y<e)
            c[d['step']].append(max(0,e-s-own)/60); 
            if d['step']=='tool-build': nm[d['name']]+=(e-s-own)/60
    print(n); 
    for k,v in sorted(c.items(),key=lambda x:-sum(x[1])): print('  ',k,'n',len(v),'net min',round(sum(v)),'median s',round(60*st.median(v)))
    l=[(z-y) for _,y,z in waits if z-y>=1]; l.sort(); print('   waits>=1s',len(l),'min',round(sum(l)/60),'median s',round(st.median(l)),'p90',round(l[int(.9*len(l))]),'share in waits over 5 min',round(sum(x for x in l if x>300)/sum(l),2))
    print('   tool:',nm.most_common(8))
