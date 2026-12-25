# every tool-build Phase line, 2026-12-19 on, in builder trees: count and cargo seconds by UTC day and binary
import json,glob,collections
from datetime import datetime,timezone
def ts(s): return datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
seen=set();rows=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l: continue
        try:d=json.loads(l)
        except Exception: continue
        if d.get('ev')!='Phase' or not d.get('t0') or not d.get('t1') or d['t0']<'2026-12-19T00': continue
        k=(d.get('clone'),d['t0'],d.get('step'),d.get('name'))
        if k in seen: continue
        seen.add(k);d['a']=ts(d['t0']);d['b']=ts(d['t1']);rows.append(d)
rows.sort(key=lambda d:d['a'])
json.dump(rows,open("/tmp/499-t72-logs/rows.json","w"))
c=collections.Counter();s=collections.Counter()
for d in rows:
    if d['step']=='tool-build' and '/.worktrees/b' in d.get('clone',''):
        k=(d['t0'][:10],d.get('name'));c[k]+=1;s[k]+=d['b']-d['a']
for k in sorted(c,key=str): print(k,c[k],round(s[k]))
print(collections.Counter(d['step'] for d in rows))
