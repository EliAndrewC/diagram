import json,glob,collections,sys,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
A,B=sys.argv[1:3]
rows=[];waits=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l[:400]: continue
        try:d=json.loads(l)
        except: continue
        if d.get('ev')!='Phase' or 't0' not in d or 't1' not in d: continue
        if not A<=d['t0']<B: continue
        d['s']=p(d['t1'])-p(d['t0'])
        rows.append(d)
json.dump(rows,open('/tmp/standalone-s148-%s.json'%A[:10],'w'))
c=collections.Counter();m=collections.Counter()
for d in rows:
    k=(d.get('src'),d.get('step')); c[k]+=1; m[k]+=d['s']/60
for k,v in m.most_common(14): print(k,c[k],round(v))
b=[d for d in rows if d.get('step')=='build' and d.get('src')=='rust']
print('keys',set(k for d in b for k in d))
print('pool',len([d for d in b if '/b' in d.get('clone','')]), 'with units',sum(1 for d in b if d.get('units')))
