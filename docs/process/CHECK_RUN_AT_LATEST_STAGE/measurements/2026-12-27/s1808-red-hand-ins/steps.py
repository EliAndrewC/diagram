# The hand-in and builder-checks steps of the event log since 516 T01 landed; run in <git common dir>/l7r-events, before landed.py.
import json,glob,collections
D=collections.defaultdict(list); steps=collections.Counter()
for f in glob.glob('*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l: continue
        if '2026-12-2' not in l: continue
        try:d=json.loads(l)
        except: continue
        if d.get('ev')!='Phase' or d['t']<'2026-12-23T16': continue
        m=d.get('make','')
        steps[(m if 'builder' in m else '-',d['src'],d['step'].split(':')[0],d.get('code'))]+=1
        if 'builder-done' in m or 'builder-checks' in m: D[d.get('clone')].append((d['t0'],d['t'],m,d['src'],d['step'],d.get('code'),d.get('run'),d.get('feature'),d.get('task')))
json.dump(D,open('/tmp/standalone-s1808-ev.json','w'))
