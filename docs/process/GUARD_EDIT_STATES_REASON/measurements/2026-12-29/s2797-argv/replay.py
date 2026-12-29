# replay.py <old guard> <new guard>: each distinct Python command of the last 7 days' transcripts that runs a subprocess or a wrapper and names a tool that writes files, asked of both guards
import json,sys,subprocess,os,re,time,concurrent.futures as c
from collections import Counter
seen={}
since=time.time()-7*86400
for d,_,fs in os.walk(os.path.expanduser('~/.claude/projects')):
  for f in fs:
    p=os.path.join(d,f)
    if not f.endswith('.jsonl') or os.path.getmtime(p)<since: continue
    for l in open(p,errors='replace'):
      if '"tool_use"' not in l or 'python' not in l: continue
      try: r=json.loads(l)
      except ValueError: continue
      k=(r.get('message') or {}).get('content')
      for x in k if isinstance(k,list) else []:
        if x.get('type')=='tool_use' and x.get('name')=='Bash':
          m=x['input'].get('command','')
          if re.search(r'\b(run|call|check_call|check_output|Popen)\(',m) and re.search(r'''['"](/\S*/)?(sed|perl|cp|ln|install|rsync|truncate|vim?|nano|emacs|tee|rm|mv)['"]''',m): seen[m]=1
cmds=list(seen)
env=dict(os.environ,GUARD_LOG_DIR='/tmp/standalone-s2797-d/log',L7R_GUARD_TREE='/diagram/.worktrees/b1')
def ask(g,m):
  ev=dict(hook_event_name='PreToolUse',tool_name='Bash',session_id='s2797',tool_input=dict(command=m),cwd='/diagram')
  p=subprocess.run([g,'--only','make-only-hooks','PreToolUse'],input=json.dumps(ev),capture_output=True,text=True,env=env,timeout=100)
  return 'GUARD FILE' in p.stdout+p.stderr
with c.ThreadPoolExecutor(4) as e: res=list(e.map(lambda m:(ask(sys.argv[1],m),ask(sys.argv[2],m)),cmds))
print(len(cmds),Counter(res))
for m,(a,b) in zip(cmds,res):
  if a!=b: print('=====',a,b); print(m[:1500])
