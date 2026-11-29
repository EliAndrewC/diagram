import json,sys,collections
from datetime import datetime
def ts(s): return datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rows=[json.loads(l) for l in open(sys.argv[1]) if l.strip()]
for r in rows: r['a'],r['b']=ts(r['t0']),ts(r['t1']); r['tree']=r.get('clone','').rsplit('/',1)[-1]
pool=lambda r: r['tree']!='diagram-backlog' and r['tree']!='diagram-backlog-land'
by=collections.defaultdict(list)
for r in rows: by[r['tree']].append(r)
lints=[r for r in rows if r['step']=='lint']
out=collections.Counter(); mins=collections.Counter()
detail=[]
for L in lints:
    inside=[r for r in by[L['tree']] if r is not L and r['a']>=L['a']-0.5 and r['b']<=L['b']+1]
    tells=[r for r in inside if r['step']=='slot-tell']; smalls=[r for r in inside if r['step']=='slot-small']
    waits=[r for r in inside if r['step']=='slot-wait']
    w=sum(r['b']-r['a'] for r in waits)
    # classify each wait: lane wait if a slot-small line ends at about the same time
    for x in waits:
        lane=any(abs(s['b']-x['b'])<1 for s in smalls)
        k=(L['make'],'pool' if pool(L) else L['tree'],'lane-wait' if lane else 'wide-wait')
        out[k]+=1; mins[k]+=x['b']-x['a']
        if not lane:
            # previous lint of same crate same tree
            prev=[p for p in lints if p['tree']==L['tree'] and p['crates']==L['crates'] and p['b']<=L['a']]
            pc=prev[-1]['code'] if prev else None
            # a test/build of same crate in same tree between prev lint and this one?
            detail.append((L['make'],L['tree'],L['crates'][0].rsplit('/',1)[-1] if L['crates'] else '-',round(x['b']-x['a'],1),'tells0/1=%d/%d'%(sum(t['code']==0 for t in tells),sum(t['code']==1 for t in tells)),'prevlint=%s'%pc, 'prev_ago=%s'%(round(L['a']-prev[-1]['b']) if prev else '-'),L.get('task')))
for k in sorted(out): print(k,out[k],round(mins[k]/60,1),'min')
print('total lint lines',collections.Counter((L['make'],'pool' if pool(L) else L['tree']) for L in lints))
tl=collections.Counter()
for L in lints:
    for r in by[L['tree']]:
        if r['step']=='slot-tell' and r['a']>=L['a']-0.5 and r['b']<=L['b']+1: tl[(L['make'],r['code'])]+=1
print('tellings inside lint (make,code 0=alone 1=wide):',sorted(tl.items()))
for d in detail: print(*d)
