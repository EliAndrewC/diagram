# The pick of changed/callers.rs, and the same followed through unchanged functions: python3 -I further.py <rows>, a row being `<name> <base> <snapshot>`.
import re,sys,os,collections,functools,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from callers import tree,g,IMPL,ITEM
TOK=re.compile(r'\w+|::|[.;(]')
STR=re.compile(r'//[^\n]*|"(?:[^"\\]|\\.)*"',re.S)
def clean(t): return STR.sub(lambda m:'""'+'\n'*m[0].count('\n'),t)
def is_test(f): return any(s in('tests','testkit') for s in re.split(r'[/.]',f.split('/src/',1)[1])) if '/src/' in f else True
def is_tests(f): return any(s=='tests' for s in re.split(r'[/.]',f.split('/src/',1)[1])) if '/src/' in f else True
@functools.lru_cache(None)
def items(t,private):
    ls=clean(t).split('\n'); out={}; typ=None; i=0
    while i<len(ls):
        l=ls[i]
        if l.startswith('impl'):
            m=IMPL.match(l); typ=m[1].split('::')[-1] if m else None
        elif l.startswith('}'): typ=None
        m=ITEM.match(l)
        pub=bool(m) and (m[2] or '').strip()=='pub'
        if not m or not(pub or private): i+=1; continue
        ind=m[1]; j=i
        if not re.search(r';\s*$',l) and not (l.count('{')==l.count('}')>0):
            while j+1<len(ls) and not (ls[j].startswith(ind+'}') or (j>i and ls[j].rstrip().endswith(';') and len(ls[j])-len(ls[j].lstrip())==len(ind))): j+=1
        text=' '.join(' '.join(ls[i:j+1]).split())
        k=text.find('{') if m[3]=='fn' else -1
        out[(m[4],typ if ind else None)]=(pub,m[3],text[:k] if k>0 else text,text[k:] if k>0 else '')
        i=j+1
    return out
def module(f):
    w=[x for x in f.split('/src/')[1][:-3].split('/') if x not in('lib','main','mod')]
    return w[-1] if w else None
@functools.lru_cache(None)
def toks(t): return TOK.findall(clean(t))
@functools.lru_cache(None)
def uses(t):
    # name -> the words of the `use` that brings it in
    out=collections.defaultdict(set)
    for m in re.finditer(r'\buse\s([^;]*);',clean(t)):
        w=set(re.findall(r'\w+',m[1]))
        for x in w: out[x]|=w
    return out
@functools.lru_cache(None)
def names_in(text): # (before word through ::, token, method?)
    tk=TOK.findall(text); s=set()
    for i,t in enumerate(tk):
        if not t[0].isalnum() and t[0]!='_': continue
        b=tk[i-1] if i else ''; 
        if b=='::': s.add((t,tk[i-2] if i>1 else ''))
        elif b=='.': s.add((t,'.(' if tk[i+1:i+2]==['('] else '.'))
        else: s.add((t,''))
    return s
class World:
    def __init__(s,snap):
        s.T=tree(snap); T=s.T
        s.crates={n[:-len('/Cargo.toml')]:t for n,t in T.items() if n.endswith('/Cargo.toml') and n!='rust/Cargo.toml'}
        s.direct={c:{os.path.normpath(c+'/'+p) for p in re.findall(r'path\s*=\s*"([^"]+)"',t)}&set(s.crates) for c,t in s.crates.items()}
        s.pk={c:re.search(r'name\s*=\s*"([^"]+)"',t)[1].replace('-','_') for c,t in s.crates.items()}
        s.src=collections.defaultdict(list)
        for n,t in T.items():
            if n.endswith('.rs') and '/src/' in n:
                o=s.owner(n)
                if o: s.src[o].append((n,t))
    def owner(s,p):
        o=[c for c in s.crates if p.startswith(c+'/')]; return max(o,key=len) if o else None
    @functools.lru_cache(None)
    def ups(s,c):
        o=set();q=[c]
        while q:
            for d in s.direct[q.pop()]:
                if d not in o: o.add(d);q.append(d)
        return o
def hits(text,file_text,f,crate,targets,W):
    # targets: name -> list of (crate, module, type, sigmoved, file)
    for (t,b) in names_in(text):
        for (c,mod,typ,sig,tf) in targets.get(t,()):
            same=c==crate
            if not same and c not in W.ups(crate): continue
            by={W.pk[c],mod,typ}-{None}
            if same: by|={'super','crate','self'}|({'Self'} if tf==f else set())
            if b in by: return (t,typ)
            if b=='' and (by&uses(file_text).get(t,set())): return (t,typ)
            if b=='' and same and tf==f and typ is None: return (t,typ)
            if b=='.(' and typ and sig and re.search(r'\b'+typ+r'\b',file_text): return (t,typ)
            if b=='.(' and typ and same and tf==f: return (t,typ)
    return None
def pick(base,snap,steps,private,only_from=None):
    W=World(snap); B=tree(base)
    d=[f for f in g('diff','--name-only','--no-renames',base,snap,'--','rust').decode().split('\n') if f.endswith('.rs') and '/src/' in f]
    files=set(g('diff','--name-only','--no-renames',base,snap).decode().split('\n'))
    own={W.owner(f) for f in files if f.endswith('.rs')}-{None}
    T=collections.defaultdict(list)
    for f in d:
        if is_tests(f) or f not in B: continue
        new=items(W.T.get(f,''),private)
        for (n,ty),v in items(B[f],private).items():
            w=new.get((n,ty))
            if w and w[2:]==v[2:]: continue
            T[n].append((W.owner(f) or '',module(f),ty,w is None or w[2]!=v[2],f))
    res=[]
    def namers(T):
        h={}
        for c in W.crates:
            if c in own: continue
            for f,t in W.src[c]:
                x=hits(clean(t),t,f,c,T,W)
                if x: h[c]=x; break
        return h
    res.append(namers(T)); seen={(n,)+x for n,v in T.items() for x in v}
    cur=T
    for _ in range(steps):
        nxt=collections.defaultdict(list)
        for c in W.crates:
            for f,t in W.src[c]:
                if is_tests(f): continue
                for (n,ty),v in items(t,private).items():
                    if v[1]!='fn': continue
                    e=(c,module(f),ty,False,f)
                    if (n,)+e in seen: continue
                    if hits(v[2]+v[3],t,f,c,cur,W): nxt[n].append(e); seen.add((n,)+e)
        h=namers(nxt); merged=dict(res[-1]); merged.update({k:v for k,v in h.items() if k not in merged}); res.append(merged); cur=nxt
    return own,res,len(W.crates)
if __name__=='__main__':
    for row in open(sys.argv[1]):
        r=row.split()
        for private,steps in ((False,1),(True,2)):
            t0=time.time(); own,res,n=pick(r[1],r[2],steps,private)
            print(r[0],'private' if private else 'public','crates',n,'own',len(own),'steps',[len(x) for x in res],'s',round(time.time()-t0,1),flush=True)
            if len(sys.argv)>2:
                for i,x in enumerate(res): print('   ',i,sorted(k.replace('rust/','') for k in x if i==0 or k not in res[i-1]))
