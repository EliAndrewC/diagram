exec(open('m.py').read().split("WANT=")[0])
import subprocess
S,rows=json.load(open('sum.json'))
def git(*a,c='/diagram/.worktrees/coordinator'): return subprocess.run(['git','-C',c]+list(a),capture_output=True,text=True).stdout.split('\n')
own={}
for e in L:
    if e['event']=='done' and e['utc']>'2026-12-23T19': own[e['detail']]=git('show','--name-only','--format=',e['commit'])
own['516 T19']=git('show','--name-only','--format=','dbf2cac65d')
for t,tr in [('511 T22','b6'),('502 T20','b9'),('516 T03','b7'),('519 T07','b5'),('511 T13','b1'),('511 T63','b2')]:
    own.setdefault(t,[x[3:] for x in git('status','--porcelain','--untracked-files=all',c='/diagram/.worktrees/'+tr) if x])
T=collections.defaultdict(lambda:collections.Counter())
for i in iv:
    if i['tree'].startswith('light'):continue
    t=i['task']
    R=sorted([r for r in P if r.get('clone','').endswith('/'+i['tree']) and i['start']<=ts(r['t0'])<=(i['end'] or NOW) and r['src']=='rust' and r['step'] in('test','build')],key=lambda r:r['t0'])
    if not R: continue
    ch={crate_of(p[5:]) for p in own.get(t,[]) if p.startswith('rust/') and src(p[5:])}-{None}
    ch={c[2:] if c.startswith('T:') else c for c in ch}
    ch|={crate_of(p[5:]) for p in own.get(t,[]) if p.startswith('rust/') and crate_of(p[5:])}
    E=edits(i);last={};built=set();tested=set();k=T[(t,i['tree'])]
    for r in R:
        d=ts(r['t1'])-ts(r['t0']);cr=[c[5:] for c in r.get('crates',[])]
        for c in cr:
            if r['step']=='build': built.add(c);continue
            tested.add(c);k['testruns']+=1;k['testsec']+=d
            cl=closure([c]) if c in man else set()
            if ch and not (cl&ch): k['unreach']+=1;k['unreachsec']+=d
            if c in last:
                lt=last[c]
                if not any(lt<te<ts(r['t0']) for te,x in E if x=='LOCK' or x in cl or x=='T:'+c): k['repeat']+=1;k['repeatsec']+=d
            last[c]=ts(r['t0'])
    k['crates_tested']=len(tested);k['crates_built']=len(built);k['built_never_tested']=len(built-tested);k['changed']=len(ch)
    bnt=built-tested
    k['bnt_sec']=sum(ts(r['t1'])-ts(r['t0']) for r in R if r['step']=='build' and {c[5:] for c in r.get('crates',[])}<=bnt and r.get('compiled'))
    if k['unreach']: print(t,'unreachable tested:',sorted({c for r in R if r['step']=='test' for c in [x[5:] for x in r.get('crates',[])] if ch and not (closure([c])&ch)})[:8],'changed',sorted(ch)[:5])
    if bnt: print(t,'built never tested',sorted(bnt)[:10])
for k,v in T.items(): print(k,{a:(round(b/60,1) if a.endswith('sec') else b) for a,b in v.items()})
