import os,time,collections,datetime as D
R=[l.rstrip('\n').split('\t') for l in open(os.path.expanduser('~/.claude/guard-log/stop-timing.tsv'))]
def rows(a,b):
  o=[]
  for x in R:
    if len(x)>3 and x[1]=='PostToolUse' and x[2]=='checks-hooks' and a<=x[0]<b: o.append((D.datetime.fromisoformat(x[0].replace('Z','+00:00')).timestamp(),float(x[3]),x[5] if len(x)>5 else ''))
  return o
for a,b in(('2026-12-22T15:30','2026-12-22T19:08:59'),('2026-12-22T19:09','2026-12-22T21:42')):
  o=rows(a,b); n=len(o)
  # end stamps are whole seconds; a call overlaps another where their [end-dur,end] spans meet
  k=[sum(1 for q in o if q is not p and q[0]-q[1]<p[0] and p[0]-p[1]<q[0]) for p in o]
  alone=sorted(p[1] for p,c in zip(o,k) if c==0); many=sorted(p[1] for p,c in zip(o,k) if c>=3)
  md=lambda v:v and v[len(v)//2]
  # union of spans: wall time in which any slow call was running
  u=0;e=0
  for s,t in sorted((p[0]-p[1],p[0]) for p in o):
    if t>e: u+=t-max(s,e); e=t
  print(a,b,'rows',n,'sum %.0f'%sum(p[1] for p in o),'union %.0f'%u,'alone n',len(alone),'med',md(alone),'max',alone and alone[-1],'| 3+ others n',len(many),'med',md(many),'max',many and many[-1],'>=10s',sum(p[1]>=10 for p in o),'sum of those %.0f'%sum(p[1] for p in o if p[1]>=10))
  c=collections.Counter()
  for p in o:c[p[2]]+=p[1]
  print('  by tree',[(q.replace('/diagram/.worktrees/',''),round(v)) for q,v in c.most_common(12)])
