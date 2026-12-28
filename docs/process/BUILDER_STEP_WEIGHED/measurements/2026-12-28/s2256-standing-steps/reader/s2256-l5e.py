exec(open('/tmp/s2256-l5c.py').read().split("import sys")[0])
def B(s): return [(a,inv(s,a['cmd'])) for a in o if a['role']=='builder' and inv(s,a['cmd'])]
# decide: label-only refusals
n=lab=nof=0
for a,_ in B('decide'):
  if 'decide: refused' not in a['out']: continue
  n+=1; f=re.findall(r'^\(\d+\) (.*)',a['out'],re.M)
  if not f: nof+=1
  elif all('label' in x[:200] for x in f): lab+=1
print('decide refused runs',n,'label-only',lab,'finding text cut off',nof)
c=C.Counter()
for a,_ in B('plan-delta'):
  t=a['out']; c['none' if 'is owed a review' in t and 'no block' in t else 'prompt' if re.search(r'PLAN REVIEW of \d+ changed',t) else 'refused' if 'plan-delta: refused' in t else 'other']+=1
print('delta',c)
pd=[a for a,_ in B('plan-delta')]
print('delta after a builder-done refusal in same session:')
ids=C.defaultdict(list)
c=C.Counter();sm=[]
for a,m in B('wait-reply'):
  t=a['out']; c['still' if re.search(r'Error 3|not (yet )?(in|landed)|no reply|still',t) else 'BLOCKED' if 'BLOCKED' in t else 'CLEAR' if 'CLEAR' in t else 'other']+=1
  if not re.search('CLEAR|BLOCKED|Error 3',t): sm.append(t[:250])
print('wait',c); import random; random.seed(2); print(random.sample(sm,min(6,len(sm))))
c=C.Counter()
for a,_ in B('task-add'):
  t=a['out']; c['filed' if re.search(r'filed|task-add: (S|T|F)\d+|^S\d+',t,re.M) else 'refused' if 'refused' in t or 'required' in t else 'other']+=1
print('task-add',c)
for a,_ in B('task-add')[:6]: print('  ',a['out'][:300].replace('\n',' | '))
for s in('switches','builder-next','hooks-test'):
  x=B(s); print(s,len(x),'sessions',len({a['f'] for a,_ in x}))
  for a,m in x[:14]: print('   ',a['f'].split('/')[-1][:14],re.sub(r'.*?(.{70}make (?:-s )?'+s+'.{60}).*',r'\1',a['cmd'].replace('\n',' '))[:170],'>>',a['out'][:130].replace('\n',' | '))
x=B('guard-messages'); c=C.Counter()
for a,m in x:
  t=a['out']; k='KEY' if 'KEY' in m[1] else 'BUNDLE' if 'BUNDLE' in m[1] else 'SUITE'
  r='suite red' if re.search(r'HOOK TESTS FAILED',t) else 'wording red' if 'its bundle alone' in t or 'UNREVIEWED' in t else 'cut' if re.search('Terminated|rc 124|goes on',t) else 'green' if 'reviewed or baselined' in t else 'other'
  c[k,r]+=1
print(c)
