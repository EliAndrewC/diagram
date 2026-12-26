# pool trees' waits (slot-wait union) a tree-hour, by whose build waited: check tree (critical) against b<N>, per window
import json,re
from datetime import datetime
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[('before','2026-12-16T07:14','2026-12-17T07:14'),('poolA','2026-12-17T19:00','2026-12-20T07:06'),('poolB','2026-12-20T07:06','2026-12-23T19:22'),('late','2026-12-23T19:22','2026-12-25T13:00')]
A={}
for l in open('/tmp/494-t21-w/phases.jsonl',errors='replace'):
    if '"slot-wait"' not in l:continue
    try:d=json.loads(l)
    except Exception:continue
    c=d.get('clone','');k='check' if c.endswith('/check') else 'land' if c.endswith('/land') else 'tools' if 'l7r-tools' in c else 'builders' if re.search(r'/b\d+$',c) else 'other'
    for n,a,b in W:
        if a<=d['t0']<b:A.setdefault((n,k),set()).add((c,P(d['t0']),P(d['t1'])))
for n,a,b in W:
    h=(P(b+':00Z')-P(a+':00Z'))/3600
    print(n,*(f"{k} {len(v)} waits {sum(y-x for _,x,y in v)/60:.0f} min ({sum(y-x for _,x,y in v)/60/h:.1f}/h, longest {max(y-x for _,x,y in v)/60:.1f} min);" for (m,k),v in sorted(A.items()) if m==n))
