import json,pickle,collections,statistics as S,datetime as D
exec(open('join.py').read().split("used=set()")[0].replace("print","#"))
holds=pickle.load(open('holds.pkl','rb'))
waits=[p for p in ph if p['src']=='rust' and p['step']=='slot-wait' and not p.get('scratch')]
print('waits',len(waits),'scratch',sum(1 for p in ph if p['step']=='slot-wait' and p.get('scratch')))
byc=collections.defaultdict(list)
for h in holds: byc[h['clone']].append(h)
for v in byc.values(): v.sort(key=lambda h:h['a'])
d=[]
for w in waits:
    best=None
    for h in byc.get(w['clone'],[]):
        if abs(h['a']-w['b'])<=3: 
            if best is None or abs(h['a']-w['b'])<abs(best['a']-w['b']): best=h
    w['h']=best
    if best: d.append(best['a']-w['b'])
print('matched',len(d)); d.sort();print([round(d[int(len(d)*q)],2) for q in (0,.1,.5,.9)],d[-1])
print(collections.Counter((w['h']['slot'],w['h']['step']) if w['h'] else None for w in waits).most_common())
print('total wait s',sum(w['b']-w['a'] for w in waits))
pickle.dump(waits,open('waits.pkl','wb'))
