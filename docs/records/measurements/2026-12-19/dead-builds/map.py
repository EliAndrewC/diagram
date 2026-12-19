import os,re,json,sys,time,glob
C=os.path.expanduser('~/.cache/l7r-cargo-target')
t0=time.time()
def b36(s):
    n=0
    for ch in s: n=n*36+int(ch,36)
    return n
def lock(tree):
    p=f'/diagram/.worktrees/{tree}/rust/Cargo.lock'
    if not os.path.exists(p): return None
    d={}
    for b in open(p).read().split('[[package]]')[1:]:
        n=re.search(r'name = "(.*?)"',b).group(1); m=re.search(r'dependencies = \[(.*?)\]',b,re.S)
        ds={re.split(' ',x)[0].replace('-','_') for x in re.findall(r'"(.*?)"',m.group(1))} if m else set()
        d.setdefault(n,set()).update(ds)
    return d
def size(p):
    s=0
    for r,_,fs in os.walk(p):
        for f in fs:
            try: s+=os.lstat(os.path.join(r,f)).st_blocks*512
            except OSError: pass
    return s
tot=dict(units=0,dead=0,deadGB=0,inc=0,mapped_live=0,mapped_dead=0,unmapped=0,incGB=0,inc_deadGB=0,inc_unGB=0,inc_goneGB=0)
for tree in sys.argv[1:]:
    L=lock(tree)
    for fp in glob.glob(f'{C}/{tree}/*/.fingerprint')+glob.glob(f'{C}/{tree}/*/*/*/.fingerprint'):
        P=os.path.dirname(fp); t1=time.time(); U={}; byfp={}
        for u in os.listdir(fp):
            pkg,h=u.rsplit('-',1); deps=[]; kinds=[]
            for f in os.listdir(f'{fp}/{u}'):
                if f.endswith('.json'):
                    try: deps+= [(x[1],x[3]) for x in json.load(open(f'{fp}/{u}/{f}')).get('deps',[])]; kinds.append(f[:-5])
                    except Exception: pass
                    try: byfp[int.from_bytes(bytes.fromhex(open(f'{fp}/{u}/{f[:-5]}').read()),'little')]=u
                    except Exception: pass
            U[u]=(pkg,h,deps,kinds)
        own=lambda p:{p.replace('-','_'),'build_script_build','build_script_main'}
        dead=set()
        if L:
            for u,(pkg,h,deps,k) in U.items():
                if not pkg.startswith('l7r'): continue
                if pkg not in L or any(n not in L[pkg] and n not in own(pkg) and n.startswith('l7r') for n,_ in deps): dead.add(u)
            ch=True
            while ch:
                ch=False
                for u,(pkg,h,deps,k) in U.items():
                    if u not in dead and any(byfp.get(f) in dead for _,f in deps): dead.add(u); ch=True
        bh={U[u][1]:u for u in U}
        ds={}
        for f in os.scandir(f'{P}/deps'):
            m=re.search(r'-([0-9a-f]{16})(\.|$)',f.name)
            if m: ds.setdefault(m.group(1),[]).append((f.name,f.stat().st_blocks*512))
        dg=sum(s for u in dead for _,s in ds.get(U[u][1],[]))/1e9
        orphan=sum(s for h,l in ds.items() if h not in bh for _,s in l)/1e9
        # incremental: ids by crate
        inc={}
        ip=f'{P}/incremental'
        if os.path.isdir(ip):
            for d in os.listdir(ip):
                c,i=d.rsplit('-',1); inc.setdefault(c,{})[b36(i).to_bytes(8,'little')]=d
        owner={}
        cgu={}
        for c,ids in inc.items():
            for d in ids.values():
                for s in os.scandir(f'{ip}/{d}'):
                    if s.is_dir():
                        o=[x for x in os.listdir(s.path) if x.endswith('.o')][:1]
                        if o: cgu.setdefault(c,[]).append((o[0][:-2].encode(),d))
        for h,l in ds.items():
            for n,_ in l:
                base=n.split('-'+h)[0]; c=base[3:] if n.endswith(('.rmeta','.rlib')) else base
                if c not in inc: continue
                if n.endswith('.rmeta'):
                    b=open(f'{P}/deps/{n}','rb').read()
                    for k,d in inc[c].items():
                        if k in b: owner.setdefault(d,set()).add(h)
                elif '.' not in n and c in cgu:
                    b=open(f'{P}/deps/{n}','rb').read()
                    for k,d in cgu[c]:
                        if k in b: owner.setdefault(d,set()).add(h)
        r=dict(units=len(U),dead=len(dead),deadGB=dg,orphanGB=orphan,inc=0,live=0,deadinc=0,un=0,incGB=0,inc_deadGB=0,inc_unGB=0)
        for c,ids in inc.items():
            for d in ids.values():
                s=size(f'{ip}/{d}')/1e9; r['inc']+=1; r['incGB']+=s
                o=owner.get(d)
                if not o: r['un']+=1; r['inc_unGB']+=s
                elif all(bh.get(h) in dead for h in o): r['deadinc']+=1; r['inc_deadGB']+=s
                else: r['live']+=1
        multi=sum(len(v)>1 for v in owner.values())
        print(P[len(C)+1:],{k:(round(v,1) if isinstance(v,float) else v) for k,v in r.items()},'owners>1',multi,f'{time.time()-t1:.0f}s',flush=True)
