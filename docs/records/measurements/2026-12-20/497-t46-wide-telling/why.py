# kept/alone.rs's telling replayed over a window's Phase lines, each tree's contents read from its reflog, as it was told and by 497 T46's rule
# (an outside crate's key a manifest line, kept by any build of the family): why.py <from> <to>. One hash a crate a commit is held, no file list.
import json,sys,os,re,glob,subprocess,collections
from datetime import datetime
LO,HI=sys.argv[1:3]; P=lambda x: datetime.fromisoformat(x.replace('Z','')+'+00:00').timestamp()
W='/diagram/.worktrees/'; 
import resource
HARD=resource.getrlimit(resource.RLIMIT_AS)[1]; resource.setrlimit(resource.RLIMIT_AS,(1200<<20,HARD))  # this process alone: git maps its packs
def git(t,*a):
    return subprocess.run(['git','-C',W+t,*a],capture_output=True,text=True,check=True,preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_AS,(HARD,HARD))).stdout
WS=('rust/Cargo.toml','rust/Cargo.lock','.cargo/config.toml','clippy.toml','rust/clippy.toml','rust-toolchain','rust-toolchain.toml')
rows=collections.defaultdict(list); KEEP=('step','code','compiled','crates','t0','a','b')
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    if os.path.getmtime(f)<P(LO)-86400: continue
    for l in open(f,errors='replace'):
        if '"Phase"' in l and '/.worktrees/b' in l:
            try: r=json.loads(l)
            except Exception: continue
            if LO<=str(r.get('t0',''))<HI and r.get('step') in('slot-tell','build','check','prewarm','slot-wait'):
                r['a'],r['b']=P(r['t0']),P(r['t1']); rows[r['clone'].split('/')[3]].append({k:r[k] for k in KEEP if k in r})
C={}; M={}
def manifest(t,h,d):
    if (h,d) not in M:
        on=dep=False; ent=set(); dev=set(); a=set(); b=set()
        for l in git(t,'cat-file','blob',h).splitlines():
            l=l.strip()
            if l.startswith('#') or not l: continue
            if l.startswith('['): dep='dependencies' in l; on='dev-dependencies' not in l; continue
            if not dep: continue
            for q in re.findall(r'path\s*=\s*"([^"]+)"',l): b.add(os.path.normpath(d+'/'+q)); on and a.add(os.path.normpath(d+'/'+q))
            e=re.sub(r'path\s*=\s*"[^"]*"\s*,?\s*','',l); dev.add(e); on and ent.add(e)
        M[h,d]=(a-{d},b-{d},ent,dev)
    return M[h,d]
def tree(t,c):
    if c not in C:
        ls=[(l.split('\t')[1],l.split()[2]) for l in git(t,'ls-tree','-r',c,'--','rust','.cargo','clippy.toml','rust-toolchain.toml').splitlines()]
        man={os.path.dirname(p):h for p,h in ls if p.endswith('/Cargo.toml') and p!='rust/Cargo.toml'}
        dirs=sorted(man,key=len,reverse=True); acc=collections.defaultdict(list)
        for p,h in ls:
            d=p
            while (d:=os.path.dirname(d)):
                if d in man: acc[d].append(p+h); break
        C[c]=(hash(tuple((p,h) for p,h in ls if p in WS)),{d:hash(tuple(v)) for d,v in acc.items()},man,{d:manifest(t,h,d) for d,h in man.items()})
    return C[c]
def clo(deps,d,dev):
    s=set(); q=list(deps[d][1 if dev else 0])
    while q:
        x=q.pop()
        if x in deps and x not in s: s.add(x); q+=deps[x][0]
    return s
