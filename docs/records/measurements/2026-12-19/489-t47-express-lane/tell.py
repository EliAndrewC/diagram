# each slot-tell of a test build joined to the first build line of the same tree and crate after it; counts by compiled crates
import json,sys,collections,statistics as st
from datetime import datetime
S=sys.argv[1]
P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
rows=json.load(open(S+'/rows.json'))
for r in rows: r['a']=P(r['t0']); r['b']=P(r['t1']) if r.get('t1') else r['a']
rows.sort(key=lambda r:r['a'])
pool=lambda r: (r.get('clone') or '').split('/')[-1].startswith('b') and (r.get('clone') or '').startswith('/diagram/.worktrees/b')
by=collections.defaultdict(list)
for r in rows: by[r.get('clone')].append(r)
waits=lambda l,a,b:sum(x['b']-x['a'] for x in l if x.get('step')=='slot-wait' and x['a']>=a-1 and x['b']<=b+1)
out=collections.Counter(); durs=collections.defaultdict(list); w=collections.Counter(); ex=[]
for cl,l in by.items():
    if not cl or not '/b' in cl: continue
    prev={}
    for i,r in enumerate(l):
        if r.get('step')!='slot-tell': continue
        for q in l[i+1:i+40]:
            if q.get('step') in('build','prewarm','lint') and q.get('crates')==r.get('crates') and abs(q['a']-r['b'])<3 : break
        else: out[('nojoin',r['code'])]+=1; continue
        n=q.get('compiled'); ww=waits(l,q['a'],q['b']); d=q['b']-q['a']-ww
        k=(q['step'],'tell%d'%r['code'],'n=%s'%(n if n is None or n<3 else '3+'))
        out[k]+=1; durs[k].append(d); w[k]+=ww
        if k==('build','tell1','n=1') : ex.append((r['t0'],cl,r['crates'][0],r['make'],round(d,1),round(ww,1),r.get('task')))
for k,v in sorted(out.items(),key=str): print(k,v,'work med %.1f p90 %.1f wait min %.1f'%(st.median(durs[k]),sorted(durs[k])[int(.9*len(durs[k]))],w[k]/60) if k in durs else '')
json.dump(ex,open(S+'/ex.json','w'))
print('--- tell1 n=1 by make',collections.Counter(e[3] for e in ex).most_common()); print(collections.Counter(e[2] for e in ex).most_common(12)); print(*ex[-12:],sep='\n')
# check steps
ck=[(r['b']-r['a'],waits(by[r['clone']],r['a'],r['b'])) for r in rows if r.get('step')=='check' and '/b' in (r.get('clone') or '')]
x=sorted(a-b for a,b in ck); print('check n',len(x),'work p50 %.1f p90 %.1f max %.1f'%(x[len(x)//2],x[int(.9*len(x))],x[-1]),'under30',sum(v<30 for v in x),'wait min %.0f'%(sum(b for a,b in ck)/60))
