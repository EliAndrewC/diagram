import json,collections,statistics as S,datetime as D,pickle,math,bisect,sys
def T(s): return D.datetime.strptime(s,'%Y-%m-%dT%H:%M:%S.%fZ' if '.' in s else '%Y-%m-%dT%H:%M:%SZ').replace(tzinfo=D.timezone.utc).timestamp()
W0=T('2026-12-17T21:00:00Z'); NOW=T(sys.argv[1]); 
ph=[json.loads(l) for l in open('ph.jsonl')]
for p in ph: p['a']=T(p['t0']);p['b']=T(p['t1'])
holds=[]
for l in open('/home/agent/.cache/l7r-build-slots/holds.jsonl'):
    try:h=json.loads(l)
    except: continue
    h['a']=T(h['t0'])
    if h['a']>=W0-3600 and h['a']<=NOW: holds.append(h)
LATE=float(sys.argv[2]) if len(sys.argv)>2 else 1
SKIP=('slot-wait','slot-tell','slot-small')
idx=collections.defaultdict(list)
for p in ph:
    if p['src']=='rust' and p['step'] not in SKIP: idx[(p['clone'],p['step'])].append(p)
for v in idx.values(): v.sort(key=lambda p:p['a'])
used=set()
for h in sorted(holds,key=lambda h:h['a']):
    best=None
    for p in idx.get((h['clone'],h['step']),[]):
        if id(p) in used: continue
        if p['a']>h['a']+LATE: break
        if p['b']<h['a']-0.5: continue
        if h['step'] in('build','check','lint','prewarm','cover-build','guard-cases') and p.get('crates')!=h.get('crates'): continue
        if h['step']=='tool-build' and p.get('name')!=h.get('name'):continue
        if best is None or p['b']<best['b']: best=p
    h['p']=best
    if best: used.add(id(best)); h['e']=best['b']; h['d']=best['b']-h['a']
# restrict to window starts
H=[h for h in holds if h['a']>=W0]
print('holds in window',len(H),'unmatched(no Phase end)',sum(1 for h in H if not h['p']),'span h',(NOW-W0)/3600)
print('unmatched by slot',collections.Counter(h['slot'] for h in H if not h['p']))
KIND={'cover-build':'coverage build','build':'test build','check':'test run (cargo test)','lint':'clippy','tool-build':'tool build','guard-cases':'guard-cases','prewarm':'prewarm build','run':'run'}
def stats(v):
    v=sorted(v); n=len(v)
    if n==0: return 'n=0'
    m=S.mean(v); sd=S.pstdev(v) if n>1 else 0
    q=lambda f:v[min(n-1,int(math.ceil(f*n))-1)]
    return f"n={n} med={q(.5):.1f}s p90={q(.9):.1f}s max={v[-1]:.1f}s mean={m:.1f}s CV={sd/m if m else 0:.2f}"
out=[]
def P(*a): 
    s=' '.join(str(x) for x in a); print(s); out.append(s)
# 2
P('## 2 hold durations (hold mark -> its Phase end; sd = population sd)')
for cls,slots in (('counted wide (slot=wide)',('wide',)),('wide via lane overflow (slot=overflow)',('overflow',)),('room slot (3rd, memory-gated)',('room',)),('small lane',('small',)),('critical',('critical',))):
    sel=[h for h in H if h['slot'] in slots and h['p']]
    P('###',cls,stats([h['d'] for h in sel]))
    for k in KIND:
        v=[h['d'] for h in sel if h['step']==k]
        if v: P('  ',KIND[k],stats(v))
sel=[h for h in H if h['slot'] in('wide','overflow','room') and h['p']]
P('### all wide-kind (wide+overflow+room)',stats([h['d'] for h in sel]))
sel=[h for h in H if h['slot'] in('wide','overflow') and h['p']]
P('### counted wide + overflow',stats([h['d'] for h in sel]))
# hold-minutes by kind (counted wide + overflow)
tot=collections.Counter()
for h in sel: tot[h['step']]+=h['d']
P('hold-minutes by kind counted wide+overflow',{KIND[k]:round(v/60,1) for k,v in tot.items()},'sum',round(sum(tot.values())/60,1))
pickle.dump((holds,ph),open('hp.pkl','wb'))
open('part2.txt','w').write('\n'.join(out))
