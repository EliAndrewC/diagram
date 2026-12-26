import sys
sys.argv=['x','2026-12-18T15:05:00Z','60']
exec(open('main.py').read())
out2=[]
def Q(*a):
    s=' '.join(str(x) for x in a); print(s); out2.append(s)
# ---- waits
waits=[p for p in ph if p['src']=='rust' and p['step']=='slot-wait' and p['a']>=W0 and p['a']<=NOW]
byc=collections.defaultdict(list)
for h in holds: byc[h['clone']].append(h)
for w in waits:
    c=[h for h in byc.get(w['clone'],[])]
    dA=min(((abs(h['a']-w['b']),h) for h in c),key=lambda x:x[0],default=(99,None))
    dB=min(((abs(h['a']-w['a']),h) for h in c),key=lambda x:x[0],default=(99,None))
    if dA[0]<=3 and dA[0]<=dB[0]: w['kind']='A';w['h']=dA[1]
    elif dB[0]<=3: w['kind']='B';w['h']=dB[1]
    else: w['kind']='C';w['h']=None
    w['len']=w['b']-w['a']
Q('## waits in window',len(waits),'total s',round(sum(w['len'] for w in waits)))
for k in 'ABC':
    ws=[w for w in waits if w['kind']==k]
    Q(' type',k,'n',len(ws),'s',round(sum(w['len'] for w in ws)),'med',round(S.median([w['len'] for w in ws]),1) if ws else 0)
Q(' A by hold slot:',collections.Counter(w['h']['slot'] for w in waits if w['kind']=='A'))
Q(' B by hold slot:',collections.Counter(w['h']['slot'] for w in waits if w['kind']=='B'))
Q(' C by make:',collections.Counter(w['make'] for w in waits if w['kind']=='C').most_common(5), 'codes',collections.Counter(w['code'] for w in waits))
# ---- 3 buckets
B=[(0,30,'<30 s'),(30,60,'30-60 s'),(60,180,'1-3 min'),(180,600,'3-10 min'),(600,1e9,'>10 min')]
def bk(d):
    for lo,hi,n in B:
        if lo<=d<hi: return n
def bucket_table(ws,label):
    Q('###',label)
    tot=sum(w['len'] for w in ws if w['h'] and w['h'].get('d') is not None)
    for lo,hi,n in B:
        sel=[w for w in ws if w['h'] and w['h'].get('d') is not None and bk(w['h']['d'])==n]
        s=sum(w['len'] for w in sel); od=sum(w['h']['d'] for w in sel)
        Q(f"  own {n}: waits={len(sel)} wait_s={s:.0f} ({100*s/tot if tot else 0:.0f}% of bucketed) mean_wait={s/len(sel) if sel else 0:.1f}s median_wait={S.median([w['len'] for w in sel]) if sel else 0:.1f}s own_s_total={od:.0f} wait/own={s/od if od else 0:.2f}")
    nb=[w for w in ws if not(w['h'] and w['h'].get('d') is not None)]
    Q(f"  unbucketed (no hold end): n={len(nb)} wait_s={sum(w['len'] for w in nb):.0f}")
A=[w for w in waits if w['kind']=='A']
bucket_table(A,'type A (true slot waits), all lanes')
bucket_table([w for w in A if w['h']['slot'] in('wide','overflow','room')],'type A, wide-kind hold (wide+overflow+room)')
bucket_table([w for w in A if w['h']['slot']=='small'],'type A, small lane')
bucket_table([w for w in A if w['h']['slot']=='critical'],'type A, critical')
bucket_table([w for w in waits if w['kind']=='B'],'type B (token-pool wait after take), by hold own duration')
# ---- 4
W=[p for p in ph if p['src']=='rust' and p['a']>=W0 and p['a']<=NOW]
Q('## 4 small lane')
sm=[p for p in W if p['step']=='slot-small']
Q(' slot-small lines code counts (0 lane,2 overflow,1 none):',collections.Counter(p['code'] for p in sm))
Q(' slot-small span (wait for it) s by code:',{c:round(sum(p['b']-p['a'] for p in sm if p['code']==c),1) for c in (0,1,2)})
tl=[p for p in W if p['step']=='slot-tell']
Q(' slot-tell codes (0 told alone/1 not):',collections.Counter(p['code'] for p in tl), 'by make top',collections.Counter((p['make'],p['code']) for p in tl).most_common(6))
Q(' hold marks slot=small',sum(1 for h in H if h['slot']=='small'),'overflow',sum(1 for h in H if h['slot']=='overflow'))
sa=[w for w in A if w['h']['slot']=='small']; Q(' lane waits (type A to a small hold): n',len(sa),'s',round(sum(w['len'] for w in sa),1),'median',round(S.median([w['len'] for w in sa]),1) if sa else 0)
so=[w for w in A if w['h']['slot']=='overflow']; Q(' overflow waits: n',len(so),'s',round(sum(w['len'] for w in so),1))
# short-or-single wide builds
tellby=collections.defaultdict(list)
for p in tl: tellby[p['clone']].append(p)
def tell_of(h):
    p=h['p']
    if not p: return None
    c=[t for t in tellby[h['clone']] if -0.5<=p['a']-t['a']<=2 and t['crates']==p.get('crates')]
    return c[0]['code'] if c else None
Q(' wide(slot=wide) holds, steps build/check/lint, by short/single:')
cand=[h for h in H if h['slot']=='wide' and h['step'] in('build','check','lint') and h['p']]
def one(h): 
    p=h['p']; return len(p.get('crates') or [])==1 and (p.get('compiled') is None or p.get('compiled')<=1)
sh=[h for h in cand if h['d']<60]
Q('   total',len(cand),'own<60s',len(sh),'(',round(100*len(sh)/len(cand)),'%) single-crate & compiled<=1:',sum(1 for h in cand if one(h)),'either',sum(1 for h in cand if h['d']<60 or one(h)))
Q('   of own<60s, tell code:',collections.Counter(tell_of(h) for h in sh))
for st in ('build','check','lint'):
    s2=[h for h in sh if h['step']==st]; Q('   ',st,'own<60:',len(s2),'hold-min',round(sum(h['d'] for h in s2)/60,1))
# waits borne by those: A waits ending at those holds
shids={id(h) for h in sh}
ws=[w for w in A if id(w['h']) in shids]
Q('   their slot waits: n',len(ws),'wait_s',round(sum(w['len'] for w in ws)),'mean',round(sum(w['len'] for w in ws)/max(1,len(ws)),1))
sh2=[h for h in cand if h['d']<60 and tell_of(h)==0]
Q('   own<60s AND told alone (code0) yet wide:',len(sh2))
# build-step only
shb=[h for h in sh if h['step']=='build']
Q('   test-build-only own<60s:',len(shb),'of',sum(1 for h in cand if h['step']=='build'))
pickle.dump((H,A,waits),open('res.pkl','wb'))
open('part3.txt','w').write('\n'.join(out2))
