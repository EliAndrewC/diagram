# S1836: each plan review of 2026-12-18T05Z to 12-26T05Z joined to the code change its builder handed in (same tree, sent between the
# tree's take and its hand-in), then the BLOCKED replies written out shuffled, with no size, for a reader blind to it.
# usage: join.py <hand-ins.json of hand_ins.py> <489-t82-passes.json of audit.py> <out dir>
import json,re,sys,random,collections
H=json.load(open(sys.argv[1])); R=[r for r in json.load(open(sys.argv[2])) if r['type']=='plan']; O=sys.argv[3]
by=collections.defaultdict(list)
for h in H:
    if h['take'] and h['m'] is not None: by[h['tree'].split('/')[-1]].append(h)
rev=[];un=0
for r in R:
    m=re.search(r'worktrees-([\w-]+?)/',r['parent'].split('projects/')[-1]); t=m and m[1]
    h=next((h for h in by.get(t,[]) if h['take'][:19]<=r['t0']<=h['utc'][:19]),None)
    if not h: un+=1; continue
    rev.append(dict(task=h['task'],commit=h['commit'],n=h['n'],code=h['code'],t0=r['t0'],wall=r['wall'],tok=r['fresh']+r['cached']+r['out'],verdict=r['verdict'],last=r['last'],prompt=r['prompt'],
      src=len(r.get('src_edits') or [])+len(r.get('shell_src') or []),rework=r.get('rework_s')))
json.dump(rev,open(O+'/reviews.json','w'))
print('plan reviews',len(R),'joined to a hand-in',len(rev),'not',un,'hand-ins',len(H),'timed',sum(map(len,by.values())))
c=[r for r in rev if r['code'] and r['n']>0]; print('of a change with code',len(c),'changes',len({r['commit'] for r in c}),'?',sum(r['verdict']=='?' for r in c))
b=[r for r in c if r['verdict']=='BLOCKED']; print('blocked',len(b),'changes',len({r['commit'] for r in b}))
random.seed(1836); random.shuffle(b)
json.dump(b,open(O+'/blocks.json','w'))
