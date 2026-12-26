import collections, json, sys
ev=collections.Counter();runs={};moved=set();red={};units=collections.Counter();ej=0
A,B=sys.argv[1:3]
kinds=collections.Counter()
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    try:d=json.loads(l)
    except Exception:continue
    u=d.get('utc','')
    if not(A<=u<B) or d.get('tier')!='check':continue
    e=d.get('event');kinds[e]+=1;i=d.get('id')
    if e=='snapshot':runs[i]=0
    if e=='moved':moved.add(i)
    if e=='run' and not d.get('prefix') and d.get('code'):
        red[i]=d.get('red')
    if e in('ejected','eject'):ej+=1
print(kinds);print('snapshots',len(runs),'moved',len(moved),'whole-run red',len(red))
for v in red.values():
    for x in v or ['none']:units[x]+=1
print(units)
