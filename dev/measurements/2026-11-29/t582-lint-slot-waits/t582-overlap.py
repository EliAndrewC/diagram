import json,sys,collections
from datetime import datetime
def ts(s): return datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
cut=ts(sys.argv[1]) if len(sys.argv)>1 else 0
rows=[json.loads(l) for l in open('t582-phase.jsonl') if l.strip()]
rows=[r for r in rows if ts(r['t0'])>=cut]
lint=[r for r in rows if r['step']=='lint']; waits=[r for r in rows if r['step']=='slot-wait']
builds=[r for r in rows if r['step']=='build']
def tree(r): return r.get('clone','').rsplit('/',1)[-1]
c=collections.Counter((r['make'],tree(r)) for r in lint)
print('lint lines by make,tree:'); [print(' ',k,v,round(sum(ts(r['t1'])-ts(r['t0']) for r in lint if (r['make'],tree(r))==k)/60,1),'min') for k,v in sorted(c.items())]
print('slot-wait lines', len(waits), round(sum(ts(r['t1'])-ts(r['t0']) for r in waits)/60,1),'min; by make:',collections.Counter(r['make'] for r in waits))
inl=[];inb=[]
for w in waits:
    a,b=ts(w['t0']),ts(w['t1'])
    if any(tree(l)==tree(w) and ts(l['t0'])<=a and b<=ts(l['t1'])+1 for l in lint): inl.append(w)
    elif any(tree(l)==tree(w) and ts(l['t0'])<=a and b<=ts(l['t1'])+1 for l in builds): inb.append(w)
f=lambda xs: (len(xs), round(sum(ts(r['t1'])-ts(r['t0']) for r in xs)/60,1))
print('waits inside lint',f(inl),collections.Counter((r['make'],tree(r)) for r in inl))
print('waits inside build',f(inb))
