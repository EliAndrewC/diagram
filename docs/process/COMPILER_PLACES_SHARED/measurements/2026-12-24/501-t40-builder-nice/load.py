import json,glob,pickle,datetime as D,re
ts=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
S='2026-12-18'
ph=[];tell=0
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"ev":"Phase"' in l and '"src":"rust"' in l and ('check-tier' in l or 'builder-checks' in l):
            try:e=json.loads(l)
            except:continue
            if e['t0']<S or e['step'] not in('build','test','slot-wait','check','slot-small'):continue
            ph.append(dict(a=ts(e['t0']),b=ts(e['t1']),step=e['step'],make=e['make'],clone=e['clone'].split('/')[-1],run=e.get('run'),crates=tuple(e.get('crates') or ()),comp=e.get('compiled'),code=e.get('code'),only=e.get('only') or '',keys=sorted(e)))
sa=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:e=json.loads(l)
        except:continue
        if e.get('utc','')<S:continue
        sa.append((ts(e['utc']),e['load1'],len(e['held']),e['rustc'],e['cpu_some_us'],e['mem_full_us'],e.get('max')))
sa.sort()
seen=set();u=[]
for p in sorted(ph,key=lambda p:p['a']):
    k=(p['a'],p['b'],p['step'],p['clone'],p['crates'])
    if k not in seen: seen.add(k);u.append(p)
runs=[json.loads(l) for l in open('/diagram/.git/l7r-lane/lane.jsonl') if '"event":"run"' in l and '"tier":"check"' in l]
runs=[r for r in runs if r['utc']>=S]
pickle.dump((u,sa,runs),open('/tmp/501-t40-d.pkl','wb'))
print(len(ph),len(u),len(sa),len(runs)); print(u[100]); print(runs[0])
import collections
print(collections.Counter((p['step'],p['make'],p['comp'] is None) for p in u))
