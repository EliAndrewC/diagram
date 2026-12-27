# The crates that the first again.py of S1749 (tool builds and checks in two histories) named "dep not in this run", by what the tree's other builds had compiled below them since.
# Run: python3 split.py <out.json of that again.py> <common .git dir> <checkout> <tools|others>. Reads only.
import json,glob,sys,os,tomllib,collections
O,G,TREE,WHO=sys.argv[1:5]  # WHO: tools | others
nz=lambda s:s.replace('-','_')
deps={}
for root,ds,fs in os.walk(TREE+'/rust'):
    ds[:]=[d for d in ds if d not in('target','.git')]
    if 'Cargo.toml' in fs:
        t=tomllib.load(open(root+'/Cargo.toml','rb'))
        if 'package' in t: deps[nz(t['package']['name'])]={nz(v.get('package',k) if isinstance(v,dict) else k) for s in('dependencies','build-dependencies') for k,v in t.get(s,{}).items()}
def under(n,s=None):
    s=set() if s is None else s
    for x in deps.get(n,()):
        if x in deps and x not in s: s.add(x); under(x,s)
    return s
rows={}
for f in glob.glob(G+'/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"units"' in l and '"Phase"' in l:
            try:r=json.loads(l)
            except ValueError:continue
            if isinstance(r.get('units'),list): rows[(r['clone'],r['t0'],r['t1'],r['step'],r.get('name'))]=r
by=collections.defaultdict(list)
for r in sorted(rows.values(),key=lambda r:r['t1']): by[r['clone']].append(r)
m_=collections.Counter(); n_=collections.Counter(); left=[]
for m,r,u,was,y,text in json.load(open(O)):
    if y!='dep not in this run' or (r['step']=='tool-build')==(WHO=='others'): continue
    n=nz(u['crate']); low=under(n); last={}; now={}; seen=False; red=False
    for q in by[r['clone']]:
        for x in q['units']:
            c=nz(x['crate'])
            if c not in low and c!=n: continue
            if q['t1']<=was[3] and x.get('content'): last[c]=x['content']
            elif was[3]<q['t1']<=r['t1'] and q['t0']!=r['t0']:
                if x.get('content'):
                    if x['content']!=last.get(c): seen=True
                    now[c]=x['content']
                    if x.get('secs') is not None: built=True
                elif q['code'] and (x.get('why') or '').startswith('file'): red=True
    bt=any(x.get('secs') is not None and nz(x['crate']) in low for q in by[r['clone']] if was[3]<q['t1']<=r['t1'] and q['t0']!=r['t0'] for x in q['units'])
    k=('other text now' if any(c in last and now[c]!=last[c] for c in now) else 'a text not seen before the first build' if any(c not in last for c in now) else 'other text between, now back' if seen else 'a red build began at a changed file' if red else 'built below at the same text' if bt else 'nothing built below')
    m_[k]+=m; n_[k]+=1
    if k!='other text now': left.append((round(m),r['clone'][-3:],r['t0'],r.get('name'),n,u['why'],was[3],k))
for k,v in m_.most_common(): print(f'{v/60:6.1f} {n_[k]:4} {k}')
for l in sorted(left,reverse=True)[:40]: print(l)
