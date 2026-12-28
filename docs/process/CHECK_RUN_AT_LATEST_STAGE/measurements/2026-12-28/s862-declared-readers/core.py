import json,glob,statistics as st
from datetime import datetime as D
P=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
v=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"build"' not in l or 'crates/core"]' not in l: continue
        try: r=json.loads(l)
        except ValueError: continue
        if r.get('t0','')>='2026-12-18' and r.get('crates')==['rust/gate/crates/core'] and r.get('compiled'): v.append((round(P(r['t1'])-P(r['t0']),1),r['compiled'],r.get('make'),'/check' in r.get('clone','')))
s=sorted(x[0] for x in v); print(len(v),'median',st.median(s),'p90',s[int(.9*len(s))-1]); print(v[-12:])
print("mean",round(sum(s)/len(s),1),"builder-checks alone",len([1 for x in v if x[2]=="builder-checks"]),"mean",round(st.mean([x[0] for x in v if x[2]=="builder-checks"]),1),"median",st.median([x[0] for x in v if x[2]=="builder-checks"]))
