# How many crates a repair's run would test: python3 -I dependents.py <rows>, a row being `<name> <base> <snapshot>`.
import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from further import *
for row in open(sys.argv[1]):
    n,base,snap=row.split()[:3]
    W=World(snap);B=tree(base)
    files=[f for f in g('diff','--name-only','--no-renames',base,snap).decode().split('\n') if f.endswith('.rs')]
    own={W.owner(f) for f in files}-{None}
    alt={W.owner(f) for f in files if f in B and '/src/' in f and not is_tests(f) and any(items(W.T.get(f,''),False).get(k,(0,)*4)[2:]!=v[2:] for k,v in items(B[f],False).items())}
    dep=[c for c in W.crates if c not in own and W.ups(c)&alt]
    print(n,'own',len(own),'altered',len(alt),'built on them',len(dep),'of',len(W.crates),[c for c in('rust/gate/crates/land_carry','rust/gate/crates/measure_where','rust/gate/programs/rest','rust/guard/shared/set_down') if c in dep or c in own],flush=True)
