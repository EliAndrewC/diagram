import os
import json,collections,re,glob,statistics as S
exec(open('/tmp/501-t58-w/list.py').read().split("c=collections")[0])
src=open('phase.py').read(); exec(src[src.index('def calls'):src.index('rows=[]')])
rows=[r for r in json.load(open('rows.json')) if r['tr'] and r['utc']>='2026-12-14' and not r['type'].startswith('fixup')]
P=collections.defaultdict(list)
for p in glob.glob(C+'/l7r-events/*.jsonl'):
    for v in rd(p):
        if v.get('ev')=='Phase' and v.get('t0','')>='2026-12-14' and v.get('t1'): P[v.get('clone')].append(v)
def merge(l):
    o=[]
    for a,z in sorted(l):
        if o and a<=o[-1][1]: o[-1][1]=max(z,o[-1][1])
        else: o.append([a,z])
    return o
L=lambda l:sum(z-a for a,z in merge(l))/60
def minus(l,m):
    # minutes of l outside m
    return L(l+m)-L(m)
out=[]
for r in rows:
    b=[v for v in R[r['r']] if v['event']=='brief'];tree=b[-1]['tree'];t0=T(b[0]['utc']);t1=t0+r['min']*60
    vs=[v for v in P[tree] if T(v['t1'])>t0 and T(v['t0'])<t1]
    iv=lambda f:[(max(t0,T(v['t0'])),min(t1,T(v['t1']))) for v in vs if f(v)]
    cs=[c for p in r['files'] if os.path.exists(p) for c in calls(p) if c[0]<t1] if 'os' in globals() else []
    rev=[]; ag=[c for c in cs if c[2]=='Agent']; wr=[c for c in cs if 'wait-reply' in c[3]]
    for a in ag:
        e=[w[1] for w in wr if w[0]>=a[0]-1]; n=[x[0] for x in ag if x[0]>a[0]]
        e=[x for x in e if not n or x<=n[0]] 
        rev.append((a[0],max(e) if e else a[1]))
    plan=[(c[0],c[1]) for c in cs if re.search(r'make [^;|&]*(plan-delta|decide|claims-triage|plan-section)',c[3])]
    ck=iv(lambda v:v['step'] in('build','check','test','slot-wait','tool-build','lint','cover-build','cover-run') and v.get('make') in('builder-checks','rust-test','crate-checks','guard-messages'))
    u=' '.join(r['units']); 
    b_=[v for v in vs if v['step']in('build','check')]
    inn=[v for v in b_ if v.get('crates') and any(x in u for x in v['crates'])]
    bc=iv(lambda v:v['step']in('build','check'));
    pw=[v for v in vs if v['step']=='prewarm']
    named='rust/' in u and 'rust-changed' not in u
    out.append(dict(r=r['r'],utc=r['utc'],end=r['end'],min=r['min'],review=L(rev),review_alone=minus(rev,ck),plan_alone=minus(plan,ck+rev),rounds=len(ag),compile=L(bc),named=named,infail=L([(T(v['t0']),T(v['t1'])) for v in inn]),tool=L(iv(lambda v:v['step']=='tool-build')),slot=L(iv(lambda v:v['step']=='slot-wait')),prewarm=L(iv(lambda v:v['step']=='prewarm')),builds=len(b_),compiled=sum(v.get('compiled',0) or 0 for v in b_),bcruns=sum(1 for c in cs if 'make builder-checks' in c[3]),
     checkscall=L([(c[0],c[1]) for c in cs if outer(c[2],c[3])=='checks'])))
json.dump(out,open('deep2.json','w'))
def show(n,f):
    x=[o for o in out if f(o)]
    print('\n',n,len(x)); 
    for k in('min','review','review_alone','plan_alone','rounds','compile','infail','tool','slot','prewarm','builds','compiled','bcruns'):
        y=[o[k] for o in x]; print(f"  {k:13} median {S.median(y):6.1f} p90 {sorted(y)[int(.9*len(y))]:6.1f} total {sum(y):7.0f}")
show('done since 12-14',lambda o:o['end']=='done'); show('done since 12-20',lambda o:o['end']=='done' and o['utc']>='2026-12-20')
show('done, failing crates named',lambda o:o['end']=='done' and o['named'])
