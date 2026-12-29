# replay.py <old guard> <new guard> <out.jsonl>: each distinct Python command of the last 7 days' transcripts that calls a runner of commands, asked of both guards; a line a command, with each answer and its seconds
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
          if re.search(r'\b(run|call|check_call|check_output|Popen|system|popen|getoutput|getstatusoutput)\(',m): seen[m]=1
cmds=list(seen)
print(len(cmds),'commands',flush=True)
env=dict(os.environ,GUARD_LOG_DIR='/tmp/standalone-s2801-log')
def ask(g,m):
  ev=dict(hook_event_name='PreToolUse',tool_name='Bash',session_id='s2801',tool_input=dict(command=m),cwd='/diagram')
  t=time.time()
  try: p=subprocess.run([g,'--only','make-only-hooks','PreToolUse'],input=json.dumps(ev),capture_output=True,text=True,env=env,timeout=20)
  except subprocess.TimeoutExpired: return 'over 20 s',20
  return 'refused' if 'GUARD FILE' in p.stdout+p.stderr else 'passes',round(time.time()-t,2)
def both(m): return m,ask(sys.argv[1],m),ask(sys.argv[2],m)
n=Counter(); out=open(sys.argv[3],'w')
with c.ThreadPoolExecutor(6) as e:
  for m,a,b in e.map(both,cmds):
    n[a[0],b[0]]+=1; out.write(json.dumps([a,b,m])+'\n'); out.flush()
print(n)
