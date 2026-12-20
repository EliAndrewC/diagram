# The compiling calls of a window, streamed from the event logs and the sampler: extract.py <out.json> <from> <to>
# Each job: arrival (its wait taken out of its span), service seconds, class, step, crates compiled, observed wait, start, tree.
import json,glob,sys,collections
from datetime import datetime
out,lo,hi=sys.argv[1:4]; E='/diagram/.git/l7r-events/'
P=lambda x: datetime.fromisoformat(x.replace('Z','+00:00')).timestamp()
KEEP={'build','check','tool-build','lint','cover-build','prewarm','slot-wait','slot-tell','slot-small'}
by=collections.defaultdict(list); seen=set()
for f in glob.glob(E+'*.jsonl'):
    with open(f,errors='replace') as h:
        for l in h:
            if '"Phase"' not in l: continue
            try: r=json.loads(l)
            except Exception: continue
            if r.get('step') not in KEEP or not r.get('t1') or not lo<=str(r.get('t0',''))<hi or r.get('scratch'): continue
            k=(r['step'],r['t0'],r['t1'],r.get('clone'),str(r.get('crates')),r.get('name'))
            if k in seen: continue
            seen.add(k)
            by[r.get('clone')].append((P(r['t0']),P(r['t1']),r['step'],r.get('code'),r.get('compiled'),r.get('make',''),bool(r.get('nested')),str(r.get('crates')),r.get('wide','')))
jobs=[]; nested=0; tied=0; allw=0
for cl,l in by.items():
    l.sort(key=lambda r:(r[0],r[1])); W=[r for r in l if r[2]=='slot-wait']; S=[r for r in l if r[2]=='slot-small']; allw+=sum(w[1]-w[0] for w in W)
    for a,b,s,code,n,mk,nest,cr,wide in l:
        if s in('slot-wait','slot-tell','slot-small'): continue
        if nest: nested+=1; continue
        if s=='tool-build': near=[w for w in W if abs(w[1]-a)<1.5]; start=a; arr=a-sum(w[1]-w[0] for w in near)
        else: near=[w for w in W if w[0]>=a-.5 and w[1]<=b+.5]; arr=a; start=a+sum(w[1]-w[0] for w in near)
        ww=sum(w[1]-w[0] for w in near); tied+=ww; d=max(b-a-(0 if s=='tool-build' else ww),.05)
        lane=s=='lint' or s in('build','check') and any(a-5<=x[0]<=b+.5 and x[7]==cr for x in S)
        crit=mk in('check-tier','land') or (cl or '').endswith(('/land','/check'))
        if n==0 and s in('build','check'): continue
        jobs.append([arr,d,'crit' if crit else 'lane' if lane else 'wide',s,n,ww,start,(cl or '').split('/')[-1]])
jobs.sort(key=lambda j:j[0]); samples=[]
for f in ('mem-samples.1.jsonl','mem-samples.jsonl'):
    with open(E+'samples/'+f) as h:
        for l in h:
            if not lo<=l[8:28]<hi: continue
            try: r=json.loads(l)
            except Exception: continue
            m=r.get('mem_use') or {}
            samples.append([P(r['utc']),r['rustc'],r['anon']/2**30,(m.get('used') or 0)/2**30,r['load1'],r['cpu_some_us'],r['mem_full_us'],r['top'],r['top_rss']/2**30,(r.get('top_args') or '')[:160],r.get('oom_kill')])
samples.sort(key=lambda s:s[0])
with open(out,'w') as o: json.dump({'jobs':jobs,'samples':samples},o)
print('jobs',len(jobs),'nested left out',nested,'wait min: all lines %.0f, tied to a job %.0f'%(allw/60,tied/60),'samples',len(samples))
c=collections.defaultdict(lambda:[0,0,0])
for j in jobs: x=c[j[2],j[3]]; x[0]+=1; x[1]+=j[1]/60; x[2]+=j[5]/60
for k,v in sorted(c.items()): print(k,'n %d, service %.0f min, waited %.0f min'%tuple(v))
