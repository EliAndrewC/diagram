import json,collections,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
s0,s1=p('2026-12-27T19:40:00Z'),p('2026-12-27T20:27:00Z')
L=[v for v in json.load(open('/tmp/s2256j/L.json')) if v['make'] in('builder-checks','rust-test') and not(v['a']<s1 and v['b']>s0)]
sec=lambda v:v['b']-v['a']
def un(iv):
  o=[]
  for a,b in sorted(iv):
    if o and a<=o[-1][1]:o[-1][1]=max(o[-1][1],b)
    else:o.append([a,b])
  return o
ln=lambda iv:sum(b-a for a,b in un(iv))
C=collections.defaultdict(lambda:[[],[]])
for v in L:
  if v['make']!='builder-checks':continue
  if v['step']=='reach-pick':C[v['clone']][0].append((v['a'],v['b']))
  elif v['step']!='shared-build':C[v['clone']][1].append((v['a'],v['b']))
pk=[sec(v) for v in L if v['step']=='reach-pick']
print('awake: pick min',round(sum(pk)/60),'runs',len(pk),'alone',round(sum(ln(a+b)-ln(b) for a,b in C.values())/60))
print('kept-read',collections.Counter(v['make'] for v in L if v['step']=='kept-read'),'mean',round(st.mean([sec(v) for v in L if v['step']=='kept-read']),1),'med',st.median([sec(v) for v in L if v['step']=='kept-read']))
T=[v for v in L if v['step']=='test' and not v.get('code') and len(v['crates'])==1 and v['make']=='builder-checks']
W=collections.defaultdict(list);P=collections.defaultdict(list)
for v in T:(P if v.get('only') else W)[v['crates'][0]].append(sec(v))
for name,f in(('mean',st.mean),('median',st.median)):
  k=[c for c in P if len(W[c])>=3]
  print(name,'crates',len(k),'part runs',sum(len(P[c]) for c in k),'part min',round(sum(f(P[c])*len(P[c]) for c in k)/60),'whole instead',round(sum(f(W[c])*len(P[c]) for c in k)/60))
# compile repeats by why
seen=collections.defaultdict(set);w=collections.Counter();q=collections.Counter()
for v in sorted(L,key=lambda v:v['b']):
  if v['step'] not in('build','check'):continue
  for u in v.get('units') or []:
    if not isinstance(u,dict):continue
    k=(v['clone'],v.get('task'));i=(u.get('crate'),u.get('kind'),u.get('content'),u.get('profile'))
    y=(u.get('why') or '?').split(' ')[0]
    if v['make']=='builder-checks':
      q[y]+=u.get('secs') or 0
      if u.get('content') and i in seen[k]:w[y]+=u.get('secs') or 0
    seen[k].add(i)
print('builder-checks compiler s by why',q.most_common(8),'repeat',w.most_common(8))
R=collections.Counter();only=0
seenr=set()
for v in L:
  if v['make']=='rust-test' and v['step']=='test':R['only' if v.get('only') else 'whole']+=1
print(R)
