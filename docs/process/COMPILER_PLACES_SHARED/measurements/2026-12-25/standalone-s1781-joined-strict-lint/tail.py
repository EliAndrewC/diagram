# The landing's lint seconds with no coverage step beside them, and the part of them spent waiting for a build place.
# python3 -I tail.py <git common dir> <from> <to>
import json,glob,sys
from datetime import datetime
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
at,lo,hi=sys.argv[1:4]
S={'lint':[], 'wait':[], 'cover':[], 'other':[]}
for f in glob.glob(at+'/l7r-events/*.jsonl'):
    for l in open(f,errors='ignore'):
        if 'worktrees/land"' not in l or '"Phase"' not in l: continue
        try: v=json.loads(l)
        except ValueError: continue
        if v.get('src')!='rust' or not lo<=v.get('t0','')<hi: continue
        k={'lint':'lint','slot-wait':'wait','slot-small':'wait','cover-build':'cover','cover-run':'cover','build':'other','test':'other'}.get(v['step'])
        if k: S[k].append((P(v['t0']),P(v['t1']),v['step'],(v.get('crates') or [''])[0],v['code']))
def union(x):
    o=[]
    for a,b in sorted((r[0],r[1]) for r in x):
        if o and a<=o[-1][1]: o[-1][1]=max(o[-1][1],b)
        else: o.append([a,b])
    return o
def cut(x,y):
    return [[max(a,c),min(b,d)] for a,b in x for c,d in y if max(a,c)<min(b,d)]
def less(x,y):
    out=[]
    for a,b in x:
        for c,d in y:
            if d<=a or c>=b: continue
            if c>a: out.append([a,c])
            a=max(a,d)
            if a>=b: break
        if a<b: out.append([a,b])
    return out
L=sorted(set(S['lint'])); size=lambda x:sum(b-a for a,b in x)
runs=[]
for r in L:
    if runs and r[0]-runs[-1][-1][1]<120: runs[-1].append(r)
    else: runs.append([r])
# a run's coverage: the cover lines that overlap or touch its span; its tail is the lint after the last of them ends
W=union(S['wait']); C=S['cover']; tails=[];rows=[]
for r in runs:
    a,b=r[0][0],max(x[1] for x in r)
    cov=[c for c in C if c[0]<b and c[1]>a-1800]
    if not cov: continue
    end=max(c[1] for c in cov)
    if end>=b: continue
    t=cut(union(r),[[end,b]]); w=cut(t,W)
    crates=sum(1 for x in r if x[1]>end)
    rows.append((size(t),size(w),len([x for x in set(S['wait']) if x[2]=='slot-wait' and x[0]>=end and x[1]<=b+1]),crates,any(x[4] for x in r)))
print('lint runs %d, with a coverage step and ending after it %d'%(len(runs),len(rows)))
T=sum(r[0] for r in rows); w=sum(r[1] for r in rows)
print('their lint after the coverage: %.0f s, waiting for a place %.0f s (%.0f%%), in %d waits over %d crates'%(T,w,100*w/max(T,1),sum(r[2] for r in rows),sum(r[3] for r in rows)))
first=0
print('the largest: lint s, waiting s, waits, crates, red')
for r in sorted(rows,reverse=True)[:12]: print('%.0f %.0f %d %d %s'%r)
