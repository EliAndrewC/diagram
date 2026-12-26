# rustc at once, memory and kills by window, from the sampler's rotated files. usage: mem.py <label=from..to> ...
import json,sys,glob,statistics as st
from datetime import datetime as D
G=2**30
P=lambda u:D.strptime(u[:19],'%Y-%m-%dT%H:%M:%S').timestamp()
R=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except Exception:continue
        s=d.get('shared') or {}
        R.append((d['utc'],d.get('rustc'),s.get('used',0)/G,s.get('max') and s['max']/G,d.get('oom_kill'),len(d.get('held',[])),d.get('load1'),d.get('top'),(d.get('top_rss') or 0)/G))
R.sort()
q=lambda v,p:sorted(v)[min(len(v)-1,int(p*len(v)))]
for a in sys.argv[1:]:
    n,w=a.split('=');x,y=w.split('..')
    r=[i for i in R if x<=i[0]<y and i[1] is not None]
    if not r:print(n,'none');continue
    gaps=sum(min(P(b[0])-P(c[0]),60) for c,b in zip(r,r[1:]))/3600
    c=[i[1] for i in r];u=[i[2] for i in r if i[2]]
    print(f"## {n} {r[0][0]}..{r[-1][0]} samples {len(r)} covered {gaps:.1f}h caps {sorted({round(i[3],1) for i in r if i[3]})} trees p50 {q([i[5] for i in r],.5)} load p50 {q([i[6] for i in r],.5)}")
    print(f"  rustc mean {st.mean(c):.2f} p50 {q(c,.5)} p90 {q(c,.9)} p99 {q(c,.99)} max {max(c)}; any {sum(v>0 for v in c)/len(c):.1%} >8 {sum(v>8 for v in c)} ({sum(v>8 for v in c)/len(c):.2%}) >=10 {sum(v>=10 for v in c)} >=15 {sum(v>=15 for v in c)} at 7-8 {sum(v in(7,8) for v in c)/len(c):.1%}")
    if u:print(f"  used GiB p50 {q(u,.5):.2f} p90 {q(u,.9):.2f} p99 {q(u,.99):.2f} max {max(u):.2f}; >=8.6 {sum(v>=8.6 for v in u)} >=9 {sum(v>=9 for v in u)} ({sum(v>=9 for v in u)/len(u):.2%})")
    for lo,hi in((0,0),(1,4),(5,9),(10,14),(15,99)):
        v=[i[2] for i in r if i[2] and lo<=i[1]<=hi]
        if v:print(f"    rustc {lo}-{hi}: n {len(v)} p50 {q(v,.5):.2f} p90 {q(v,.9):.2f} p99 {q(v,.99):.2f} max {max(v):.2f}")
    h=[i for i in r if i[2]>=9 and i[1]<=8]
    print(f"  >=9 GiB with <=8 rustc: {len(h)}, of them top process over 1 GiB: {sum(i[8]>1 for i in h)}; tops {sorted({i[7] for i in h if i[7]})}")
    k=[(p[0],c2[4]-p[4]) for p,c2 in zip(r,r[1:]) if p[4] is not None and c2[4] is not None and c2[4]>p[4]]
    print('  oom_kill steps',len(k),k[:12])
