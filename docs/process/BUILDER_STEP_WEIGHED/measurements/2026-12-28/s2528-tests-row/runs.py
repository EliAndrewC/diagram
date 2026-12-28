# builder-checks runs by their test lines: build + test + check clock a run, all and those ending at a load under LIMIT, with units compiled
import bisect,collections,glob,json,statistics as st,sys
from datetime import datetime
ev,since,until,limit=sys.argv[1],sys.argv[2],sys.argv[3],float(sys.argv[4])
t=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
load=[]
for f in glob.glob(ev+'/samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:o=json.loads(l)
        except ValueError:continue
        if o.get('utc','')>=since and 'load1' in o: load.append((t(o['utc']),o['load1']))
load.sort(); at=[a for a,_ in load]
def ld(x):
    i=bisect.bisect(at,x)-1
    return load[i][1] if i>=0 and x-at[i]<120 else None
R=collections.defaultdict(lambda:collections.Counter()); end={}
for f in glob.glob(ev+'/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"make":"builder-checks"' not in l or '"ev":"Phase"' not in l: continue
        try:o=json.loads(l)
        except ValueError:continue
        if not since<=o['t']<until or o['step'] not in('build','test','check') or 'run' not in o or 'worktrees' not in o.get('clone',''): continue
        k=(o['clone'],o['run']); r=R[k]; r[o['step']]+=t(o['t1'])-t(o['t0']); r['units']+=len(o.get('units',[])); r['tu']+=sum(u['kind'].startswith('test') for u in o.get('units',[])); end[k]=max(end.get(k,0),t(o['t']))
q=lambda v:f'{len(v):4} runs p10 {st.quantiles(v,n=10)[0]:.1f} median {st.median(v):.1f} p90 {st.quantiles(v,n=10)[8]:.1f}'
for name,ks in (('all',list(R)),('load under %g'%limit,[k for k in R if (ld(end[k]) or 999)<limit])):
    print(name)
    for s in('build','test','units','tu'): print('  ',s,q([R[k][s] for k in ks]))
    print('   build+test+check',q([R[k]['build']+R[k]['test']+R[k]['check'] for k in ks]))
