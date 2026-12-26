# the pool trees' builds, checks and slot-wait minutes of rows.json's window, and the wait a build (497 T05's after, against before.py)
import json,sys
from datetime import datetime
S=sys.argv[1]; P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
r=[x for x in json.load(open(S+'/rows.json')) if '/.worktrees/b' in (x.get('clone') or '')]
b=sum(x['step']=='build' for x in r); c=sum(x['step']=='check' for x in r)
w=sum(P(x['t1'])-P(x['t0']) for x in r if x['step']=='slot-wait' and x.get('t1'))
print('pool builds',b,'checks',c,'slot-wait min %.0f'%(w/60),'a build or check %.1f s'%(w/(b+c)))
