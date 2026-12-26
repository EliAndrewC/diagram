import json,collections,statistics as st,bisect
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[json.loads(l) for l in open('/tmp/standalone-s1934-tier.jsonl')]
for d in R:d['a'],d['b']=p(d['t0']),p(d['t1'])
R.sort(key=lambda d:d['a'])
L=[]
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    if '"tier":"check"' in l and '"event":"run"' in l:
        d=json.loads(l);b=p(d['utc']);L.append((b-d['minutes']*60-5,b+5,d))
W={'before':('2026-12-15T12:00:00Z','2026-12-17T12:00:00Z'),'after':('2026-12-24T10:43:34Z','2026-12-26T10:43:34Z')}
def merged(iv):
    w=e=0
    for a,b in sorted(iv):
        if b>e: w+=b-max(a,e);e=b
    return w/60
for n,(A,B) in W.items():
    A,B=p(A),p(B);X=[x for x in L if A<=x[1]<B]
    print(n,'attempts',len(X),'minutes',round(sum(x[2]['minutes'] for x in X)),'setup',round(sum(x[2].get('setup_minutes')or 0 for x in X)),'red',sum(x[2]['code']!=0 for x in X),'median min',st.median(x[2]['minutes'] for x in X))
    t=collections.Counter()
    for x in X:
        for c in x[2].get('checks',[]):t[c['target']]+=c['minutes']
    print('  targets',{k:round(v) for k,v in t.items()})
    tot=0;per=[];placed=0
    for a,b,d in X:
        r=[y for y in R if a<=y['a']<b]
        bs=[y for y in r if y['step']=='build'];m=merged([(y['a'],y['b']) for y in bs]);cc=sum(y.get('compiled')or 0 for y in bs)
        per.append((m,cc,len({c for y in bs for c in y['crates']}),d['id'],merged([(y['a'],y['b']) for y in r if y['step']=='slot-wait']),merged([(y['a'],y['b']) for y in r if y['step']=='tool-build']),len(d.get('changes')or[])))
    S=sum(q[0] for q in per);print('  build min placed in attempts',round(S,1),'waits',round(sum(q[4] for q in per),1),'tool',round(sum(q[5] for q in per),1))
    c=[q for q in per if q[1]>0];print('  attempts compiling',len(c),'of',len(per),'build min median',round(st.median(q[0] for q in c),2),'max',max(c)[:4],'crates compiled median',st.median(q[1] for q in c),'asked median',st.median(q[2] for q in c),'s per crate',round(S*60/sum(q[1] for q in c),1))
    c.sort(reverse=True)
    for lo,hi in((1,5),(6,15),(16,30),(31,60),(61,999)):
        z=[q for q in c if lo<=q[1]<=hi]
        if z:print('   compiled',lo,'-',hi,'attempts',len(z),'min',round(sum(q[0] for q in z)),'asked med',st.median(q[2] for q in z),'s/crate',round(60*sum(q[0] for q in z)/sum(q[1] for q in z),1))
    print('   top',c[:8]);print('   top tenth share',round(sum(q[0] for q in c[:len(c)//10])/S,2))
