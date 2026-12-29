import json,os,re,glob,sys,collections
S="2026-12-28T02:58:23"
out=[]
b=0
for d,_,fs in os.walk(os.path.expanduser('~/.claude/projects')):
  for f in fs:
    if not f.endswith('.jsonl'): continue
    p=os.path.join(d,f)
    if os.path.getmtime(p)<1798426703: continue
    first=None;cmds={};n=0
    try: lines=open(p,errors='replace')
    except: continue
    rec=[];kind=None
    for l in lines:
      try:r=json.loads(l)
      except:continue
      if r.get('type') not in('user','assistant'):continue
      c=r['message'].get('content')
      if first is None and r['type']=='user':
        t=c if isinstance(c,str) else ' '.join(x.get('text','') for x in c if isinstance(x,dict))
        m=re.search(r'BUILDER-BRIEF \S+ (\S+) KIND=(\w+)',t)
        first=r.get('timestamp','')
        if not m or m[2]!='fix' or first<S: break
        kind=m[1]; b+=1
      if not isinstance(c,list):continue
      for x in c:
        if x.get('type')=='tool_use': cmds[x['id']]=(x['name'],x['input'])
        elif x.get('type')=='tool_result':
          s=x['content'] if isinstance(x['content'],str) else ' '.join(y.get('text','') for y in x['content'])
          if x.get('is_error') and 'BLOCKED' in s and 'a GUARD FILE written from a shell' in s:
            out.append(dict(task=kind,ts=r.get('timestamp'),cwd=r.get('cwd'),cmd=cmds.get(x['tool_use_id'],('',{}))[1].get('command',''),msg=s))
out.sort(key=lambda o:o['ts'])
json.dump(out,open('/tmp/standalone-s2541-d/ref.json','w'))
print(b,len(out))
