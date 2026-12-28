import json,glob,collections
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
D=('2026-12-26','2026-12-27')
L=[];cc=collections.Counter();evs=collections.Counter();samp={}
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if 'crate-checks' in l and ('"Phase"' in l or '"Make"' in l):
      try: v=json.loads(l)
      except: continue
      if v.get('make')=='crate-checks' or v.get('target')=='crate-checks': cc[(v.get('ev'),str(v.get('t1') or v.get('t') or v.get('ts'))[:10])]+=1
    if '"Phase"' not in l: continue
    if not any(d in l for d in D): continue
    try: v=json.loads(l)
    except: continue
    if v.get('t1','')[:10] not in D: continue
    m=v.get('make')
    if m in('builder-checks','rust-test','crate-checks','lint-fix'):
      v['a'],v['b']=p(v['t0']),p(v['t1']);L.append(v)
      samp.setdefault((m,v['step']),l[:600])
print('crate-checks by day',sorted(cc.items(),key=str)[-25:])
def un(iv):
  o=[]
  for a,b in sorted(iv):
    if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
    else:o.append([a,b])
  return o
ln=lambda iv:sum(b-a for a,b in un(iv))
for m in('rust-test','crate-checks','lint-fix'):
  R=collections.defaultdict(list)
  for v in L:
    if v['make']==m:R[v['step']].append(v)
  for s,x in sorted(R.items(),key=lambda k:-sum(v['b']-v['a'] for v in k[1]))[:12]:
    red=[v for v in x if v.get('code',v.get('rc',0))]
    print(m,s,round(sum(v['b']-v['a'] for v in x)/60,1),'min',len(x),'red',len(red),'tasks',len({v.get('task') for v in red}),'of',len({v.get('task') for v in x}))
for m in('builder-checks','rust-test'):
  C=collections.defaultdict(lambda:collections.defaultdict(list))
  for v in L:
    if v['make']==m:C[v.get('clone')][v['step']].append((v['a'],v['b']))
  for tgt in('shared-build','reach-pick','build','test','slot-wait'):
    tot=alone=0;by=collections.Counter()
    for c,S in C.items():
      if tgt not in S:continue
      t=ln(S[tgt]);oth=[i for s,x in S.items() if s!=tgt and not(tgt=='build' and s=='shared-build') and not (tgt=='test' and s=='shared-build') and not(tgt=='slot-wait' and s=='shared-build')for i in x]
      tot+=t;alone+=ln(oth+S[tgt])-ln(oth)
      for s,x in S.items():
        if s!=tgt:by[s]+=ln(S[tgt])+ln(x)-ln(S[tgt]+x)
    print(m,tgt,'union',round(tot/60),'alone',round(alone/60),[(s,round(n/60)) for s,n in by.most_common(5)])
  print(m,'whole union min',round(sum(ln([i for x in S.values() for i in x]) for S in C.values())/60))
for k in samp:
  if k[1] in('shared-build','reach-pick','build','test','slot-wait') and k[0]!='lint-fix':print(k,samp[k])
json.dump(L,open('/tmp/s2256j/L.json','w'))
