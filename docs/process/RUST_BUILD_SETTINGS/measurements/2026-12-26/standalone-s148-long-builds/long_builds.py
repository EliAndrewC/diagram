import json,collections,re,sys
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=json.load(open(sys.argv[1]))
W=collections.defaultdict(list)
for d in rows:
    if d.get('step')=='slot-wait' and d.get('clone'): W[d['clone']].append((p(d['t0']),p(d['t1'])))
B=[]
for d in rows:
    if d.get('step')!='build' or not re.search(r'/b\d+$',d.get('clone') or ''): continue
    s,e=p(d['t0']),p(d['t1'])
    # union of waits
    iv=sorted((max(s,y),min(e,z)) for y,z in W[d['clone']] if z>s and y<e); tot=0;end=0
    for a,b in iv:
        a=max(a,end)
        if b>a: tot+=b-a; end=b
    d['net']=max(0,e-s-tot)/60; B.append(d)
T=sum(d['net'] for d in B); print(len(B),'builds',round(T),'min')
for lim in (1,3,5,10):
    q=[d for d in B if d['net']>lim]; print('over',lim,len(q),round(sum(d['net'] for d in q)),'%.0f%%'%(100*sum(d['net'] for d in q)/T))
L=[d for d in B if d['net']>5]
def tab(name,key,S):
    c=collections.Counter();n=collections.Counter()
    for d in S: k=key(d);c[k]+=d['net'];n[k]+=1
    print(name,[(k,n[k],round(v)) for k,v in c.most_common(14)])
sh=lambda d:','.join(x.split('/')[-1] for x in (d.get('crates') or []))
for S,nm in((L,'LONG'),(B,'ALL')):
    print('--',nm)
    tab('asked',lambda d:len(d.get('crates')or[])if len(d.get('crates')or[])<4 else '4+',S)
    tab('one-crate',sh,[d for d in S if len(d.get('crates')or[])==1])
    tab('make',lambda d:d.get('make'),S)
    tab('compiled',lambda d:(lambda c:'0' if c==0 else '1' if c==1 else '2-5' if c<6 else '6-20' if c<21 else '21-60' if c<61 else '60+')(d.get('compiled')or 0),S)
    u=collections.Counter();un=collections.Counter();why=collections.Counter();kind=collections.Counter()
    for d in S:
        for x in d.get('units')or[]:
            k=(x['crate'],x['kind'].split('-')[0]+('-lib' if x['kind'].startswith('test-lib') else ''),x.get('profile','?'))
            u[k]+=x.get('secs',0);un[k]+=1; why[re.sub(r'dep .*','dep',x.get('why','none'))]+=x.get('secs',0); kind[k[1:]]+=x.get('secs',0)
    if u: print('unit-secs',round(sum(u.values())/60),'min');print([(k,un[k],round(v/60,1)) for k,v in u.most_common(22)]);print('why',[(k[:60],round(v/60)) for k,v in why.most_common(10)]);print('kind',[(k,round(v/60)) for k,v in kind.most_common(8)])
print('=== each long build with its units')
for d in sorted(L,key=lambda d:-d['net'])[:45]:
    us=d.get('units')or[]
    ext=[x for x in us if not x['crate'].startswith('l7r')]
    own=[x for x in us if x['crate'].startswith('l7r')]
    roots=[(x['crate'][4:],x.get('why')) for x in own if not (x.get('why')or'').startswith('dep')]
    lib=sum(1 for x in own if x['kind'].startswith('lib'))
    print('%.1f'%d['net'],d['t0'][11:16],d['clone'].split('/')[-1],d['make'],'ask',sh(d)[:60] if len(d['crates'])<4 else len(d['crates']),'comp',d.get('compiled'),'ext',len(ext),'%.0f'%(sum(x.get('secs',0) for x in ext)/60),'lib',lib,'test',len(own)-lib,'own-min','%.0f'%(sum(x.get('secs',0) for x in own)/60),'code',d.get('code'),'roots',str(roots[:3])[:150],len(roots))
