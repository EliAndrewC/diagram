# 470 T65: the slot reading and the trees held by the stepped count actually in force (sampler.log's step lines), 2026-12-01..02,
# and the reading an hour after each slot step down against the reading at it (the audit's falsifier).
import json,sys,re,statistics,bisect
from datetime import datetime
f=lambda s: datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
steps=[]
for l in open(sys.argv[2]):
  m=re.match(r'(\S+Z) builders (\d) -> (\d) .*?: (.*)',l)
  if m and m.group(1).startswith('2026-12-0'): steps.append((f(m.group(1)),int(m.group(2)),int(m.group(3)),m.group(4)[:40]))
rows=[]
for fn in sys.argv[3:]+[sys.argv[1]]:
  for l in open(fn):
    try: r=json.loads(l)
    except: continue
    u=r.get('utc','')
    if not u.startswith(('2026-12-01','2026-12-02')): continue
    rows.append((f(u),(r.get('slot_wait') or {}).get('per_tree_hour'),len(r.get('held') or [])))
rows.sort(); T=[r[0] for r in rows]
ST=[s[0] for s in steps]
def count_at(t):
  i=bisect.bisect_right(ST,t)-1
  return steps[i][2] if i>=0 else None
by={}
for t,s,h in rows:
  c=count_at(t)
  if c is None or s is None: continue
  by.setdefault(c,[]).append((s,h))
for c in sorted(by):
  xs=[a for a,_ in by[c]]; hs=[b for _,b in by[c]]
  print(f'stepped count {c}: {len(xs):5} samples, trees held mean {statistics.mean(hs):.1f}, reading median {statistics.median(xs):.1f}, over 3.0 {100*sum(x>3 for x in xs)/len(xs):.0f}%')
def mean_reading(a,b):
  xs=[s for t,s,h in rows[bisect.bisect_left(T,a):bisect.bisect_left(T,b)] if s is not None]
  return statistics.mean(xs) if xs else None
print('each slot step down: mean reading in the 10 min before it, and in the 10 min ending an hour after it')
for t,a,b,why in steps:
  if b<a and why.startswith('build-slot'):
    r0=mean_reading(t-600,t); r1=mean_reading(t+3000,t+3600)
    print(f'  {datetime.fromtimestamp(t, __import__("datetime").UTC):%m-%d %H:%M:%S}Z {a}->{b}: {r0 if r0 is None else round(r0,1)} -> {r1 if r1 is None else round(r1,1)}  {"LOWER" if r0 and r1 is not None and r1<r0 else "no lower"}')
