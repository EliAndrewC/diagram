# each library's feature sets over every crate of the tree as the root, from cargo's unit graph (no compile)
import json,subprocess,sys,os,collections
from concurrent.futures import ThreadPoolExecutor
words=sys.argv[1].split(); env=dict(os.environ,RUSTC_BOOTSTRAP='1')
ms=[m for m in subprocess.run(['git','ls-files','rust/**/Cargo.toml','rust/*/Cargo.toml'],capture_output=True,text=True).stdout.split() if '[package]' in open(m).read()]
def units(m):
    o=subprocess.run(['cargo',*words,'--manifest-path',m,'-Z','unstable-options','--unit-graph'],capture_output=True,text=True,env=env)
    return m,(json.loads(o.stdout)['units'] if o.returncode==0 else o.stderr[-300:])
by=collections.defaultdict(lambda: collections.defaultdict(list))
with ThreadPoolExecutor(4) as ex:
    for m,g in ex.map(units,sorted(set(ms))):
        if isinstance(g,str): print('FAILED',m,g); continue
        for u in g:
            if u['mode'] in('build','check') and 'lib' in u['target']['kind'] and u['target']['kind']!=['custom-build']:
                r=m[5:-11]
                l=by[u['pkg_id'].replace('registry+https://github.com/rust-lang/','').split(os.getcwd()+'/')[-1]][','.join(u['features'])+('|host' if u['platform'] is None and False else '')]
                if r not in l: l.append(r)
for p,s in sorted(by.items()):
    if len(s)>1:
        print(p)
        for f,r in sorted(s.items(),key=lambda x:-len(x[1])): print('   [%s] %d roots: %s'%(f,len(r),' '.join(r[:60] if len(r)<30 else r[:6]+['...'])))
