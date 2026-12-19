# slot-wait spans split into the wait for a place and the wait for a token: a token wait starts just after the same tree's take (its Hold mark)
import json,sys,os,bisect,collections
from datetime import datetime
S=sys.argv[1]; P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
rows=json.load(open(S+'/rows.json')); H=collections.defaultdict(list)
for f in ('holds.1.jsonl','holds.jsonl'):
    p=os.path.expanduser('~/.cache/l7r-build-slots/')+f
    if os.path.exists(p):
        for l in open(p):
            h=json.loads(l)
            if h['t0']>=min(r['t0'] for r in rows[:1])[:10]: H[h['clone']].append((P(h['t0']),h['slot']))
for v in H.values(): v.sort()
tok=collections.Counter(); n=collections.Counter()
for r in rows:
    if r.get('step')!='slot-wait': continue
    a,b=P(r['t0']),P(r['t1']); h=H.get(r['clone'],[]); i=bisect.bisect_right(h,(a+.05,'~'))-1
    k='token after '+h[i][1] if i>=0 and a-h[i][0]<.4 and not(i+1<len(h) and abs(h[i+1][0]-b)<.25) else 'place'
    tok[k]+=b-a; n[k]+=1
for k,v in tok.most_common(): print(k,n[k],'%.0f min'%(v/60))
