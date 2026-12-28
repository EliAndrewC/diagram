# waits for a first place by line, and builds by their own length, a window a time. Waits and compiles of builders' trees.
import json,glob,os,sys,datetime as D,collections as C,statistics as st
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[a.split('..') for a in sys.argv[1:]]; lo=min(w[0] for w in W)
A=[(C.defaultdict(list),C.defaultdict(list)) for _ in W]; seen=set()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    if os.path.getmtime(f)<P(lo): continue
    for l in open(f,errors='ignore'):
        if '"Phase"' not in l or not any(s in l for s in('"slot-wait"','"build"','"check"','"cover-build"','"shared-build"')): continue
        try:d=json.loads(l)
        except: continue
        if d.get('step') not in('slot-wait','build','check','cover-build','shared-build') or '/.worktrees/' not in d.get('clone',''): continue
        k=(d['step'],d['t0'],d['t1'],d.get('run'))
        if k in seen: continue
        seen.add(k); s=P(d['t1'])-P(d['t0'])
        for (a,b),(w,c) in zip(W,A):
            if a<=d['t0']<b:
                if d['step']=='slot-wait': w[d.get('line') or 'none'].append(s)
                else: c['under 15 s' if s<15 else '15-60 s' if s<60 else '1-3 min' if s<180 else 'over 3 min'].append(s)
for (a,b),(w,c) in zip(W,A):
    h=(P(b)-P(a))/3600; print('==',a,b)
    for n,x in(('wait',w),('build',c)):
        for k,v in sorted(x.items()): print(f'{n:6}{k:12} {len(v):5} n  {sum(v)/60/h:6.1f} min/h  middle {st.median(v):6.1f} s  9 in 10 under {sorted(v)[int(.9*len(v))]:6.1f} s')
