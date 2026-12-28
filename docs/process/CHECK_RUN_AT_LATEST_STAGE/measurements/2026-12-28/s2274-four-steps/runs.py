import json,glob,collections,statistics as st
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
runs=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l or 'builder-checks' not in l: continue
        try: v=json.loads(l)
        except Exception: continue
        if v.get('make')=='builder-checks' and v['t1'][:10]>='2026-12-24': runs[(v.get('clone'),v.get('run'))].append(v)
print(len(runs),'runs keyed'); ex=next(r for r in runs.values() if any(x['step']=='format' for x in r)); print(json.dumps(ex)[:1500])
D=collections.defaultdict(lambda:collections.defaultdict(list))
for k,r in runs.items():
    d=min(x['t1'] for x in r)[:10]; X=D[d]
    X['n'].append(1)
    f=[x for x in r if x['step']=='format']
    c=[x for x in r if x['step']=='comments']
    if c and not f: X['nocrate'].append(sum(p(x['t1'])-p(x['t0']) for x in c))
    if c and f: X['crate'].append(sum(p(x['t1'])-p(x['t0']) for x in c))
    if f:
        X['fspan'].append(max(p(x['t1']) for x in f)-min(p(x['t0']) for x in f))
        if any(x.get('code') for x in f): X['fred'].append(1); X['fredtests'].append(any(x['step'] in('test','build','slot-wait') for x in r))
    X['slot'].append(sum(p(x['t1'])-p(x['t0']) for x in r if x['step']=='slot-wait'))
    for x in r:
        if x['step'] in('build','test-build','test') and x.get('code'): X['red_'+x['step']].append(p(x['t1'])-p(x['t0']))
for d in sorted(D):
    X=D[d]; m=lambda k:round(sum(X[k])/60,1); q=lambda k:X[k] and round(st.median(X[k]),1)
    print(d,'runs',len(X['n']),'| with format',len(X['fspan']),'span min',m('fspan'),'median s',q('fspan'),'red runs',len(X['fred']),'| comments: no format',len(X['nocrate']),m('nocrate'),'with',len(X['crate']),m('crate'),'| slot min',m('slot'),{k:(len(X[k]),q(k)) for k in X if k.startswith('red_')})
