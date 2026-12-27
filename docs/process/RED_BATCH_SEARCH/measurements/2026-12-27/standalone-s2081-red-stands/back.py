# Past searches of promotion replayed: would "every red crate of a red run of this search is at the inputs it failed on" have answered the prefix, and what did its run say?
# Run in a checkout: python3 back.py <common .git dir> <since>. Reads only.
import json,subprocess,tomllib,sys,re,collections,os
G,SINCE=sys.argv[1:3]
WS=('rust/Cargo.toml','rust/Cargo.lock','.cargo/config.toml','rust-toolchain.toml')
def git(*a):
    r=subprocess.run(['git',*a],capture_output=True,text=True); return r.stdout if r.returncode==0 else None
nz=lambda s:s.replace('-','_'); memo={}
def crates(sha):
    if sha in memo: return memo[sha]
    out={}
    for p in (git('ls-tree','-r','--name-only',sha,'rust') or '').split():
        if not p.endswith('/Cargo.toml'): continue
        blob=git('show',f'{sha}:{p}')
        try:t=tomllib.loads(blob)
        except Exception: continue
        if 'package' in t: out[p[:-11]]=(nz(t['package']['name']),{nz(v.get('package',k) if isinstance(v,dict) else k) for s in('dependencies','dev-dependencies','build-dependencies') for k,v in t.get(s,{}).items()},t['package'].get('metadata',{}).get('l7r',{}).get('reads') or [])
    memo[sha]=out; return out
def moved(a,b): return (git('diff','--no-renames','--name-only',a,b) or '').split()
def added(r): return set(r.get('reverted') or [])|set(r.get('repaired') or [])|set(r.get('cured') or [])
def files(a,b,ra,rb):
    # what a commit picked onto one side alone brings is moved too
    out=set(moved(a,b))
    for c in ra^rb: out|=set(moved(c+'^',c))
    return list(out)
def reads(sha,c,files):
    cs=crates(sha)
    if c not in cs: return True
    by={v[0]:d for d,v in cs.items()}; mine={c}; todo=[c]
    while todo:
        for n in cs[todo.pop()][1]:
            d=by.get(n)
            if d and d not in mine: mine.add(d); todo.append(d)
    own=lambda p:max((d for d in cs if p.startswith(d+'/')),key=len,default=None)
    rd=cs[c][2]
    return any(own(p) in mine and not p.endswith('.md') or p in WS or any(not p.startswith('specs/') and (q=='.' or p.startswith(q)) for q in rd) for p in files)
def failing(path):
    try:t=open(path,errors='replace').read()
    except OSError: return None
    return {json.loads(l.split('AGAIN ',1)[1])['crate']:set(json.loads(l.split('AGAIN ',1)[1])['failed']) for l in t.splitlines() if 'AGAIN {' in l and json.loads(l.split('AGAIN ',1)[1])['failed']}
by=collections.OrderedDict()
for l in open(G+'/l7r-lane/lane.jsonl',errors='replace'):
    if '"event":"run"' not in l or '"tier":"check"' not in l: continue
    r=json.loads(l)
    if r['utc']>=SINCE: by.setdefault(r['id'],[]).append(r)
n=collections.Counter(); mins=collections.Counter(); searches=0
for i,rs in by.items():
    whole=[r for r in rs if not r.get('prefix')]; pre=[r for r in rs if r.get('prefix') and r.get('checks')]
    if not whole or not pre or 'rust-changed' not in whole[0]['red']: continue
    w=failing(whole[0]['attempt'])
    if not w: n['no test cases in the snapshot',len(pre)]+=0; continue
    searches+=1; known=[(whole[0]['snapshot'],w,set())]
    for r in pre:
        slow=[c for c in r['checks'] if c['target']=='rust-changed']
        by_rule=any(k and all(not reads(r['prefix'],c,files(sha,r['prefix'],ex,added(r))) for c in k) for sha,k,ex in known)
        real='red' if 'rust-changed' in r['red'] and not r.get('another') else 'another' if r.get('another') else 'green'
        n[by_rule,real]+=1; mins[by_rule,real]+=r['minutes']
        if by_rule: print(i,'k',r['k'],real,r['minutes'],sorted(w), sorted(failing(r['attempt']) or []))
        if real=='red':
            f=failing(r['attempt'])
            if f: known.append((r['prefix'],f,added(r)))
print('searches',searches)
for k in n: print(k,n[k],round(mins[k],1))
