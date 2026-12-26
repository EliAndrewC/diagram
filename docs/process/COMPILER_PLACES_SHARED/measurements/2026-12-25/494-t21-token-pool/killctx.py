# what the sampler read in the three minutes to each memguard kill: cap, peak used, rustc at the peak and at most, trees, top process
import json,glob
from datetime import datetime as D,timedelta
G=2**30;R=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:R.append(json.loads(l))
        except Exception:pass
R.sort(key=lambda d:d['utc'])
for l in open('/tmp/494-t21-w/kills.txt'):
    k=l.split();t=D.strptime(k[0],'%Y-%m-%dT%H:%MZ');a=(t-timedelta(minutes=2)).isoformat();b=(t+timedelta(minutes=1)).isoformat()
    r=[d for d in R if a<=d['utc'][:19]<b and d.get('shared')]
    if not r:print(*k[:2],k[3],'no sample');continue
    p=max(r,key=lambda d:d['shared'].get('used',0))
    o=sum((x.get('used') or 0) for x in p.get('others',[]) if isinstance(x,dict))/G
    print(k[0],k[1],k[3],'cap %.0f used %.2f own %.2f'%(p['shared']['max']/G,p['shared']['used']/G,p['anon']/G),'rustc',p['rustc'],'max',max(d['rustc'] for d in r),'trees',len(p.get('held',[])),'top',p.get('top'),'%.1f'%(p.get('top_rss',0)/G))
