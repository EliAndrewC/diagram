import json,datetime,sys
from c import rows,deps,under,nz,short
from collections import Counter
dig=json.load(open('dig.json'))
iso=lambda s:datetime.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
# tree state: content of each crate as last built
state={};tot=Counter();runs={}
for r in sorted(rows,key=lambda r:r['t1']):
    s=short(r);st=state.setdefault(s,{})
    for x in r.get('units') or []:
        if x.get('content'):st[nz(x['crate'])]=x['content']
    for x in r.get('units') or []:
        if not x['kind'].startswith('lib') or not x.get('made',True):continue
        n=nz(x['crate']); t=iso(r['t0'])
        def cls(m):
            d=dig.get(m,{}).get(st.get(m)) if st.get(m) else {'develop':0}
            if d is None:return 'own'
            return 'develop' if d.get('develop',9e12)<=t else 'staging' if d.get('staging',9e12)<=t else 'own'
        cs=[cls(m) for m in (under(n)|{n} if n in deps else [])]
        k='outside' if n not in deps else 'own' if 'own' in cs else 'staging only' if 'staging' in cs else 'on develop'
        runs.setdefault((r['t0'][11:19] if 'run' not in r else r['run'],s,r.get('task'),r['make'] if 'make' in r else ''),Counter())[(k,bool(x.get('served')))]+=1
if __name__=='__main__':
    sh={(r.get('run'),short(r)):(r['hits'],r['misses'],r['t0'][11:19]) for r in rows if r['step']=='shared-build'}
    for k,c in runs.items():
        h=sh.get((k[0],k[1]))
        if h and h[1]>0 and h[2]>'19:42':print(h,k,dict(c))
