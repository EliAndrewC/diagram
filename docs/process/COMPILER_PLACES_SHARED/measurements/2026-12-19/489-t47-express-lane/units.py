# the units `cargo <words>` would build for each crate, from cargo's unit graph (no compile): which workspace units two crates' builds do not share
import json,subprocess,sys,os
words=sys.argv[1].split(); crates=sys.argv[2:]
env=dict(os.environ,RUSTC_BOOTSTRAP='1')
def units(c):
    o=subprocess.run(['cargo',*words,'--manifest-path',f'rust/{c}/Cargo.toml','-Z','unstable-options','--unit-graph'],capture_output=True,text=True,env=env)
    if o.returncode: sys.exit(o.stderr[-800:])
    g=json.loads(o.stdout)['units']; memo={}
    def key(i):
        if i in memo: return memo[i]
        u=g[i]; memo[i]=None
        k=(u['pkg_id'].split('/')[-1],u['target']['name'],'/'.join(u['target']['kind']),u['mode'],tuple(u['features']),json.dumps(u['profile'],sort_keys=True),u['platform'],tuple(sorted(str(hash(key(d['index']))) for d in u['dependencies'])))
        memo[i]=k; return k
    return {key(i) for i in range(len(g))}
a=units(crates[0])
for c in crates[1:]:
    b=units(c); new=b-a
    print(f'{crates[0]} -> {c}: {len(new)} units not shared')
    own=lambda s:{(k[0],k[1],k[2],k[3]):k for k in s}
    A=own(a)
    for k in sorted(new,key=str):
        o=A.get(k[:4])
        why='no such unit' if o is None else ' '.join(n for n,x,y in (('features',o[4],k[4]),('profile',o[5],k[5]),('deps',o[7],k[7])) if x!=y)
        print('  ',k[0][:50],k[2],k[3],why, (set(k[4])^set(o[4])) if o and o[4]!=k[4] else '')
