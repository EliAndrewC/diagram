import json,collections,glob,statistics as st
L=json.load(open('/tmp/s2256j/L.json'))
L=[v for v in L if v['make'] in('builder-checks','rust-test')]
L.sort(key=lambda v:v['b'])
med=lambda x:round(st.median(x),1) if x else None
# reach-pick
r=[v['b']-v['a'] for v in L if v['step']=='reach-pick'];r.sort()
print('pick n',len(r),'median',med(r),'p90',round(r[int(.9*len(r))],1),'max',round(r[-1]))
# whole v part tests
for m in('builder-checks','rust-test'):
  T=[v for v in L if v['step']=='test' and v['make']==m]
  for n,x in(('only',[v for v in T if v.get('only')]),('whole',[v for v in T if not v.get('only')])):
    print(m,n,len(x),'med',med([v['b']-v['a'] for v in x]),'mean',round(sum(v['b']-v['a'] for v in x)/max(1,len(x)),1))
# modeled whole cost: mean whole seconds per crate
W=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"step":"test"' in l and '"code":0' in l and ('2026-12-26' in l or '2026-12-27' in l) and '"only"' not in l:
      try:v=json.loads(l)
      except:continue
      if len(v.get('crates',[]))==1:
        from datetime import datetime
        p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
        W[v['crates'][0]].append(p(v['t1'])-p(v['t0']))
P=[v for v in L if v['step']=='test' and v['make']=='builder-checks' and v.get('only') and len(v['crates'])==1 and not v.get('code')]
k=[v for v in P if W.get(v['crates'][0])]
print('part runs',len(P),'with a whole figure',len(k),'part min',round(sum(v['b']-v['a'] for v in k)/60),'whole instead min (median of crate)',round(sum(st.median(W[v['crates'][0]]) for v in k)/60))
# check lines (crates only compiled)
# duplicated compile
seen=collections.defaultdict(set);dup=collections.Counter();tot=collections.Counter()
for v in L:
  if v['step'] not in('build','check'):continue
  key=(v.get('clone'),v.get('task'))
  for u in v.get('units') or []:
    if not isinstance(u,dict):continue
    i=(u.get('crate'),u.get('kind'),u.get('content'),u.get('profile'),str(u.get('features')))
    s=u.get('secs') or 0;tot[v['make']]+=s
    if u.get('content') and i in seen[key]:dup[v['make']]+=s
    seen[key].add(i)
print('compiler s',tot,'same content twice in the tree/task',dup)
# by task sequence
S=collections.defaultdict(lambda:collections.OrderedDict())
for v in L:
  R=S[v.get('task')].setdefault((v['make'],v.get('run'),v.get('clone')),dict(code=0,steps=set(),a=v['a'],b=v['b'],bad=set()))
  R['steps'].add(v['step']);R['a']=min(R['a'],v['a']);R['b']=max(R['b'],v['b'])
  if v['step'] in('build','test','check') and v.get('code'):R['code']=1;R['bad'].add(v['step'])
both=only=0;bcred=bcrun=fr=fred=after=afterred=0;tasks=0;redtasks=set();rtruns=0
for t,x in S.items():
  prev=None;first=True
  for (m,_,_),R in sorted(x.items(),key=lambda k:k[1]['a']):
    if not R['steps']&{'build','test','check'}:continue
    if m=='rust-test':rtruns+=1
    if m=='builder-checks':
      bcrun+=1
      if R['code']:bcred+=1;redtasks.add(t)
      if first:fr+=1;fred+=R['code'];first=False
      if prev==('rust-test',0):after+=1;afterred+=R['code']
    prev=(m,R['code'])
print('tasks',len(S),'rust-test runs that built/tested',rtruns,'builder-checks runs',bcrun,'red',bcred,'tasks red',len(redtasks),'first runs',fr,'red',fred,'straight after a green rust-test',after,'red',afterred)
