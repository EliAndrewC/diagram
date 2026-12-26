# content (why.rs's digest of a crate's whole directory) -> digest of what its library is made of: comments, tests and notes left out
import subprocess,hashlib,re,json,collections
G='/diagram/.worktrees/b2'
git=lambda *a:subprocess.run(['git','-C',G,*a],capture_output=True).stdout
commits=git('log','--all','--since=2026-12-24T12:00:00Z','--format=%H','--','rust').decode().split()
trees={}
for c in commits:
    t=git('rev-parse',c+':rust').decode().strip(); trees.setdefault(t,c)
print('commits',len(commits),'rust trees',len(trees))
crates={}  # frozenset key of listing -> (name dir listing)
blobs=set(); lists={}
for t in trees:
    fs=[]
    for l in git('ls-tree','-r','-z',t).decode().split('\0'):
        if l: m,p=l.split('\t',1); fs.append((p,m.split()[2]))
    dirs={p[:-len('/Cargo.toml')] for p,_ in fs if p.endswith('/Cargo.toml')}
    own=collections.defaultdict(list)
    for p,b in fs:
        d=p
        while '/' in d:
            d=d.rsplit('/',1)[0]
            if d in dirs: own[d].append((p[len(d)+1:],b)); break
    for d,l in own.items():
        k=(d,tuple(l))
        if k not in lists: lists[k]=1; blobs.update(b for _,b in l)
print('crate texts',len(lists),'blobs',len(blobs))
blobs=sorted(blobs)
p=subprocess.run(['git','-C',G,'cat-file','--batch'],input='\n'.join(blobs).encode()+b'\n',capture_output=True).stdout
raw={};lib={};i=0
for b in blobs:
    j=p.index(b'\n',i); n=int(p[i:j].split()[2]); d=p[j+1:j+1+n]; i=j+2+n
    raw[b]=hashlib.sha256(d).hexdigest()
    s=d.decode('utf8','replace'); s=re.split(r'#\[cfg\(test\)\]\s*mod \w+ \{',s)[0]
    s=re.sub(r'^\s*//.*$','',s,flags=re.M); lib[b]=hashlib.sha256(re.sub(r'\s+',' ',s).encode()).hexdigest()
out={}
for d,l in lists:
    l=sorted(l,key=lambda x:[c.encode() for c in x[0].split('/')])
    c=hashlib.sha256(''.join(f'{raw[b]} {p}\n' for p,b in l).encode()).hexdigest()[:12]
    keep=[(p,lib[b]) for p,b in l if not re.search(r'(^|/)tests?(/|\.rs$|_\w+\.rs$)|\.md$|_tests?\.rs$',p)]
    out[c]=hashlib.sha256(repr(keep).encode()).hexdigest()[:12]
json.dump(out,open('/tmp/s1516-libs.json','w')); print('contents',len(out),'libraries',len(set(out.values())))
