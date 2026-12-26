# usage: python3 -I slotwait.py <from ISO> <split ISO> [<to ISO>] - the check tree's slot-wait Phase lines in [from, to), before and after split
import json,glob,sys,collections
from datetime import datetime
def ts(s): return datetime.fromisoformat(s.replace('Z','+00:00'))
rows=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for line in open(f,errors='replace'):
        if '"slot-wait"' not in line or 'worktrees/check"' not in line: continue
        try: d=json.loads(line)
        except Exception: continue
        if d.get('step')!='slot-wait' or d.get('t0','')<sys.argv[1]: continue
        if len(sys.argv)>3 and d.get('t0','')>=sys.argv[3]: continue
        rows.append(d)
cut=sys.argv[2]
agg=collections.defaultdict(lambda:[0,0.0,0.0])
for d in rows:
    s=(ts(d['t1'])-ts(d['t0'])).total_seconds()
    k=('before' if d['t0']<cut else 'after', 'cargo' if 'crates' in d else 'tool build')
    a=agg[k]; a[0]+=1; a[1]+=s; a[2]=max(a[2],s)
for k in sorted(agg): print(k, 'n=%d total=%.1f min max=%.0f s'%(agg[k][0],agg[k][1]/60,agg[k][2]))
big=sorted(rows,key=lambda d:-(ts(d['t1'])-ts(d['t0'])).total_seconds())[:8]
for d in big: print(d['t0'], round((ts(d['t1'])-ts(d['t0'])).total_seconds()), 'cargo' if 'crates' in d else 'tool')
