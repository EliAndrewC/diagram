import json,glob,datetime as d,sys,statistics as st
# mean seconds of the `test` lines whose one crate is lane or pace, whole runs apart from filtered ones: after.py <from UTC> <to UTC>
P=lambda t:d.datetime.fromisoformat(t.replace('Z','+00:00')); r={}
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"test"' not in l: continue
        try: v=json.loads(l)
        except Exception: continue
        c=v.get('crates') or []; t=v.get('t0','')
        if len(c)==1 and sys.argv[1]<=t<sys.argv[2] and v.get('code')==0 and c[0].rsplit('/',1)[-1] in('lane','pace','lane_flow') and not str(v.get('clone','')).endswith('/b7'):
            r.setdefault((c[0].rsplit('/',1)[-1],v.get('make'),'part' if v.get('only') else 'whole'),[]).append((P(v['t1'])-P(t)).total_seconds())
for k,x in sorted(r.items(),key=str): print(*k,'runs',len(x),'min',round(sum(x)/60,1),'mean',round(sum(x)/len(x),1),'median',round(st.median(x),1))
