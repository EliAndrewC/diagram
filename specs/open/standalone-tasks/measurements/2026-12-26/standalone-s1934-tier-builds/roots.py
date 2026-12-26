import json,collections,re
from datetime import datetime
p=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
R=[json.loads(l) for l in open('/tmp/standalone-s1934-tier.jsonl')]
S=min(d['t0'] for d in R if d.get('units'))
B=[d for d in R if d['step']=='build' and d.get('units')]
def grp(w):
    w=w or 'none'
    return 'nothing kept' if w.startswith('none') else 'below moved' if w.startswith(('dep','Unit')) else 'own file' if w.startswith(('file','gone')) else 'other:'+w[:20]
g=collections.Counter();n=collections.Counter();asked=collections.Counter()
for d in B:
    a={c.split('/')[-1] for c in d['crates']}
    for x in d['units']:
        k=(grp(x.get('why')),'opt2' if '2' in str(x.get('profile')) else 'opt0','test' if x['kind'].startswith('test') else 'lib/bin', 'own' if x['crate'].startswith('l7r') else '3rd');g[k]+=x['secs']/60;n[k]+=1
for k,v in g.most_common(16):print(k,n[k],round(v,1))
# wall by root file crate of each build
r=collections.Counter();rn=collections.Counter()
for d in B:
    w=(p(d['t1'])-p(d['t0']))/60;own=d['units']
    f=sorted({x['crate'] for x in own if grp(x.get('why'))=='own file'});nk=sum(x['secs'] for x in own if grp(x.get('why'))=='nothing kept');t=sum(x['secs'] for x in own)
    k='mostly nothing kept' if t and nk/t>.5 else 'l7r_text' if 'l7r_text' in f else 'l7r_lane/shared' if any(z in f for z in('l7r_lane','l7r_paths','l7r_records','l7r_base','l7r_os','l7r_queue','l7r_event_log','l7r_lane_facts','l7r_held_git','l7r_tree_walk')) else 'gate core' if 'l7r_gate_core' in f else 'other own' if f else 'none'
    r[k]+=w;rn[k]+=1
print([(k,rn[k],round(v)) for k,v in r.most_common()])
for d in sorted(B,key=lambda d:p(d['t0'])-p(d['t1']))[:14]:
    own=d['units'];c=collections.Counter(grp(x.get('why')) for x in own)
    print(d['t0'][5:16],round(p(d['t1'])-p(d['t0'])),'s units',len(own),'cpu-ish',round(sum(x['secs'] for x in own)),'asked',len(d['crates']),'compiled',d.get('compiled'),dict(c),sorted({re.sub('.*/rust/','',x['why'][5:]) for x in own if (x.get('why')or'').startswith(('file','gone'))})[:4])
tc=collections.Counter()
for d in B:
    if sum(1 for x in d['units'] if x['crate']=='l7r_text'):tc[1]+=1
print('builds that compiled l7r_text',tc[1],'of',len(B))
