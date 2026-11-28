import json,collections,statistics,sys
from datetime import datetime
CUT='2026-11-28T18:50:00'
P=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
pool=('diagram-backlog-b1','diagram-backlog-t269','diagram-backlog-t270','diagram-backlog-t271')
rows=[json.loads(l) for l in open('t579-phase.jsonl')]
rows=[x for x in rows if x['t0']<CUT and x['clone'].rsplit('/',1)[-1] in pool]
for x in rows: x['a']=P(x['t0']); x['b']=P(x['t1']); x['d']=x['b']-x['a']; x['tree']=x['clone'].rsplit('-',1)[-1]
bc=[x for x in rows if x['make']=='builder-checks']
def tot(step,rs=bc):
    s=[x for x in rs if x['step']==step]
    return len(s),sum(x['code']!=0 for x in s),sum(x['d'] for x in s)/60
print('window 2026-11-28T00:00Z ..',CUT,'Z; pool trees; make=builder-checks')
for st in ('build','test','lint','format','slot-wait','slot-small','slot-tell'):
    print(' ',st,'lines %d red %d min %.1f'%tot(st))
for mk in ('format','crate-checks','rust-test','rust-cover','prewarm'):
    for st in ('lint','format','build','test','cover-build','cover-run','slot-wait','prewarm'):
        n,r,m=tot(st,[x for x in rows if x['make']==mk])
        if n: print('  make',mk,st,'lines %d red %d min %.1f'%(n,r,m))
# slot-wait inside lint spans
lint=[x for x in bc if x['step']=='lint']
sw=[x for x in bc if x['step']=='slot-wait']
inside=0;insn=0
for w in sw:
    for l in lint:
        if l['tree']==w['tree'] and l['a']-0.01<=w['a'] and w['b']<=l['b']+0.01:
            inside+=w['d'];insn+=1;break
print('slot-wait lines inside a lint span: %d of %d, %.1f of %.1f min'%(insn,len(sw),inside/60,sum(w['d'] for w in sw)/60))
bld=[x for x in bc if x['step']=='build']
inb=sum(w['d'] for w in sw if any(l['tree']==w['tree'] and l['a']-0.01<=w['a'] and w['b']<=l['b']+0.01 for l in bld))
print('slot-wait inside a build span: %.1f min'%(inb/60))
# runs: per tree, steps build/test/lint/format; gap>20s => new run
main=[x for x in bc if x['step'] in('build','test','lint','format')]
runs=[]
for tree in sorted(set(x['tree'] for x in main)):
    xs=sorted([x for x in main if x['tree']==tree],key=lambda x:x['a'])
    cur=None; ORD={'build':0,'test':1,'lint':2,'format':3}
    for x in xs:
        key=x['feat']+' '+str(x.get('task'))
        back=cur is not None and ORD[x['step']]<cur['stage']
        if cur is None or x['a']-cur['end']>20 or key!=cur['task'] or back:
            cur={'tree':tree,'task':key,'start':x['a'],'end':x['b'],'lines':[],'stage':0}; runs.append(cur)
        cur['lines'].append(x); cur['end']=max(cur['end'],x['b']); cur['stage']=max(cur['stage'],ORD[x['step']])
for r in runs:
    r['red']={st:[tuple(l.get('crates') or [l.get('name')]) for l in r['lines'] if l['step']==st and l['code']!=0] for st in('build','test','lint','format')}
    r['wall']=r['end']-r['start']
    r['lintmin']=sum(l['d'] for l in r['lines'] if l['step']=='lint')
