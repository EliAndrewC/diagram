import json,glob,collections,os
C=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-lane/**/*.jsonl',recursive=True)+glob.glob('/diagram/.git/l7r-*.jsonl')+glob.glob('/diagram/.git/*pool*'):
  if os.path.isdir(f) or 'attempts' in f: continue
  for l in open(f,errors='replace'):
    if 'hand-in-conflict' in l:
      try:v=json.loads(l)
      except Exception:continue
      k=v.get('ev') or v.get('event') or v.get('kind') or v.get('what')
      C[f.split('.git/')[1],k,str(v.get('t') or v.get('at') or v.get('ts'))[:10]]+=1
for k,n in sorted(C.items(),key=str)[-14:]:print(n,k)
