# How often a guard crate is built from nothing, after an edit below it, or after its own edit, beside its suite runs (pool trees)
import json,collections,re
rows=json.load(open('/tmp/standalone-s148-2026-12-25.json'))
pool=lambda d:re.search(r'/b\d+$',d.get('clone') or '')
c=collections.defaultdict(collections.Counter);s=collections.defaultdict(collections.Counter)
for d in rows:
    if d.get('step')!='build' or not pool(d): continue
    for x in d.get('units')or[]:
        if not x['crate'].startswith('l7r_guard') or x.get('profile')!='opt 2': continue
        w=x.get('why') or 'none'
        g='nothing' if w.startswith('none') else 'below' if w.startswith('dep') else 'own edit' if w.startswith(('file','gone')) else w[:28]
        k='test' if x['kind'].startswith('test') else 'lib'
        c[k][g]+=1; s[k][g]+=x.get('secs',0)/60
for k in c: print(k,[(g,n,round(s[k][g],1)) for g,n in c[k].most_common()])
runs=collections.Counter();mins=collections.Counter()
for d in rows:
    if d.get('step')=='test' and pool(d):
        for x in d.get('crates')or[]:
            if 'rust/guard' in x and 'shared' not in x: runs[x.split('/')[-1]]+=1; mins[x.split('/')[-1]]+=d['s']/60/len(d['crates'])
print('suite runs',sum(runs.values()),dict(runs),'min',round(sum(mins.values()),1))
b=[d for d in rows if d.get('step')=='build' and pool(d) and any(x['crate'].startswith('l7r_guard') and (x.get('why')or'none').startswith('none') for x in d.get('units')or[])]
print('builds holding a guard crate built from nothing',len(b),'whole-family (6+ crates)',sum(1 for d in b if len({x['crate'] for x in d['units'] if x['crate'].startswith('l7r_guard') and (x.get('why')or'none').startswith('none')})>=6))
