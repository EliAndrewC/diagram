import json,glob,datetime as d,sys
r={}
P=lambda t:d.datetime.fromisoformat(t.replace('Z','+00:00'))
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"test"' not in l and '"step": "test"' not in l: continue
        if '2026-12-2' not in l: continue
        try: v=json.loads(l)
        except Exception: continue
        c=v.get('crates') or []
        if v.get('t0','')[:10]==sys.argv[1] and len(c)==1 and c[0].rsplit('/',1)[-1] in('lane','pace','lane_flow','land_hand_in','lane_batch','lane_snapshot','measure_time','land_filing'):
            r.setdefault((c[0].rsplit('/',1)[-1],v.get('make')),[]).append((P(v['t1'])-P(v['t0'])).total_seconds())
for k,x in sorted(r.items(), key=str): x.sort(); print(k,len(x),'min',round(sum(x)/60,1),'mean s',round(sum(x)/len(x),1),'median',x[len(x)//2])
