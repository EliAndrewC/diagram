# samples over the pool's count and over 9 GiB, in runs: each run's span, rustc and top process
import json,glob
from datetime import datetime as D
G=2**30;R=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except Exception:continue
        if '2026-12-17T19:00'<=d['utc']<'2026-12-20T07:06':R.append(d)
R.sort(key=lambda d:d['utc'])
P=lambda u:D.strptime(u,'%Y-%m-%dT%H:%M:%SZ').timestamp()
def runs(t,nm):
    g=[]
    for d in R:
        if t(d):
            if g and P(d['utc'])-P(g[-1][-1]['utc'])<120:g[-1].append(d)
            else:g.append([d])
    print(nm,'samples',sum(map(len,g)),'runs',len(g))
    for x in sorted(g,key=len)[::-1][:7]:print('  ',x[0]['utc'],x[-1]['utc'],len(x),'rustc max',max(d['rustc'] for d in x),'used max %.2f'%max(d.get('shared',{}).get('used',0)/G for d in x),sorted({(d['top'],round(d['top_rss']/G,1)) for d in x})[-3:])
runs(lambda d:d['rustc']>9,'over 9 rustc')
runs(lambda d:d.get('shared',{}).get('used',0)/G>=9,'9 GiB or over')
