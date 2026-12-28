import json,glob,collections,sys
days=sys.argv[1:]
R=collections.defaultdict(lambda:[0,0,0.0,[]])
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l or 'builder-' not in l: continue
        try: v=json.loads(l)
        except Exception: continue
        if v.get('make') not in('builder-checks','builder-done') or v.get('t1','')[:10] not in days: continue
        r=R[v['make']+':'+v['step']]; r[0]+=1
        rc=v.get('rc',v.get('code',0))
        if rc: r[1]+=1; r[3].append(v.get('task'))
        r[2]+=p(v['t1'])-p(v['t0'])
for k,r in sorted(R.items(),key=lambda x:-x[1][2]): print(f"{r[2]/60:7.1f} min {r[0]:5d} runs {r[1]:4d} red {len(set(r[3])):4d} tasks  mean {r[2]/r[0]:.2f}s  {k}")
