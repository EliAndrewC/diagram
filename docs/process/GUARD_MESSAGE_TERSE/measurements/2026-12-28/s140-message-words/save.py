import sys; sys.argv=['r','2026-12-24','2026-12-28','40']
sys.path.insert(0,'.')
from rank import R,days
import collections,statistics as S
# opening words -> characters the rewrite takes from one message (format strings, old less new)
D=eval(open('delta.txt').read())
tot=sv=n=c0=0; ch=collections.Counter()
for (g,k,key),v in R.items():
    for pre,d in D.items():
        if any(x['text'].startswith(pre) for x in v):
            v=[x for x in v if x['text'].startswith(pre)]
            w=sum(x['tok']*1.25+x['carry']*.1 for x in v)/days
            s=sum((x['tok']*1.25+x['carry']*.1)*min(1,d/x['ch']) for x in v)/days
            tot+=w; sv+=s; n+=len(v); ch.update(x['change'] for x in v if x['change'] and k=='refusal' and 'source archive' not in pre)
            if w>5000: print(f"{w/1e3:.0f}k saves {s/1e3:.0f}k n{len(v)/days:.0f} med {S.median(x['ch'] for x in v):.0f} d{d} {pre[:60]}")
print('words',round(tot/1e3),'saved',round(sv/1e3),'firings/day',n/days,ch, ch['same again']/max(1,sum(ch.values())))
