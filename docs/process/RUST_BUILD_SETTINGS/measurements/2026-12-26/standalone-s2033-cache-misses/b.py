import json,tomllib,glob,sys
W='/diagram/.worktrees/b5/rust'
nz=lambda s:s.replace('-','_')
deps={}
for f in glob.glob(W+'/**/Cargo.toml',recursive=True):
    t=tomllib.load(open(f,'rb'))
    if 'package' in t: deps[nz(t['package']['name'])]={nz(v.get('package',k) if isinstance(v,dict) else k) for k,v in t.get('dependencies',{}).items()}
rows=json.load(open('rows.json'))
runs={}
for r in rows: runs.setdefault((r['clone'],r.get('run',r['t0'])),[]).append(r)
hist={}  # (crate,unit,content)->[(t,tree,served)]
def lib(x): return x['kind'].startswith('lib') and x.get('made',True)
for r in rows:
    for x in r.get('units') or []:
        if lib(x): hist.setdefault((nz(x['crate']),str(x.get('unit')),x.get('content')),[]).append((r['t0'][11:19],r['clone'].split('/')[-1],r['step'],bool(x.get('served'))))
for (c,k),rs in sorted(runs.items(),key=lambda x:x[1][0]['t0']):
    sb=[r for r in rs if r['step']=='shared-build']
    if not sb or sum(s['misses'] for s in sb)<5 or rs[0]['t0'][11:]<'19:42': continue
    print('\n##',rs[0]['t0'][11:19],c.split('/')[-1],rs[0].get('task'),rs[0].get('make'),[(s['hits'],s['misses']) for s in sb])
    for r in rs:
        for x in r.get('units') or []:
            if not x.get('served'):
                n=nz(x['crate']); h=hist.get((n,str(x.get('unit')),x.get('content')),[])
                pr=[q for q in h if q[0]<r['t0'][11:19]]
                print('  ',r['step'][0],n,x['kind'].split('-l7r')[0][:14],str(x.get('unit'))[:5],x.get('content'),(x.get('why')or'')[-60:],'made' if x.get('made',True) else 'UNMADE','prior',[(q[0][:5],q[1],q[3]) for q in pr][-4:])
