# builders' build minutes by window: Phase lines of steps build, tool-build, cover-build, slot-wait in pool trees b<N>
import json,re,sys,statistics as st
from datetime import datetime
from collections import defaultdict
S='/tmp/494-t21-w/'
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
W=[a.split('=') for a in sys.argv[1:]]
W=[(n,*w.split('..')) for n,w in W]
A=defaultdict(set)
for l in open(S+'phases.jsonl',errors='replace'):
    if '.worktrees/b' not in l:continue
    try:d=json.loads(l)
    except Exception:continue
    if not re.search(r'/\.worktrees/b\d+$',d.get('clone') or '') or d.get('step') not in('build','tool-build','cover-build','slot-wait','check','lint'):continue
    for n,a,b in W:
        if a<=d['t0']<b:A[n,d['step']].add((d['clone'],P(d['t0']),P(d['t1']),d.get('compiled') or 0,d.get('make')))
def un(v):
    t=0;e=0
    for a,b in sorted(v):
        if b>e:t+=b-max(a,e);e=b
    return t
for n,a,b in W:
    h=(P(b+':00Z')-P(a+':00Z'))/3600
    print(f'## {n} {a}..{b} {h:.1f} h')
    al=defaultdict(list);wa=defaultdict(list)
    for s in('build','tool-build','cover-build','check','lint','slot-wait'):
        v=A[n,s]
        if not v:continue
        for x in v:(wa if s=='slot-wait' else al)[x[0]].append((x[1],x[2]))
        d=[x[2]-x[1] for x in v];c=[x for x in v if x[3]>0];cs=[x[2]-x[1] for x in c];u=sum(x[3] for x in c)
        print(f"  {s}: {len(v)} lines {sum(d)/60:.0f} min ({sum(d)/60/h:.1f}/h) p50 {st.median(d):.1f} s p90 {sorted(d)[int(.9*len(d))]:.0f} s; compiling {len(c)} units {u} {sum(cs)/60:.0f} min"+(f" s/unit {sum(cs)/u:.1f} one-unit p50 {st.median([x[2]-x[1] for x in c if x[3]==1] or [0]):.1f} s" if u else ''))
    print(f"  union by tree: compile steps {sum(un(v) for v in al.values())/60:.0f} min ({sum(un(v) for v in al.values())/60/h:.1f}/h), waits {sum(un(v) for v in wa.values())/60:.0f} min ({sum(un(v) for v in wa.values())/60/h:.1f}/h)")
