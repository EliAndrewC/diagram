# What each command took by the builders' calls of a day, whole (each call to the first command it names) and shared (by when each command's own
# lines say it ran): written apart from the program's own reading, to check it. Usage: runs.py <events dir> <from, YYYY-MM-DDTHH:MM> <until>
import collections,glob,json,sys
from datetime import datetime
t=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
EV,A,U=sys.argv[1:4]
OV='overlap'
starts=collections.defaultdict(list);keeps=[];hand=[];calls=[];ends={}
for f in glob.glob(EV+'/*.jsonl'):
    for l in open(f,errors='replace'):
        if A[:10] not in l: continue
        try:o=json.loads(l)
        except ValueError: continue
        if not A<=o.get('t',o.get('t1',''))<U: continue
        k=(o.get('make'),o.get('sid'),o.get('clone'))
        if o['ev']=='Phase':
            if o['step']=='run-start': starts[k].append(t(o['t0']))
            elif o['step']=='run-keep': keeps.append((k,t(o['t0']),t(o['t1'])))
            elif o.get('make')=='builder-done' and o.get('src')!=OV and not o['step'].startswith('check:'): hand.append((k,t(o['t0']),t(o['t1'])))
        elif o['ev'].startswith('PostToolUse'): calls.append(o)
        elif o['ev']=='BgEnd': ends[o['id']]=o
runs=collections.defaultdict(list)
for k,a,b in keeps:
    s=[x for x in starts[k] if x<=a]
    if s: runs[k[:2]].append((max(s),b,max(s)))
for k,a,b in hand: runs[k[:2]].append((a,b,a))
w=lambda o:(o.get('sid'),o.get('by'))
B={w(o) for o in calls if o.get('make') in('builder-checks','builder-done')}
whole=collections.defaultdict(lambda:[0,0.0])
got=collections.defaultdict(lambda:collections.defaultdict(float))
wrote=collections.defaultdict(set)
for o in calls:
    if w(o) not in B: continue
    b=t(o['t']);a=b-(o.get('ms') or 0)/1000
    e=ends.get(o['id'])
    if e:a,b=t(e['t0']),t(e['t'])
    whole[o.get('make')][0]+=1;whole[o.get('make')][1]+=b-a
    held=[];silent=None
    for m in o.get('makes') or [o.get('make') or '']:
        cut=[(max(x,a),min(y,b),r) for x,y,r in runs.get((m,o['sid']),[]) if max(x,a)<min(y,b)]
        if not cut: silent=silent or m
        for x,y,r in cut:
            held.append((x,y));got[m][(o['sid'],r)]+=y-x;wrote[m].add((o['sid'],r))
    if silent:
        c=a;rest=0
        for x,y in sorted(held):
            rest+=max(0,x-c);c=max(c,y)
        rest+=max(0,b-c)
        if rest>0:
            got[silent][(o['sid'],o['id'])]+=rest
for m in 'rust-test guard-messages decide plan-delta task-add wait-reply plan-section hooks-test crate-checks switches builder-next'.split():
    v=got[m]
    if not v: print(m,'none');continue
    n,w0=whole[m];own=sum(y for r,y in v.items() if r in wrote[m]);
    print(f'{m:15} whole {n:4} calls {w0/60:7.1f} min {w0/max(n,1):7.2f} s | shared {len(v):4} runs {sum(v.values())/60:7.1f} min {sum(v.values())/len(v):7.2f} s, of them {len(wrote[m])} by own lines {own/60:7.1f} min')
