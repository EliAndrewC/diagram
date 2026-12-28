import json,glob,collections,statistics as st
from datetime import datetime as D
P=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
b=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"build"' not in l: continue
        try: r=json.loads(l)
        except ValueError: continue
        if r.get('t0','')<'2026-12-23': continue
        c=r.get('crates') or []
        if len(c)==1 and c[0] in ('rust/gate','rust/gate/crates/cohort') and r.get('code')==0:
            b[c[0], 'check' if '/check' in r.get('clone','') else 'builder'].append((P(r['t1'])-P(r['t0']),r.get('compiled')))
for k,v in b.items():
    s=sorted(x for x,_ in v); print(k,len(v),'median s',round(st.median(s),1),'p90',round(s[int(.9*len(s))-1],1),'median crates compiled',st.median([c or 0 for _,c in v]))
print('-- only runs that compiled something')
for k,v in b.items():
    s=sorted(x for x,c in v if c); 
    if s: print(k,len(s),'median s',round(st.median(s),1),'p90',round(s[int(.9*len(s))-1],1))
