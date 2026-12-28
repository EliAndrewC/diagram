# S2596: which digit of the first id parts the small changes begun 2026-12-26 to 28, all on the session's model, into like halves.
# usage, from the root of a tree: splits.py
import re,random,math,statistics as st
src=open('docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/s2596-small-by-turns/read.py').read().split('# a bug against')[0]
import sys
for s,u in (('2026-12-26T00:00:00Z','2026-12-28T18:00:00Z'),):
    sys.argv=['x',s,u,'before'];g={};exec(src,g)
    P={k:g['price'][k] for k in g['arm'] if k in g['done'] and g['price'][k]>0}
    n=lambda k:int(re.sub(r'\D','',k[1]))
    print(s,len(P))
    gm=st.geometric_mean
    for name,f in (('tens odd',lambda k:n(k)//10%2),('hundreds odd',lambda k:n(k)//100%2),('second binary digit',lambda k:n(k)//2%2),('last digit odd',lambda k:n(k)%2)):
        a=[p for k,p in P.items() if f(k)];b=[p for k,p in P.items() if not f(k)]
        if min(len(a),len(b))<5:continue
        r=random.Random(1);x=sorted(gm(r.choices(a,k=len(a)))/gm(r.choices(b,k=len(b)))-1 for _ in range(2000))
        print(f'  {name}: {len(a)}/{len(b)} typical {gm(a)/gm(b)-1:+.1%} [{x[50]:+.1%},{x[1949]:+.1%}] mean {st.mean(a)/st.mean(b)-1:+.1%}')
    # do tasks of one ten resemble each other: share of the log-price variance between tens, against shuffled
    v={k:math.log(p) for k,p in P.items() if k[0]=='standalone'}
    def between(v,w):
        d={}
        for k,q in v.items():d.setdefault(n(k)//w,[]).append(q)
        m=st.mean(v.values());return sum(len(q)*(st.mean(q)-m)**2 for q in d.values())
    r=random.Random(2)
    for w in (10,2):
        o=between(v,w);ks=list(v);c=0
        for _ in range(500):
            q=list(v.values());r.shuffle(q);c+=between(dict(zip(ks,q)),w)>=o
        print(f'  ids in groups of {w} alike: p={c/500:.3f}')
