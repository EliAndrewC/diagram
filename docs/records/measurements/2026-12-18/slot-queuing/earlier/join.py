import json,collections,datetime as D,bisect,sys,pickle
def T(s): return D.datetime.strptime(s,'%Y-%m-%dT%H:%M:%S.%fZ').replace(tzinfo=D.timezone.utc).timestamp()
W0=T('2026-12-17T21:00:00.000Z')
ph=[json.loads(l) for l in open('ph.jsonl')]
for p in ph: p['a']=T(p['t0']);p['b']=T(p['t1'])
holds=[]
for l in open('/home/agent/.cache/l7r-build-slots/holds.jsonl'):
    try:h=json.loads(l)
    except: continue
    h['a']=T(h['t0'])
    if h['a']>=W0: holds.append(h)
idx=collections.defaultdict(list)
for p in ph:
    if p['src']=='rust' and p['step'] not in('slot-wait','slot-tell','slot-small'): idx[(p['clone'],p['step'])].append(p)
for v in idx.values(): v.sort(key=lambda p:p['a'])
used=set();off=[];un=collections.Counter();tot=collections.Counter()
for h in holds:
    k=(h['clone'],h['step']);tot[(h['slot'],h['step'])]+=1
    best=None
    for p in idx.get(k,[]):
        if id(p) in used: continue
        if p['a']<h['a']-2: continue
        if p['a']>h['a']+400: break
        if h['step'] in('build','check','lint','prewarm','cover-build','guard-cases') and p.get('crates')!=h.get('crates'): continue
        if h['step']=='tool-build' and p.get('name')!=h.get('name'):continue
        best=p;break
    if best:
        used.add(id(best));h['p']=best;off.append(best['a']-h['a'])
    else: un[(h['slot'],h['step'])]+=1
print(len(holds),len(off));print('unmatched',un)
off.sort();print([round(off[int(len(off)*q)],2) for q in (0,.1,.5,.9,.99)],off[-1])
print(sorted(tot.items()))
pickle.dump(holds,open('holds.pkl','wb'))