agree=collections.Counter(); tot=collections.Counter(); wt=collections.Counter(); newm=collections.Counter(); neww=collections.Counter(); wrong=collections.defaultdict(list)
for t in sorted(rows):
    if not os.path.exists(W+t+'/.git'): print('left out, its tree gone:',t,len(rows[t]),'lines'); continue
    heads=sorted((int(re.search(r'\{(\d+)',l)[1]),-i,l.split()[0]) for i,l in enumerate(git(t,'reflog','--date=unix','--format=%H %gd','HEAD').splitlines()))
    heads=[(a,h) for k,(a,_,h) in enumerate(heads) if k+1==len(heads) or heads[k+1][0]>P(LO)]
    ev=sorted(rows[t],key=lambda r:r['a']); mt={}; mm={}; bt=0; cur=None; hi=0; own={}; unit={}; out={}; edited={}; lib={}; libs=set()
    for i,r in enumerate(ev):
        while hi<len(heads) and heads[hi][0]<=r['a']:
            w,h=heads[hi]; hi+=1; n=tree(t,h)
            if cur is not None:
                o=tree(t,cur)
                if o[0]!=n[0]: bt=w
                for d in n[1]:
                    if o[1].get(d)!=n[1][d]: mt[d]=w
                    if o[2].get(d)!=n[2][d]: mm[d]=w
            cur=h
        if cur is None or len(r.get('crates') or [])!=1 or r['step'] not in('build','check','prewarm'): continue
        base,cont,man,deps=tree(t,cur); d=r['crates'][0]
        if d not in man: continue
        step='check' if r['step']=='check' else 'test'; n=r.get('compiled'); fam=d.split('/')[1]
        tell=next((x for x in reversed(ev[:i+3]) if x['step']=='slot-tell' and x['crates']==[d] and abs(x['b']-r['a'])<3),None)
        sig=lambda x:(cont[x],edited.get(x,0)); tm=lambda x:max(mt.get(x,0),edited.get(x,0)); need=clo(deps,d,True)
        below={x:clo(deps,x,False)|{x} for x in need}; us={x:hash(tuple((y,sig(y)) for y in sorted(below[x]))) for x in need}
        bad=set()
        for x in need:
            k=unit.get((fam,x,step))
            if not k or k[0]!=base or k[1]!=us[x] or max([bt]+[tm(y) for y in below[x]])>=k[2]: bad.add(x)
        for x in list(bad):
            k=lib.get((fam,x,step))
            if k and k[0]==base and k[1]==us[x] and max([bt]+[tm(y) for y in below[x]])<k[2]: libs.add(x)
        late=bad-libs; libs=set()
        ls=deps[d][3]; miss={x for x in ls if not (o:=out.get((fam,x,step))) or o[0]!=base or bt>=o[1]}
        k=own.get((d,step))
        why='no record of its own' if not k else 'a workspace file moved' if k[0]!=base else 'its manifest moved' if k[1]!=man[d] else 'a file time' if max(bt,mm.get(d,0))>=k[2] else 'a dependency' if bad else None
        if tell is not None and r['step']!='prewarm':
            ww=sum(x['b']-x['a'] for x in ev if x['step']=='slot-wait' and x['a']>=r['a']-1 and x['b']<=r['b']+1)
            agree['told wide' if tell['code']==1 else 'told short','replay wide' if why else 'replay short']+=1
            if tell['code']==1 and n==1: key=(r['step'],why,'every dependency stands' if not bad else 'a dependency does not'); tot[key]+=1; wt[key]+=ww
            nk=(r['step'],'new rule short' if not late and not miss else 'new rule wide','logged %d'%tell['code'],'compiled '+(str(n) if n is None or n<2 else '2+')); newm[nk]+=1; neww[nk]+=ww
            if nk[1].endswith('short') and (n or 0)>1: wrong[nk].append((r['t0'][5:19],t,d,n,round(r['b']-r['a']-ww)))
            if nk[1].endswith('wide') and n==1 and tell['code']==1: wrong[nk].append((r['t0'][5:19],t,d,sorted(late)[:2],sorted(miss)[:2]))
        if r.get('code')==0:
            if step=='test' and n and why is None: edited[d]=r['a']-1
            own[d,step]=(base,man[d],r['a'])
            for x in bad: unit[fam,x,step]=(base,us[x],r['a'])
            mine=clo(deps,d,False)|{d}; lib[fam,d,step]=(base,hash(tuple((y,sig(y)) for y in sorted(mine))),r['a'])
            for x in ls.union(*[deps[y][2] for y in need]):
                o=out.get((fam,x,step))
                if not o or o[0]!=base or bt>=o[1]: out[fam,x,step]=(base,r['a'])
print(*sorted(agree.items()),sep='\n')
for k,n in sorted(tot.items(),key=lambda x:-wt[x[0]]): print(n,'%.0f min'%(wt[k]/60),k)
print('all',sum(tot.values()),'%.0f min'%(sum(wt.values())/60)); print('--- new rule')
for k,n in sorted(newm.items(),key=str): print(n,'%.0f min'%(neww[k]/60),k)
for k,v in wrong.items(): print(k,*v[:10],sep='\n   ')
