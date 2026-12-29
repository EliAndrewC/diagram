exec(open('common.py').read())
import subprocess
def g(*a,c='/diagram/.worktrees/coordinator'): return subprocess.run(['git','-C',c]+list(a),capture_output=True,text=True).stdout
want=['516 T08','511 T23','516 T01','511 T21','511 T19','509 T48','main r698','511 T76','516 T54','501 T18','511 T93','511 T27','511 T12','502 T29','516 T19','516 T03','511 T22','511 T13','519 T07','511 T63','502 T20']
for e in L:
    if e['event']=='done' and e.get('detail') in want and e['utc']>'2026-12-23T19':
        c=e['commit'];
        files=g('show','--name-only','--format=%s',c).split('\n')
        r=[f for f in files[1:] if f.startswith(('rust/','Makefile','scripts/'))]
        print(e['detail'],c[:10],len(files)-2,'|',files[0][:80]);print('    ',r[:14],len(r))
for i in iv:
    if i['how']=='running' and i['task'] in want and not i['tree'].startswith('light'):
        t='/diagram/.worktrees/'+i['tree']
        s=g('status','--porcelain',c=t).split('\n')
        h=g('log','--format=%h %ct %s','-5',c=t)
        print('RUNNING',i['task'],i['tree'],[x for x in s if x][:20],'\n',h[:700])
