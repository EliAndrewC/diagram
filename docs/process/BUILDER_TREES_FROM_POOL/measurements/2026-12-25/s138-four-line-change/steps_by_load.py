# steps_by_load.py <tsv>: each step's seconds by the machine's load; the tsv is utc and load1 of l7r-events/samples/mem-samples*.jsonl, by time
import json,glob,bisect,sys,statistics as S
from datetime import datetime as D
ts=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
L=[]
for l in open(sys.argv[1]):
    a=l.split('\t')
    try:L.append((ts(a[0]),float(a[1])))
    except Exception:pass
L.sort();T=[x[0] for x in L]
def load(a,b):
    i=bisect.bisect_left(T,a-15);j=bisect.bisect_right(T,b+15)
    v=[x[1] for x in L[i:j]]
    return S.mean(v) if v else None
band=lambda x:'<10' if x<10 else '10-25' if x<25 else '25-50' if x<50 else '50+'
R={}
def add(k,a,b,d):
    x=load(a,b)
    if x is not None:R.setdefault(k,{}).setdefault(band(x),[]).append(d)
runs={}
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"2026-12-1' not in l and '"2026-12-2' not in l: continue
        try:e=json.loads(l)
        except Exception:continue
        if e.get('ev')=='Phase':
            try:a,b=ts(e['t0']),ts(e['t1'])
            except Exception:continue
            s=e.get('step');m=e.get('make')
            if e.get('code') not in(0,None) and s!='slot-tell':continue
            if s=='build' and m in('builder-checks','rust-test'):
                c=e.get('compiled') or 0;n=len(e.get('crates') or [])
                w='compile 0' if c==0 else 'compile 1' if c==1 else 'compile 2-5' if c<6 else 'compile 6-19' if c<20 else 'compile 20-26' if c<27 else 'compile 27+'
                if n==1:add('one crate asked, '+w,a,b,b-a)
                if n==1 and e['crates'][0].endswith('gate/crates/checks') and c in(1,):add('gate checks crate, compile 1',a,b,b-a)
            if s=='tool-build':add('tool-build',a,b,b-a)
            if s=='slot-wait':add('slot-wait',a,b,b-a)
            if s=='check:process-idents' and m=='builder-checks':add('process-idents in builder-checks',a,b,b-a)
            if s=='reach-pick':add('reach-pick',a,b,b-a)
            if s=='end' and m=='builder-done':add('hand-in end',a,b,b-a)
            if m=='builder-checks' and e.get('run'):
                r=runs.setdefault((e.get('clone'),e['run']),{})
                if s=='base':r['a']=min(r.get('a',a),a)
                if s=='slot-tell':r['t']=min(r.get('t',a),a)
        elif e.get('ev')=='PostToolUse' and e.get('makes') and e.get('ms'):
            m=e['makes'];b=ts(e['t'])
            if set(m)<={'decide','plan-delta'}:add('decide+plan-delta call' if len(set(m))==2 else 'one of decide, plan-delta',b-e['ms']/1e3,b,e['ms']/1e3)
            if m==['builder-done']:add('builder-done call',b-e['ms']/1e3,b,e['ms']/1e3)
for r in runs.values():
    if 'a' in r and 't' in r:add('builder-checks, start to compile asked',r['a'],r['t'],r['t']-r['a'])
for k in sorted(R):
    print(k,*('%s: n=%d med=%.1f p90=%.1f min=%.1f'%(b,len(v),S.median(v),sorted(v)[int(.9*(len(v)-1))],min(v)) for b in('<10','10-25','25-50','50+') if (v:=R[k].get(b))),sep='\n   ')
