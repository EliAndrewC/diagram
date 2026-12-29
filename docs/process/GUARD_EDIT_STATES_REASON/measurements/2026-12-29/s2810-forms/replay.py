# replay.py <old guard> <new guard> <out.jsonl> <scratch dir>: each distinct Python command of the last 7 days' transcripts that
# calls a runner of commands, asked of both guards' make-only-hooks and, each builder's tree named in it read as the one tree where
# a gate is seen running (/diagram), gate-write-hooks; a line a command, with each answer and its seconds
import json,sys,subprocess,os,re,time,concurrent.futures as c
from collections import Counter
RUNNERS=r'\b(run|call|check_call|check_output|Popen|system|popen|getoutput|getstatusoutput|exec[lv]p?e?|spawn[lv]?p?e?|posix_spawnp?|create_subprocess_(exec|shell))\('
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
          if 'python' in m and re.search(RUNNERS,m): seen[m]=1
# judged first: those the change reaches most - a new runner, or a loop or a built line beside a commit, an add, a make or a write
FIRST=r"exec[lv]p?e?\(|spawn[lv]?p?e?\(|create_subprocess|['\"](commit|add|make|rm|mv|cp|sed|tee)['\"]|\.format\(|\.join\("
cmds=sorted(seen,key=lambda m:not re.search(FIRST,m))
print(sum(1 for m in cmds if re.search(FIRST,m)),'judged first',flush=True)
print(len(cmds),'commands',flush=True)
old,new,out_at,scratch=sys.argv[1:5]
# a `make done` standing in each tree
proc=os.path.join(scratch,'proc')
trees=['/diagram']
for i,t in enumerate(trees):
  d=os.path.join(proc,str(100+i)); os.makedirs(d,exist_ok=True)
  open(os.path.join(d,'cmdline'),'w').write('make\0done\0')
  if not os.path.islink(os.path.join(d,'cwd')): os.symlink(t,os.path.join(d,'cwd'))
env=dict(os.environ,GUARD_LOG_DIR=os.path.join(scratch,'log'),L7R_SESSION_PROC=proc)
def ask(g,guard,words,m):
  ev=dict(hook_event_name='PreToolUse',tool_name='Bash',session_id='s2810',tool_input=dict(command=m),cwd='/diagram')
  if guard=='gate-write-hooks': ev['tool_input']=dict(command=re.sub(r'/diagram/\.worktrees/[\w.-]+','/diagram',m))
  t=time.time()
  try: p=subprocess.run([g,'--only',guard,'PreToolUse'],input=json.dumps(ev),capture_output=True,text=True,env=env,cwd='/diagram',timeout=20)
  except subprocess.TimeoutExpired: return 'over 20 s',20
  return 'refused' if words in p.stdout+p.stderr else 'passes',round(time.time()-t,2)
def both(m):
  return m,{n:(ask(old,g,w,m),ask(new,g,w,m)) for n,g,w in [('guard-file','make-only-hooks','GUARD FILE'),('gate','gate-write-hooks','BLOCKED (gate-write)')]}
n=Counter(); out=open(out_at,'w')
with c.ThreadPoolExecutor(6) as e:
  for m,a in e.map(both,cmds):
    for k,(x,y) in a.items(): n[k,x[0],y[0]]+=1
    out.write(json.dumps([a,m])+'\n'); out.flush()
for k,v in sorted(n.items()): print(k,v)
for i in (0,1):
  for k in ('guard-file','gate'):
    s=sorted(json.loads(l)[0][k][i][1] for l in open(out_at))
    print(['old','new'][i],k,'median',s[len(s)//2],'99th',s[len(s)*99//100],'max',s[-1])