print('check runs:',len(runs),'tasks:',len(set((r['task']) for r in runs)))
print('runs with a lint red:',sum(bool(r['red']['lint']) for r in runs),'; lint-only red (build,test green):',sum(bool(r['red']['lint']) and not r['red']['build'] and not r['red']['test'] for r in runs))
print('runs with build red',sum(bool(r['red']['build']) for r in runs),'test red',sum(bool(r['red']['test']) for r in runs),'format red',sum(bool(r['red']['format']) for r in runs),'any red',sum(any(r['red'].values()) for r in runs))
print('runs red on lint and/or format only:',sum((bool(r['red']['lint']) or bool(r['red']['format'])) and not r['red']['build'] and not r['red']['test'] for r in runs))
print('runs whose ONLY red is lint:',sum(bool(r['red']['lint']) and not r['red']['build'] and not r['red']['test'] and not r['red']['format'] for r in runs))
print('does format run after a red lint? runs with lint red that hold a format line:',sum(bool(r['red']['lint']) and any(l['step']=='format' for l in r['lines']) for r in runs))
# per task
bt=collections.defaultdict(list)
for r in runs: bt[r['task']].append(r)
print('\ntask runs lintred_runs lintred_lines lint_min checks_wall_min')
tl=[]
for t,rs in sorted(bt.items(),key=lambda kv:-sum(bool(r['red']['lint']) for r in kv[1])):
    lr=sum(bool(r['red']['lint']) for r in rs); ll=sum(len(r['red']['lint']) for r in rs)
    tl.append((t,len(rs),lr,ll,sum(r['lintmin'] for r in rs)/60,sum(r['wall'] for r in rs)/60))
for x in tl: print(' %s %d %d %d %.1f %.1f'%x)
print('tasks with >=1 lint red: %d of %d'%(sum(x[2]>0 for x in tl),len(tl)))
# episodes: per task+crate, a red lint line until the next green lint line of that crate in that task
eps=[]
for t,rs in bt.items():
    rs=sorted(rs,key=lambda r:r['start'])
    open_={}
    for i,r in enumerate(rs):
        for l in r['lines']:
            if l['step']!='lint': continue
            c=tuple(l['crates'])
            if l['code']!=0:
                if c not in open_: open_[c]={'task':t,'crate':c[0],'t_red':l['b'],'first':i,'reds':0,'tree':r['tree']}
                open_[c]['reds']+=1
            elif c in open_:
                e=open_.pop(c); e['t_green']=l['b']; e['last']=i
                # reruns: runs after first up to last
                rr=rs[e['first']+1:i+1]
                e['reruns']=len(rr); e['rerun_wall']=sum(x['wall'] for x in rr); e['span']=e['t_green']-e['t_red']
                e['other_red_in_reruns']=sum(bool(x['red']['build'] or x['red']['test']) for x in rr)
                eps.append(e)
    for c,e in open_.items(): e['t_green']=None; e['reruns']=None; eps.append(e)
closed=[e for e in eps if e['t_green']]
print('\nlint-red episodes (a crate red until its next green, per task):',len(eps),'closed',len(closed),'never green in window',len(eps)-len(closed))
print('red lines per episode:',collections.Counter(e['reds'] for e in eps))
print('reruns per closed episode:',sorted(collections.Counter(e['reruns'] for e in closed).items()))
sp=sorted(e['span'] for e in closed)
print('red->green seconds: median %.0f p75 %.0f p90 %.0f max %.0f; under 60s %d, 60-180 %d, 180-600 %d, over 600 %d'%(statistics.median(sp),sp[int(.75*len(sp))],sp[int(.9*len(sp))],sp[-1],sum(s<60 for s in sp),sum(60<=s<180 for s in sp),sum(180<=s<600 for s in sp),sum(s>=600 for s in sp)))
json.dump(runs and [dict(tree=r["tree"],task=r["task"],start=r["start"],end=r["end"],wall=r["wall"],red=r["red"],lintmin=r["lintmin"],crates=sorted(set(l["crates"][0] for l in r["lines"] if l.get("crates")))) for r in runs],open("t579-runs.json","w"))
json.dump(eps,open('t579-episodes.json','w'))
# rerun cost: union of rerun runs across episodes of a task (dedupe)
seen=set();wall=0;n=0;pure=0;purew=0
for t,rs in bt.items():
    rs=sorted(rs,key=lambda r:r['start'])
    for i,r in enumerate(rs[:-1]):
        if r['red']['lint']:
            nx=rs[i+1]; k=(t,i+1)
            if k in seen: continue
            seen.add(k); n+=1; wall+=nx['wall']
            if not r['red']['build'] and not r['red']['test']: pure+=1; purew+=nx['wall']
print('the run after each lint-red run: %d runs, %.1f min wall; after a run red on lint (build and test green): %d runs, %.1f min'%(n,wall/60,pure,purew/60))
allw=sum(r['wall'] for r in runs)/60
print('all builder-checks runs wall: %.1f min; median run %.0f s'%(allw,statistics.median(r['wall'] for r in runs)))
