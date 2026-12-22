import os,json,collections,re,glob
exec(open('/tmp/501-t58-w/list.py').read().split("c=collections")[0])
rows=[r for r in json.load(open('rows.json')) if r['tr'] and r['utc']>='2026-12-14' and not r['type'].startswith('fixup')]
P=collections.defaultdict(list)
for p in glob.glob(C+'/l7r-events/*.jsonl'):
    for v in rd(p):
        if v.get('ev')=='Phase' and v.get('step')=='tool-build' and v.get('t0','')>='2026-12-14': P[v.get('clone')].append(v)
det=[];tot=collections.Counter();n=collections.Counter()
for r in rows:
    b=[v for v in R[r['r']] if v['event']=='brief'];tree=b[-1]['tree'];t0=T(b[0]['utc']);t1=t0+r['min']*60
    ed=t1
    for p in r['files']:
        if not os.path.exists(p): continue
        for v in rd(p):
            c=(v.get('message') or {}).get('content')
            if v.get('type')!='assistant' or not isinstance(c,list): continue
            for x in c:
                if x.get('type')=='tool_use':
                    i=x['input']; s=json.dumps(i)
                    if (x['name'] in('Edit','Write') and '/rust/' in i.get('file_path','')) or (x['name']=='Bash' and re.search(r"(sed -i|open\([^)]*'w'|> *rust/|carry|ONTO_STAGING|revert)",s) and 'rust' in s): ed=min(ed,T(v['timestamp']))
    for v in P[tree]:
        a,z=T(v['t0']),T(v['t1'])
        if z>t0 and a<t1:
            k=('tip' if a<ed else 'after an edit',v.get('name')); m=(min(z,t1)-max(a,t0))/60
            if r['utc']>='2026-12-20T12:16': tot['after store',k[0]]+=m;n['after store',k[0]]+=1; det.append((r['r'],k,round(m,1)))
            for w in('since 12-14',)+(('since 12-20',) if r['utc']>='2026-12-20' else ()): tot[w,k[0]]+=m;n[w,k[0]]+=1;tot[w,k]+=m;n[w,k]+=1
for k,v in sorted(tot.items(),key=str): print(k,n[k],round(v))
print([x for x in det if x[1][0]=='tip'])
