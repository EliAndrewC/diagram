import re,subprocess,sys,collections,os
R='/diagram'
def g(*a,inp=None): return subprocess.run(['git','-C',R,*a],capture_output=True,input=inp).stdout
def tree(rev):
    names=[x for x in g('ls-tree','-r','--name-only',rev,'rust').decode().split('\n') if x.endswith('.rs') or x.endswith('Cargo.toml')]
    raw=g('cat-file','--batch',inp=''.join(f'{rev}:{n}\n' for n in names).encode()); out={};i=0
    for n in names:
        j=raw.index(b'\n',i); size=int(raw[i:j].split()[2]); out[n]=raw[j+1:j+1+size].decode('utf8','replace'); i=j+1+size+1
    return out
ITEM=re.compile(r'^(\s*)(pub(?:\([^)]*\))?\s+)?(?:const\s+|unsafe\s+|async\s+)*(fn|struct|enum|union|trait|type|const|static)\s+(\w+)')
def strip(l): return re.sub(r'//.*','',l)
def crate_of(p): return p.split('/src/')[0]
def blank(t):
    t=re.sub(r'//[^\n]*','',t)
    return t
IMPL=re.compile(r'^impl(?:<[^{]*?>)?\s+(?:[\w:<>\', ]+\s+for\s+)?([\w:]+)')
def items(t,f):
    # every public item outside test modules: name -> (kind,owner words,declaration,body)
    out={}
    ls=blank(t).split('\n')
    mod=[x for x in f.split('/src/')[1][:-3].split('/') if x not in('lib','main','mod')][-1:]
    typ=None
    i=0
    while i<len(ls):
        l=ls[i]
        if l.startswith('impl'):
            m=IMPL.match(l); typ=m[1].split('::')[-1] if m else None
        elif l.startswith('}'): typ=None
        m=ITEM.match(l)
        if not m or (m[2] or '').strip()!='pub': i+=1; continue
        ind=m[1]; j=i
        if not re.search(r';\s*$',l) and not (l.count('{')==l.count('}')>0):
            while j+1<len(ls) and not (ls[j].startswith(ind+'}') or (j>i and ls[j].rstrip().endswith(';') and len(ls[j])-len(ls[j].lstrip())==len(ind))): j+=1
        text=' '.join(' '.join(ls[i:j+1]).split())
        if m[3]=='fn':
            k=text.find('{'); decl,body=text[:k],text[k:]
        else: decl,body=text,''
        out[(m[4],typ if ind else None)]=(m[3],mod,decl,body)
        i=j+1 if m[3]!='trait' else i+1
    return out
def changed(base,snap,T,B):
    d=[f for f in g('diff','--name-only','--no-renames',base,snap,'--','rust').decode().split('\n') if f.endswith('.rs') and '/src/' in f and '/tests' not in f]
    old=collections.defaultdict(dict); new=collections.defaultdict(dict)
    for f in d:
        for S,O in ((B,old),(T,new)):
            if f in S:
                for k,v in items(S[f],f).items(): O[crate_of(f)][k]=v
    names=collections.defaultdict(dict)
    for c in old:
        for k,v in old[c].items():
            n=new[c].get(k)
            what='gone' if n is None else 'decl' if n[2]!=v[2] else 'body' if n[3]!=v[3] else None
            if what: names[c][k]=(what,v[0],v[1])
    return names
def run(dev,snap):
    base=g('merge-base',dev,snap).decode().strip()
    T=tree(snap);B=tree(base)
    crates={n[:-len('/Cargo.toml')]:t for n,t in T.items() if n.endswith('/Cargo.toml') and n!='rust/Cargo.toml'}
    direct={c:{os.path.normpath(c+'/'+p) for p in re.findall(r'path\s*=\s*"([^"]+)"',t)}&set(crates) for c,t in crates.items()}
    def ups(c):
        s=set();q=[c]
        while q:
            for d in direct[q.pop()]:
                if d not in s: s.add(d);q.append(d)
        return s
    pk={c:re.search(r'name\s*=\s*"([^"]+)"',t)[1].replace('-','_') for c,t in crates.items()}
    files=set(g('diff','--name-only','--no-renames',base,snap).decode().split('\n'))
    def owner(p):
        o=[c for c in crates if p.startswith(c+'/')]; return max(o,key=len) if o else None
    own={owner(f) for f in files if f.endswith('.rs')}-{None}
    ch=changed(base,snap,T,B)
    src=collections.defaultdict(list)
    for n,t in T.items():
        if n.endswith('.rs') and owner(n): src[owner(n)].append((t,set(re.findall(r'\w+',t))))
    hit={}
    dep=[c for c in crates if c not in own and ups(c)&set(ch)]
    for c in dep:
        why=set()
        for u in ups(c)&set(ch):
            for (w,typ),(what,kind,mod) in ch[u].items():
                for t,words in src[c]:
                    if w not in words: continue
                    by=[pk[u]]+mod+([typ] if typ else [])
                    q='|'.join(map(re.escape,by))
                    ok=re.search(r'\b(?:'+q+r')::(?:<[^>]*>::)?'+w+r'\b',t) or (not typ and re.search(r'\buse\s[^;]*\b(?:'+q+r')\b[^;]*\b'+w+r'\b[^;]*;',t)) or (typ and what!='body' and typ in words and re.search(r'\.'+w+r'\(',t))
                    if ok: why.add((pk[u],w,what)); break
        if why: hit[c]=why
    return own,dep,hit,ch
if __name__=='__main__':
    for row in open(sys.argv[1]):
        r=row.split()
        own,dep,hit,ch=run(r[1],r[2])
        dc={c for c,w in hit.items() if any(x[2]!='body' for x in w)}
        print(r[0],'min',r[4],'changes',r[5],'own',len(own),'deps',len(dep),'names',sum(map(len,ch.values())),'namers',len(hit),'decl',len(dc),' '.join(f"{c.replace('rust/','')}:{len(w)}:{sorted(w,key=lambda x:x[2]=='body')[0][1:]}" for c,w in sorted(hit.items())).replace("'",'').replace(', ','/'),flush=True)
