# Dead builds in one profile of the diagram cache: python3 diagram-dead-builds.py b7/debug  (read-only; ~20-60 s)
# In the container: DIAGRAM=/diagram. OUT=<dir> also writes <tree>_<profile>.txt: each dead unit and incremental dir with its
# bytes, and whether it is dead directly (what it lacks) or only built on a dead one.
# Needs LISTDIR/<tree>.tsv first: cd ~/l7r/diagram/.cargo-cache; find b7 -xdev -printf "%i\t%n\t%b\t%T@\t%y\t%p\n" > LISTDIR/b7.tsv (LISTDIR = listing/ beside this file, or $LISTDIR)
import os,re,json,sys,glob,collections as C, pip._vendor.tomli as tomli
R=os.environ.get('DIAGRAM','/home/eli/l7r/diagram').rstrip('/')+'/'; S=os.path.dirname(os.path.abspath(__file__)); tp=sys.argv[1]; tree=tp.split('/')[0]; P=R+'.cargo-cache/'+tp
inc=C.Counter(); dep=C.Counter(); 
for l in open(os.environ.get('LISTDIR',S+'/listing')+f'/{tree}.tsv',errors='replace'):
    i,n,b,m,y,p=l.rstrip('\n').split('\t',5)
    if not p.startswith(tp+'/') : continue
    q=p[len(tp)+1:].split('/'); b=int(b)*512
    if q[0]=='incremental' and len(q)>2: inc[q[1]]+=b
    elif q[0]=='deps' and len(q)==2 and y!='d':
        x=re.search(r'-([0-9a-f]{16})(\.|$)',q[1])
        if x: dep[x[1]]+=b
man={}
for m in glob.glob(f'{R}.worktrees/{tree}/rust/**/Cargo.toml',recursive=True):
    t=tomli.loads(open(m).read())
    if 'package' in t: man[t['package']['name']]=t
und=lambda s:s.replace('-','_')
U={}; byfp={}
for u in os.listdir(P+'/.fingerprint'):
    d=f'{P}/.fingerprint/{u}'
    for f in os.listdir(d):
        if f.endswith('.json'):
            try: j=json.load(open(d+'/'+f)); h=int.from_bytes(bytes.fromhex(open(d+'/'+f[:-5]).read()),'little')
            except Exception: continue
            U.setdefault(u,[]).append((f[:-5],j)); byfp[h]=u
def judge(new):
    dead=set()
    for u,ks in U.items():
        pkg=u.rsplit('-',1)[0]
        if not pkg.startswith('l7r'): continue
        if pkg not in man: dead.add(u); continue
        sec=lambda *a:{und(s.get('package',n) if 0 else n) for x in a for n in man[pkg].get(x,{})}
        need={und(n) for n,s in man[pkg].get('dependencies',{}).items() if not(isinstance(s,dict) and s.get('optional'))}
        alld=sec('dependencies','dev-dependencies','build-dependencies')|{und(pkg),'build_script_build','build_script_main'}
        for k,j in ks:
            if 'build-script' in k: continue
            names={x[1] for x in j['deps']}
            if any(n.startswith('l7r') for n in names-alld): dead.add(u)
            if new and need-names: dead.add(u)
    ch=True
    while ch:
        ch=False
        for u,ks in U.items():
            if u not in dead and any(byfp.get(x[3]) in dead for k,j in ks for x in j['deps']): dead.add(u); ch=True
    return dead
b36=lambda s:int(s,36)
old,new=judge(0),judge(1)
def incs(dead):
    H={u.rsplit('-',1)[1] for u in dead}; got=set()
    byc=C.defaultdict(list)
    for d in inc: c,i=d.rsplit('-',1); byc[c].append((b36(i).to_bytes(8,'little'),d))
    cgu={}
    for n in os.listdir(P+'/deps'):
        x=re.search(r'-([0-9a-f]{16})(\.|$)',n)
        if not x or x[1] not in H: continue
        base=n[:x.start()]
        if n.endswith('.rmeta'):
            c=base[3:]; b=open(f'{P}/deps/{n}','rb').read()
            got|={d for k,d in byc.get(c,[]) if k in b}
        elif '.' not in n and base in byc:
            if base not in cgu:
                cgu[base]=[]
                for _,d in byc[base]:
                    for s in os.scandir(f'{P}/incremental/{d}') if os.path.isdir(f'{P}/incremental/{d}') else []:
                        if s.is_dir():
                            o=[x for x in os.listdir(s.path) if x.endswith('.o')][:1]
                            if o: cgu[base].append((o[0][:-2].encode(),d))
            b=open(f'{P}/deps/{n}','rb').read()
            got|={d for k,d in cgu[base] if k in b}
    return got
io=incs(old); inn=incs(new); g=1e9
dg=lambda D:sum(dep[u.rsplit('-',1)[1]] for u in D)/g
print(json.dumps(dict(p=tp,units=len(U),old=len(old),new=len(new),old_deps=round(dg(old),2),new_deps=round(dg(new),2),inc=round(sum(inc.values())/g,2),old_inc=round(sum(inc[d] for d in io)/g,2),new_inc=round(sum(inc[d] for d in inn)/g,2),live_units=len(U)-len(new),ninc=len(inc),ninc_new=len(inn))),flush=True)
if os.environ.get('OUT'):
    def direct(u):
        pkg=u.rsplit('-',1)[0]
        if not pkg.startswith('l7r'): return 'built on a dead unit'
        if pkg not in man: return 'package gone'
        need={und(n) for n,s in man[pkg].get('dependencies',{}).items() if not(isinstance(s,dict) and s.get('optional'))}
        lack=set()
        for k,j in U[u]:
            if 'build-script' not in k: lack|=need-{x[1] for x in j['deps']}
        return 'lacks '+','.join(sorted(lack)) if lack else ('dependency removed' if u in old else 'built on a dead unit')
    with open(os.path.join(os.environ['OUT'],tp.replace('/','_')+'.txt'),'w') as f:
        for u in sorted(new): print('unit',u,dep[u.rsplit('-',1)[1]],direct(u),sep='\t',file=f)
        for d in sorted(inn): print('incremental',d,inc[d],sep='\t',file=f)
