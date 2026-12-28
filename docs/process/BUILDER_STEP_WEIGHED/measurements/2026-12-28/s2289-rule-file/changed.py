# Of the rule files that told of a change (as the builders' transcripts hold them): what kinds of change each told, and what the task's
# file says since: rule-confirmed, or another rule than the file gave.
import json,glob,re,os,collections,subprocess
C=collections.Counter();out=collections.Counter();seen={};day={}
for f in glob.glob(os.path.expanduser('~/.claude/projects/-diagram*/**/*.jsonl'),recursive=True):
  if os.path.getmtime(f)<1798243200: continue
  for i,l in enumerate(open(f,errors='replace')):
    if i>150: break
    if not re.search(r'CHANGED SINCE (THE TASK WAS FILED|ITS RULE WAS LAST CONFIRMED) \(',l) or 'its process rule' not in l: continue
    try:
      v=json.loads(l); v['timestamp']
    except:continue
    c=v.get('message',{}).get('content')
    for x in c if isinstance(c,list) else []:
      if x.get('type')!='tool_result':continue
      t=x['content'] if isinstance(x['content'],str) else ''.join(y.get('text','') for y in x['content'])
      for m in re.finditer(r'^\W*## (\S+) (\S+): its process rule\n(.*?)(?=^\W*## \S+ \S+: its process rule|\Z)',t,re.S|re.M):
        if re.search(r'CHANGED SINCE (?:THE TASK WAS FILED|ITS RULE WAS LAST CONFIRMED) \(\w{10}\)',m[3]) and m[2] not in('T01',) : seen[(m[1],m[2])]=m[3]; day[(m[1],m[2])]=v['timestamp'][:10]
def file(k,t):
  n=t if k=='standalone' else f'F{k}.{t}'
  g=glob.glob(f'/diagram/specs/**/{n}.md',recursive=True); return open(g[0]).read() if g else ''
for (k,t),b in sorted(seen.items()):
  told=b.split('CHANGED SINCE')[1]
  ks=set()
  for l in told.splitlines()[1:]:
    if 'has other words' in l or 'on the card no longer' in l or 'and did not' in l: ks.add('the rule itself')
    elif 'rules added' in l: ks.add('rule added to decision')
    elif 'its files cite' in l: ks.add('rule added, files cite')
    elif "history" in l:
      ks.add('history')
  key=' + '.join(sorted(ks)); C[key]+=1
  tx=file(k,t); given=set(re.findall(r'^- (?:serves|changes|adds) `([^`]+)`',b,re.M))
  r=re.search(r'^rule: (.*)$',tx,re.M); now=set(re.findall(r'(?:serves|changes|adds) ([A-Z_]+\.\w+)',r[1])) if r else set()
  o='no file' if not tx else 'another rule named' if now!=given else 'confirmed' if 'rule-confirmed:' in tx else 'nothing written'
  out[(day[(k,t)],o)]+=1; print(day[(k,t)],k,t,key,'->',o, sorted(now^given) if o=='another rule named' else '')
print(len(seen),C.most_common()); print(sorted(out.items()))
