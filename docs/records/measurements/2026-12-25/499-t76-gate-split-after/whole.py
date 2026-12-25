# 499 T76: each day's area builds of the builders' trees, replayed as builds of one whole l7r-gate.
# python3 whole.py <dir of l7r-events> <rust/ of develop in day 1> <the same in day 2> <the same on 2026-12-24> <rows file to write>
# Each Phase line's `rebuilt` names the crates cargo recompiled. A crate recompiled is EDITED unless a crate it builds on was
# recompiled with it, or since its own last compile in that tree. A whole gate would have recompiled each edited crate and every
# gate crate built on it, once, and linked once; a build with no edited crate it would have been spared.
import sys,json,glob,re,os,datetime as dt,collections
A=sys.argv
sys.argv=A[:1]
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(1,os.path.join(os.path.dirname(os.path.abspath(__file__)),"../../2026-12-20/499-t31-gate-split"))
import graph as G
def ts(s): return dt.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
SHARE={'l7r-gate-lane':.89,'l7r-gate-land':.72,'l7r-gate-rest':.62,'l7r-gate-measure':.51,'l7r-gate-task':.49,'l7r-gate-checks':.45,'l7r-gate-reviews':.25,'l7r-gate':1}
def day(events,root,a,b,trees):
    g,names=G.graph(root); gate=G.closure(g,['rust/gate']); prog={d for d in g if d.startswith('rust/gate/programs/')}
    allc=gate|prog; n2d={names[d].replace('-','_'):d for d in g}
    lines={d:G.keyed_lines(root,d) for d in allc}
    rev=collections.defaultdict(set)
    for d in gate:
        for p in g[d]: rev[p].add(d)
    def up(s):
        seen=set();q=list(s)
        while q:
            x=q.pop()
            if x in seen or x not in gate: continue
            seen.add(x);q+=rev[x]
        return seen
    dep={d:G.closure(g,g[d]) for d in g}
    P={}
    for f in glob.glob(events+'/*.jsonl'):
        for l in open(f,errors='replace'):
            if '"tool-build"' not in l: continue
            try:r=json.loads(l)
            except ValueError: continue
            if r.get('ev')=='Phase' and r.get('step')=='tool-build' and ts(a)-86400<=ts(r['t0'])<ts(b) and str(r.get('name')).startswith('l7r-gate') and re.search(trees,r['clone']): P[(r['t0'],r['clone'],r['name'])]=r
    last=collections.defaultdict(dict); rows=[]; unknown=[]
    for r in sorted(P.values(),key=lambda r:r['t1']):
        inw=ts(r['t0'])>=ts(a); s=ts(r['t1'])-ts(r['t0'])
        if 'rebuilt' not in r or r['code']!=0:
            if inw: unknown.append(s)
            continue
        t=ts(r['t1']); L=last[r['clone']]
        reb={n2d[x] for x in (y.replace('-','_') for y in r['rebuilt']) if x in n2d}&allc
        ed={c for c in reb&gate if not any((p in reb) or L.get(p,-2)>L.get(c,-1) for p in dep[c]&gate)}
        for c in reb: L[c]=t
        if inw:
            rows.append(dict(t0=r['t0'],tree=r['clone'].split('/')[-1],task=r.get('task'),make=r.get('make'),name=r['name'],s=round(s,1),
              lines=sum(lines[c] for c in reb),whole_lines=sum(lines[c] for c in up(ed)),edited=sorted(ed)))
    return rows,sum(lines[d] for d in gate),unknown
BUILDER=r'/b\d+$'; HAND=r'/diagram/\.worktrees/(?!b\d+$|check|land|coordinator)'
W=[('day 1',A[2],'2026-12-21T13:35:47Z','2026-12-22T13:35:47Z',BUILDER),('day 2',A[3],'2026-12-22T13:35:47Z','2026-12-23T13:35:47Z',BUILDER),
   ('since f61079d451, the trees worked by hand',A[4],'2026-12-24T02:43:35Z','2026-12-25T02:43:35Z',HAND)]
allrows={}
for nm,root,a,b,trees in W:
    R,TOT,unk=day(A[1],root,a,b,trees); allrows[nm]=R
    halt=[r for r in R if r['s']>=3600]; print(nm,'left out, the machine halted:',[(r['t0'],r['tree'],r['name'],r['s']) for r in halt]); R=[r for r in R if r['s']<3600]
    S=sum(r['s'] for r in R); L=sum(r['lines'] for r in R)/1000; N=len(R); K=[r for r in R if r['edited']]; WL=sum(r['whole_lines'] for r in K)/1000
    print(f'== {nm}: {N} builds with their crates named ({len(unk)} without or failed, {sum(unk):.0f} s, left out); whole gate {TOT/1000:.1f}k keyed lines')
    print(f'  as built: {S:.0f} s, {L:.0f}k lines recompiled, {N} links')
    print(f'  as one whole gate: {len(K)} builds, {WL:.0f}k lines; {N-len(K)} builds spared, holding no edit')
    for link in (3,6,12,24):
        ls=sum(link*SHARE[r['name']] for r in R); rate=(S-ls)/L; w=rate*WL+link*len(K)
        print(f'  link {link:2} s: {rate:.2f} s a 1,000 lines; whole {w:.0f} s; the split saved {w-S:.0f} s ({100*(w-S)/w:.0f}%)')
    c=collections.defaultdict(lambda:[0,0,0,0])
    for r in R:
        x=c[r['name']];x[0]+=1;x[1]+=r['s'];x[2]+=r['lines']/1000;x[3]+=not r['edited']
    for k,v in sorted(c.items()):print(f'   {k:17} {v[0]:3} builds {v[1]:6.0f} s {v[2]:6.0f}k lines; {v[3]} with no edit of their own')
    N0=[r for r in R if not r['edited']];print(f'  the {len(N0)} spared builds as built: {sum(r["s"] for r in N0):.0f} s')
    print('  longest:',[(r['t0'],r['tree'],r['name'],round(r['s'])) for r in sorted(R,key=lambda r:-r['s'])[:3]])
json.dump(allrows,open(A[5],'w'),indent=0)
