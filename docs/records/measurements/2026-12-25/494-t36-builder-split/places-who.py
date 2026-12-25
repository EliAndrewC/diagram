import json,collections,re,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
C={'build','tool-build','cover-build','check','lint','lint-fix','lint-joined','link-heal'}
rows=[json.loads(l) for l in open('/tmp/494-t36-phases.jsonl')]
now=[d for d in rows if '2026-12-24T08'<=d['t0']<'2026-12-25T08' and d['make']!='prewarm' and d['clone']]
W=collections.defaultdict(list)
for d in now:
    if d['step']=='slot-wait': W[d['clone']].append((p(d['t0']),p(d['t1'])))
c=collections.Counter();w=collections.Counter();n=collections.Counter(); pi=collections.defaultdict(list)
for d in now:
    t=d['clone'].split('/')[-1]; g='pool tree b*' if re.match(r'b\d+$',t) else t if t in('check','land','coordinator','diagram') else 'light*' if t.startswith('light') else 'pages*' if t.startswith('pages') else 'session trees (named)'
    s,e=p(d['t0']),p(d['t1'])
    if d['step']=='slot-wait': w[g]+=(e-s)/60
    elif d['src']=='rust' and d['step'] in C:
        c[g]+=max(0,e-s-sum(min(e,z)-max(s,y) for y,z in W[d['clone']] if z>s and y<e))/60; n[g]+=1
    if d['step']=='check:process-idents': pi[(g,d['make'])].append(e-s)
for g,m in c.most_common(): print(g,n[g],round(m),'wait',round(w[g]))
for k,v in sorted(pi.items(),key=lambda x:-sum(x[1])): print(k,len(v),round(sum(v)/60),'median',round(st.median(v),1),'p90',round(sorted(v)[int(.9*len(v))],1))
