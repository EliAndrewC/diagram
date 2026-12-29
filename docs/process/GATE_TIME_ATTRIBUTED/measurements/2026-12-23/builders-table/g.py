exec(open('m.py').read().split("WANT=")[0])
tools={'l7r-rust':['gate/crates/rustc'],'l7r-gate-rest':['gate/programs/rest'],'l7r-gate-checks':['gate/programs/checks'],'l7r-gate-reviews':['gate/programs/reviews'],'l7r-guard':['guard']}
S,rows=json.load(open('sum.json'))
for r in rows:
    if ' tool-build ' not in r[3]: continue
    name=r[3].split()[-1];task,tree=r[0],r[1];t0=ts('2026-12-23T'+r[2]+'Z')
    i=[i for i in iv if i['tree']==tree and i['task']==task and i['start']<=t0<=(i['end'] or NOW)][0]
    E=edits(i);cl=closure(tools[name])
    ed=sorted({c[2:] if c.startswith('T:') else c for t,c in E if t<t0 and c in cl})
    print(task,r[2],name,r[5],'wait',r[6],'edited-or-moved-in-closure:',[c.replace('gate/crates/','').replace('guard/shared/','s/') for c in ed][:8],len(ed),'|',r[15])

print('---own')
import subprocess
own={}
for e in L:
    if e['event']=='done' and e['utc']>'2026-12-23T19':
        o=subprocess.run(['git','-C','/diagram/.worktrees/coordinator','show','--name-only','--format=',e['commit']],capture_output=True,text=True).stdout.split()
        own[e['detail']]=o
for t,tr in [('511 T22','b6'),('502 T20','b9'),('516 T03','b7'),('519 T07','b5'),('511 T13','b1'),('511 T63','b2')]:
    o=subprocess.run(['git','-C','/diagram/.worktrees/'+tr,'status','--porcelain','--untracked-files=all'],capture_output=True,text=True).stdout.split('\n')
    own.setdefault(t,[x[3:] for x in o if x])
own['516 T19']=subprocess.run(['git','-C','/diagram/.worktrees/coordinator','diff','--name-only','d82b07ab~1','d82b07ab'],capture_output=True,text=True).stdout.split()
for r in rows:
    if ' tool-build ' not in r[3]: continue
    name=r[3].split()[-1];task=r[0];cl=closure(tools[name])
    hit=sorted({crate_of(p[5:]) for p in own.get(task,[]) if p.startswith('rust/') and src(p[5:]) and not src(p[5:]).startswith('T:') and crate_of(p[5:]) in cl})
    print(task,name,r[2],'own crates in closure:',len(hit),hit[:4], 'own rust files',sum(p.startswith('rust/') for p in own.get(task,[])))
