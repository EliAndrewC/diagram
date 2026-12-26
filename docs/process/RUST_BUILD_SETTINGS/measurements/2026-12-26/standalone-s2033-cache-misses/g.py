# every crate text on staging and on develop, by commit, with its committer time -> dig.json {crate:{digest:[first staging time, first develop time]}}
import json,subprocess,hashlib,tomllib,collections
G='/diagram/.git'
git=lambda *a,i=None:subprocess.run(['git','-C',G,*a],input=i,capture_output=True).stdout
raw={}
def blobs(ids):
    ids=list({b for b in ids if b not in raw})
    if not ids:return
    p=git('cat-file','--batch',i='\n'.join(ids).encode()+b'\n');i=0
    for b in ids:
        j=p.index(b'\n',i);n=int(p[i:j].split()[2]);d=p[j+1:j+1+n];i=j+2+n
        raw[b]=(hashlib.sha256(d).hexdigest(),d if b'[package]' in d and len(d)<20000 else b'')
out=collections.defaultdict(dict);per={}
memo={}
for br in('staging','develop'):
    for l in git('log',br,'--first-parent','--since=2026-12-25T00:00:00Z','--reverse','--format=%H %ct').decode().split('\n')[:-1]:
        c,t=l.split();tr=git('rev-parse',c+':rust').decode().strip()
        if tr not in memo:
            fs=[(p,m.split()[2]) for m,p in (x.split('\t',1) for x in git('ls-tree','-r','-z',tr).decode().split('\0') if x)]
            blobs([b for _,b in fs]);ds={p[:-11]:b for p,b in fs if p.endswith('/Cargo.toml')}
            own=collections.defaultdict(list)
            for p,b in fs:
                d=p
                while '/' in d:
                    d=d.rsplit('/',1)[0]
                    if d in ds: own[d].append((p[len(d)+1:],b));break
            m={}
            for d,x in own.items():
                x.sort(key=lambda y:[z.encode() for z in y[0].split('/')])
                dig=hashlib.sha256(''.join(f'{raw[b][0]} {p}\n' for p,b in x).encode()).hexdigest()[:12]
                T=tomllib.loads(raw[ds[d]][1].decode() or '')
                if 'package' in T:m[T['package']['name'].replace('-','_')]=dig
            memo[tr]=m
        for n,dig in memo[tr].items(): out[n].setdefault(dig,{}).setdefault(br,int(t))
json.dump(out,open('dig.json','w'));print(len(memo),len(out))
