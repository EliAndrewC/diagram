# S1954: one figure an hour for `make how-sure`: the seconds of a compile against its own kind's mean over all the hours (100 = the mean).
# hours.py <directory>: writes promotion-10, promotion-15, builders-10, builders-15 and ratio-10, ratio-15 (promotion's over the builders') there.
import sys,math,collections,statistics as st,datetime as D
sys.dont_write_bytecode=True
import compare as c
seen={}
for m in c.MAKES:
    g=collections.defaultdict(list);h=collections.defaultdict(list)
    for r in c.U:
        if r[0]==m and (c.inw(r[4],c.W10) or c.inw(r[4],c.W15)):g[r[1]].append(r)
    for v in g.values():
        a=st.mean(x[2] for x in v)
        for x in v:h[int(x[4]//3600)*3600,c.inw(x[4],c.W15)].append(x[2]-a)
    seen[m]={k:st.mean(v) for k,v in h.items() if len(v)>=10}
p,b=(seen[m] for m in c.MAKES)
for name,s in(('promotion',p),('builders',b),('ratio',{k:p[k]-b[k] for k in p if k in b})):
    for late,n in((False,'10'),(True,'15')):
        with open(f'{sys.argv[1]}/standalone-s1954-{name}-{n}','w') as f:
            for (t,l),v in sorted(s.items()):
                if l==late:f.write(f"{D.datetime.fromtimestamp(t,D.UTC):%Y-%m-%dT%H:%M:%SZ} {100*math.exp(v):.1f}\n")
