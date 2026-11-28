import json,collections,statistics
from datetime import datetime
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
runs=json.load(open('t579-runs.json'))
W=[]
for l in open('t579-writes.jsonl'):
    x=json.loads(l); ps=[x['path']] if x.get('path') else x.get('writes',[])
    for p in ps:
        if '/rust/' in p and p.endswith('.rs'): W.append((P(x['t']),p,x['tool']))
bt=collections.defaultdict(list)
for r in runs: bt[r['task']].append(r)
S=[]
for t,rs in bt.items():
    rs.sort(key=lambda r:r['start']); cur=None
    for r in rs:
        if r['red']['lint']:
            if cur is None: cur={'task':t,'tree':r['tree'],'t0':r['end'],'red_runs':0,'red_lines':0,'crates':set(),'other_red':0,'rerun_wall':0,'first_only_lint':not r['red']['build'] and not r['red']['test']}
            else: cur['rerun_wall']+=r['wall']
            cur['red_runs']+=1; cur['red_lines']+=len(r['red']['lint']); cur['crates']|={c[0] for c in r['red']['lint']}
            cur['other_red']+=bool(r['red']['build'] or r['red']['test'])
        elif cur:
            if r['red']['build'] or r['red']['test']:   # lint not reached or n/a: still part of streak
                has_lint=True
            cur['rerun_wall']+=r['wall']; cur['t1']=r['end']; cur['span']=r['end']-cur['t0']
            root='/diagram/.clones/diagram-backlog-'+cur['tree']+'/'
            ws=[w for w in W if cur['t0']<=w[0]<=r['start'] and w[1].startswith(root)]
            cur['writes']=len(ws); cur['files']=len({w[1] for w in ws}); cur['flist']=sorted({w[1][len(root):] for w in ws})
            cur['crates']=sorted(cur['crates']); S.append(cur); cur=None
    if cur: cur['crates']=sorted(cur['crates']); cur['span']=None; S.append(cur)
closed=[s for s in S if s.get('span')]
print('lint-red streaks (a task red on lint until its next lint-green run):',len(S),'closed',len(closed))
print('red runs per streak',sorted(collections.Counter(s['red_runs'] for s in S).items()))
print('crates red per streak',sorted(collections.Counter(len(s['crates']) for s in S).items()))
print('rust writes (Edit/Write calls + shell-written .rs) per streak',sorted(collections.Counter(s['writes'] for s in closed).items()))
print('rust files per streak',sorted(collections.Counter(s['files'] for s in closed).items()))
sp=sorted(s['span'] for s in closed)
print('first red end -> green run end, s: median %.0f p75 %.0f p90 %.0f max %.0f sum %.1f min'%(statistics.median(sp),sp[int(.75*len(sp))],sp[int(.9*len(sp))],sp[-1],sum(sp)/60))
print('rerun wall inside streaks: %.1f min; think/fix time (span - rerun wall): %.1f min'%(sum(s['rerun_wall'] for s in closed)/60,sum(s['span']-s['rerun_wall'] for s in closed)/60))
def cls(s):
    if s['files']>=3 or s['writes']>=6 or s['span']>=600 or s['red_runs']>=3: return 'large'
    if s['files']==2 or s['writes']>=3 or s['red_runs']==2 or s['span']>=300: return 'middle'
    return 'small'
for k in('small','middle','large'):
    x=[s for s in closed if cls(s)==k]
    print(k,len(x),'red runs',sum(s['red_runs'] for s in x),'red lines',sum(s['red_lines'] for s in x),'span sum %.1f min'%(sum(s['span'] for s in x)/60),'median %.0f s'%statistics.median(s['span'] for s in x) if x else '')
for s in sorted(closed,key=lambda s:-s['span']): print(s['task'],'runs',s['red_runs'],'lines',s['red_lines'],'span %.0f'%s['span'],'fix %.0f'%(s['span']-s['rerun_wall']),'writes',s['writes'],'files',s['files'],'onlylint1st',s['first_only_lint'],'otherred',s['other_red'],','.join(c.split('/')[-1] for c in s['crates']),'|',';'.join(f.split('/')[-1] for f in s['flist'])[:90])
json.dump(S,open('t579-streaks.json','w'),default=list)
