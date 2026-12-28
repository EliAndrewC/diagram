import pickle,re,collections as C
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
o=pickle.load(open('/tmp/s2256-l5.pkl','rb'))
def inv(s,c):
  c=re.sub(r"<<-?\s*'?(\w+)'?.*?\n\1\b",'',c,flags=re.S)
  return re.search(r'(?:^|[;&|(\n]|timeout \d+|then|do|&&)\s*(?:\w+=\S*\s+)*(?:time\s+)?(?:timeout \d+\s+)?make\s+(?:-s\s+)?'+s+r'\b([^;|&\n]*)',c)
P={'decide':[('refused',r'decide: refused|refused - \d+ finding|make decide.*refused'),('usage/err',r'Error [12]'),('goes on',r'its check goes on|Terminated'),('small',r'small change - no plan review|asks no review|owes no'),('prompt',r'MODE 4: PLAN REVIEW'),('blocked',r'BLOCKED')],
'plan-delta':[('none owed',r'no block of .* is owed'),('refused',r'refused'),('prompt',r'MODE 4: PLAN REVIEW'),('goes on',r'its check goes on|Terminated')],
'guard-messages':[('suite red',r'HOOK TESTS FAILED|hooks-test FAILED|suite.*red|FAIL '),('wording owed',r'bundle alone|owes? (a|its) review|UNREVIEWED|no verdict'),('goes on',r'check goes on|Terminated|its build goes on'),('ok',r'each reviewed or baselined')],
'task-add':[('refused',r'refused|required|REFUSED'),('BLOCKED',r'BLOCKED')],
'wait-reply':[('owed',r'Error 3|still owed|owed'),('clear',r'\bCLEAR\b'),('blocked',r'\bBLOCKED\b')],
'plan-section':[('direct BLOCKED',r'BLOCKED'),('no section',r'no (plan )?section|not found|names no')],
'switches':[],'hooks-test':[('red',r'FAILED|FAIL '),('green',r' green')],'builder-next':[]}
import sys
for s in P:
  x=[(a,inv(s,a['cmd'])) for a in o if a['role']=='builder' and inv(s,a['cmd'])]
  n=C.Counter(); d=0
  for a,m in x:
    lab=next((k for k,r in P[s] if re.search(r,a['out'])),'other'); a['lab']=lab; n[lab]+=1; d+=p(a['t2'])-p(a['t'])
  print(s,len(x),'sessions',len({a['f'] for a,_ in x}),round(d/60),'min',dict(n))
  if s=='guard-messages': print(C.Counter('BUNDLE' if 'BUNDLE' in m[1] else 'KEY' if 'KEY' in m[1] else 'SUITE' if 'SUITE' in m[1] else 'bare' for a,m in x))
  if s=='wait-reply': print(C.Counter(re.search(r'FORM=(\S+)',m[1]).group(1) if 'FORM=' in m[1] else '?' for a,m in x))
  k=[a for a,_ in x if a['lab'] in('other','refused','no section','wording owed','suite red')]
  import random; random.seed(1)
  for a in random.sample(k,min(8,len(k))): print('   *',a['lab'],a['cmd'][-160:].replace('\n',' '),'>>',a['out'][:420].replace('\n',' | '))
