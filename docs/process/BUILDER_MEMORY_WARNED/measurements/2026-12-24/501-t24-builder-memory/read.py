# 501 T24: each held tree's tree_pss (GiB) in the sampler's samples: a task's peak and mean, and what each cap would have crossed.
import json,glob,collections
P=collections.defaultdict(list);tot=0;first=last=None;gaps=[]
S=[]
for f in glob.glob('/diagram/.git/l7r-events/samples/mem-samples*.jsonl'):
  for l in open(f):
    try:d=json.loads(l)
    except ValueError:continue
    if 'tree_pss' in d:S.append(d)
import sys
S=[d for d in S if sys.argv[1]<=d['utc']<sys.argv[2]] # <from> <to>, UTC
S.sort(key=lambda d:d['utc'])
for d in S:
  for k,v in d['tree_pss'].items():P[k].append((d['utc'],v/2**30))
print('samples',len(S),S[0]['utc'],S[-1]['utc'],'tasks',len(P))
def pc(x,q):
  x=sorted(x);return x[min(len(x)-1,int(q*len(x)))]
for n,x in(('peak',[max(v for _,v in p) for p in P.values()]),('mean',[sum(v for _,v in p)/len(p) for p in P.values()])):
  print(n,{q:round(pc(x,q),2) for q in(.1,.5,.9,.99,1)})
allv=[v for p in P.values() for _,v in p];print('tree-samples',len(allv),{q:round(pc(allv,q),2) for q in(.5,.9,.99,.999,1)})
for c in(1,1.25,1.5,1.75,2,2.5,3,4):
  over={k:sum(v>c for _,v in p) for k,p in P.items()}
  n=sum(o>0 for o in over.values())
  ep=0
  for p in P.values():
    on=False
    for _,v in p:
      if v>c and not on:ep+=1
      on=v>c
  print('cap',c,'tasks over',n,'tree-samples over',sum(over.values()),'episodes',ep)
for k,p in sorted(P.items(),key=lambda kp:-max(v for _,v in kp[1]))[:12]:
  u,v=max(p,key=lambda t:t[1]);d=next(d for d in S if d['utc']==u);print(k,u,round(v,2),'rustc',d['rustc'],'top',round(d['top_rss']/2**30,2),d['top_args'][:110],'shared',round(d.get('shared',{}).get('used',0)/2**30,2))
print('EPISODES')
for c in(2,2.5,3):
  for k,p in P.items():
    i=0
    while i<len(p):
      if p[i][1]>c:
        j=i
        while j+1<len(p) and p[j+1][1]>c:j+=1
        if c==3 or j-i>=2:
          u,v=max(p[i:j+1],key=lambda t:t[1]);d=next(d for d in S if d['utc']==u)
          print(c,k,p[i][0],'samples',j-i+1,'max',round(v,2),'rustc',d['rustc'],'top',round(d['top_rss']/2**30,2),d['top_args'][-60:])
        i=j+1
      else:i+=1
