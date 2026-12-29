# replay.py <guard> <list.json>: each command judged by the guard's Bash gate for make-only and guard-file; prints refused ones
import json,sys,subprocess,os,concurrent.futures as c,re
g,l=sys.argv[1:3]; o=json.load(open(l))
env=dict(os.environ,GUARD_LOG_DIR='/tmp/standalone-s2541-d/log',L7R_GUARD_TREE='/diagram/.worktrees/b5')
def one(x):
    r=[]
    for guard in ('make-only-hooks','guard-file-hooks'):
        ev=dict(hook_event_name='PreToolUse',tool_name='Bash',session_id='s2541',tool_input=dict(command=x['cmd']),cwd=x['cwd'])
        p=subprocess.run([g,'--only',guard,'PreToolUse'],input=json.dumps(ev),capture_output=True,text=True,env=env,timeout=100)
        t=p.stdout+p.stderr
        if 'GUARD FILE written' in t: r.append('guard')
        elif 'COMMAND SUBSTITUTION' in t: r.append('comment')
        elif p.returncode: r.append('other:'+t[:80])
    return r
with c.ThreadPoolExecutor(4) as e: res=list(e.map(one,o))
import collections
print(collections.Counter(tuple(r) for r in res))
for i,(x,r) in enumerate(zip(o,res)):
    if r and len(o)<200: print(i,x['task'],r)
json.dump(res,open(l+'.res','w'))
