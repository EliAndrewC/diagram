import json,glob,collections,statistics as S
from datetime import datetime as D
ts=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
B=collections.defaultdict(list);T=collections.defaultdict(list);w=collections.defaultdict(list);wide=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
  for l in open(f,errors='replace'):
    if '"Phase"' not in l: continue
    try:r=json.loads(l)
    except: continue
    if not '2026-12-23'<=r.get('t','')<'2026-12-26': continue
    c=r.get('crates') or [];s=r['step']
    if s=='slot-wait': w[(r['clone'],r.get('run'))].append((ts(r['t0']),ts(r['t1'])));continue
    if s not in('build','test'): continue
    g=[x for x in c if x.startswith('rust/guard') and 'shared' not in x]
    if g: (B if s=='build' else T)[len(c)==1].append((g,c,r))
def dur(r):
    a,b=ts(r['t0']),ts(r['t1']); return b-a-(sum(max(0,min(y,b)-max(x,a)) for x,y in w[(r['clone'],r.get('run'))]) if r['step']=='build' else 0)
per=collections.defaultdict(lambda:[0,0,0,0,0.0,0.0])
for g,c,r in B[True]:
    p=per[g[0]];n=r.get('compiled');d=dur(r)
    if not n: continue
    p[0]+=1;p[4]+=d/60
    if d>=40: p[1]+=1
for g,c,r in T[True]:
    p=per[g[0]];p[2]+=1;p[5]+=dur(r)/60
print('lone: builds that compiled, of them 40 s or more, test steps, build min, test min')
t=[0]*6
for k,p in sorted(per.items()): print(k,p[0],p[1],p[2],round(p[4]),round(p[5],1)); t=[a+b for a,b in zip(t,p)]
print('all',t[0],t[1],t[2],round(t[4]),round(t[5]))
for s,x in(('build',B[False]),('test',T[False])): print('with others',s,len(x),'min',round(sum(dur(r) for _,_,r in x)/60))
