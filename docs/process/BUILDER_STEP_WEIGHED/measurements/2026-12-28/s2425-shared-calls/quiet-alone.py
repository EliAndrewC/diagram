# One run of a command by the clock on a quiet machine (as quiet.py of s2311-should), its calls whole, and those alone that name no other command.
# Usage: quiet-alone.py <events dir> SINCE LOAD UNTIL
import bisect,collections,glob,json,statistics as S,sys
from datetime import datetime
ev,since,limit,until=sys.argv[1],sys.argv[2],float(sys.argv[3]),sys.argv[4]
t=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
load=[]
for f in glob.glob(ev+'/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:o=json.loads(l)
        except ValueError:continue
        if o.get('utc','')>=since and 'load1' in o: load.append((t(o['utc']),o['load1']))
load.sort();at=[a for a,_ in load]
def quiet(x):
    i=bisect.bisect(at,x)-1
    return i>=0 and x-at[i]<120 and load[i][1]<limit
W='rust-test task-add hooks-test decide plan-section guard-messages wait-reply plan-delta crate-checks switches builder-next'.split()
al=collections.defaultdict(list);one=collections.defaultdict(list)
for f in glob.glob(ev+'/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"PostToolUse' not in l[:200] or '"make":"' not in l: continue
        try:o=json.loads(l)
        except ValueError:continue
        if not since<=o.get('t','')<until or o['make'] not in W or not quiet(t(o['t'])): continue
        s=(o.get('ms') or 0)/1000; al[o['make']].append(s)
        if len(o.get('makes') or [1])==1: one[o['make']].append(s)
def say(v): return f'{len(v):4} calls  p10 {S.quantiles(v,n=10)[0]:6.2f}  median {S.median(v):6.2f}' if len(v)>1 else f'{len(v)} calls {v}'
for m in W: print(f'{m:15} whole {say(al[m])} | alone {say(one[m])}')
