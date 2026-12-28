# S1516's split.py (what builders compiled over a day, by why it had to be), with two things added by S1811: whether the cache served a crate, and whether develop held its text.
# Run: python3 split.py <common .git dir> <since> <until> <out.json>   (UTC, as the event log writes them). Reads only.
import json,glob,re,subprocess,hashlib,collections,sys,tomllib,statistics as st
from datetime import datetime
G,SINCE,UNTIL=sys.argv[1:4]
git=lambda *a:subprocess.run(['git','-C',G,*a],capture_output=True).stdout
ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
nz=lambda s:s.replace('-','_')
C=collections.Counter; D=collections.defaultdict
# 1. every crate text that staging held, digested as the event log does (rustc_base's why.rs), with the first commit that held it
log=git('log','staging','--since=2026-12-24T00:00:00Z','--topo-order','--reverse','--format=%H').decode().split()
p=subprocess.run(['git','-C',G,'cat-file','--batch-check'],input='\n'.join(c+':rust' for c in log).encode()+b'\n',capture_output=True).stdout.decode().split('\n')
commits=[]; trees=set()
for c,l in zip(log,p):
    if l.split()[0] not in trees: trees.add(l.split()[0]); commits.append((c,''))
raw={}; first={}; deps={}; dirs={}
def blobs(ids):
    ids=[b for b in ids if b not in raw]
    if not ids: return
    p=subprocess.run(['git','-C',G,'cat-file','--batch'],input='\n'.join(ids).encode()+b'\n',capture_output=True).stdout; i=0
    for b in ids:
        j=p.index(b'\n',i); n=int(p[i:j].split()[2]); d=p[j+1:j+1+n]; i=j+2+n
        raw[b]=(hashlib.sha256(d).hexdigest(),d if len(d)<20000 and b'[package]' in d else b'')
seen=set()
for c,_ in commits:
    fs=[]
    for l in git('ls-tree','-r','-z',c+':rust').decode().split('\0'):
        if l: m,p=l.split('\t',1); fs.append((p,m.split()[2]))
    blobs([b for _,b in fs])
    ds={p[:-len('/Cargo.toml')]:b for p,b in fs if p.endswith('/Cargo.toml')}
    own=D(list)
    for p,b in fs:
        d=p
        while '/' in d:
            d=d.rsplit('/',1)[0]
            if d in ds: own[d].append((p[len(d)+1:],b)); break
    for d,l in own.items():
        k=(d,tuple(l))
        if k in seen: continue
        seen.add(k); l=sorted(l,key=lambda x:[y.encode() for y in x[0].split('/')])
        dig=hashlib.sha256(''.join(f'{raw[b][0]} {p}\n' for p,b in l).encode()).hexdigest()[:12]
        t=tomllib.loads(raw[ds[d]][1].decode() or '')
        if 'package' not in t: continue
        n=nz(t['package']['name']); dirs[d]=n
        first.setdefault((n,dig),c)
        deps[n]={nz(v.get('package',k) if isinstance(v,dict) else k) for k,v in t.get('dependencies',{}).items()}
below={}
def under(n):
    if n not in below:
        below[n]=set()
        for x in deps.get(n,()):
            if x in deps: below[n]|={x}|under(x)
    return below[n]
# 2. each task's own commits, the crates they changed, and those whose library they changed (a test or a note is none)
def crate(f):
    d=f[5:] if f.startswith('rust/') else ''
    while '/' in d:
        d=d.rsplit('/',1)[0]
        if d in dirs: return dirs[d]
TEST=re.compile(r'(^|/)tests?(/|\.rs$|_\w+\.rs$)|\.md$|_tests?\.rs$')
changed={}
for b in git('log','staging','--no-merges','--since=2026-12-24T00:00:00Z','--name-only','--format=%x01%H %s').decode().split('\x01')[1:]:
    h,*f=b.split('\n'); h,s=h.split(' ',1); changed[h]=(s,[x for x in f if x.startswith('rust/')])
# the pool's log names each hand-in's commit: on staging it stands under the same subject, whether or not that names the task
done=D(set)
for l in open(G+'/builder-pool.log',errors='replace'):
    if '"event":"done"' in l:
        r=json.loads(l)
        if r['utc']>='2026-12-25T12' and r.get('commit'): done[r['detail']].add(git('log','-1','--format=%s',r['commit']).decode().strip())
def commits_of(feature,task):
    ids=re.split(r'[ ,]+',task); subj=set()
    for d,x in done.items():
        w=re.split(r'[ ,]+',d)
        if w[0].split('-')[0]==feature.split('-')[0] and all(i in w for i in ids): subj|=x
    out=[h for h,(s,_) in changed.items() if s in subj]
    for h,(s,_) in changed.items():
        w=re.split(r'[^A-Za-z0-9]+',s.split(':')[0])
        if all(i in w for i in ids) and (feature.startswith('standalone') or feature.split('-')[0] in w): out.append(h)
    return out
# 3. the builds
rows={}
for f in glob.glob(G+'/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"step":"build"' in l:
            try: r=json.loads(l)
            except ValueError: continue
            if re.search(r'/b\d+$',r['clone']):
                r['f']=f.split('/')[-1][:-6]; rows[(r['clone'],r['t0'],r.get('run'),tuple(r['crates']))]=r
rows=sorted(rows.values(),key=lambda r:r['t1'])
day=[r for r in rows if SINCE<=r['t0']<UNTIL and r.get('task')]
print('build lines',len(day),'tasks',len({(r['f'],r['task']) for r in day}),'compiled something',sum(r.get('compiled',0)>0 for r in day))
allc=D(C)
for r in day:
    if r.get('compiled',0)>0: t=allc[(r['f'],r['task'])]; t['n']+=r['compiled']; t['s']+=ts(r['t1'])-ts(r['t0'])
print('DAY: tasks that compiled',len(allc),'crates',sum(t['n'] for t in allc.values()),'min',round(sum(t['s'] for t in allc.values())/60),
 'median a task: crates',st.median(t['n'] for t in allc.values()),'min',round(st.median(t['s'] for t in allc.values())/60,1),'mean min',round(st.mean(t['s'] for t in allc.values())/60,1))
own={}; T=D(C); N=D(C); last=D(dict); state=D(dict); sub=C(); subn=C(); why=C(); names=C(); firsts=C(); nocommit=set()
def info(r):
    k=(r['f'],r['task'])
    if k not in own:
        cs=commits_of(*k); fs=[x for h in cs for x in changed[h][1]]
        if not fs: nocommit.add(k)
        own[k]=(set(cs),{crate(x) for x in fs}-{None},{crate(x) for x in fs if not TEST.search(x)}-{None})
    return own[k]
arrived={}; prev=None
for l in reversed(git('reflog','show','--format=%H %gd','--date=unix','develop').decode().splitlines()):
    h,g=l.split(' ',1); t=int(re.search(r'\{(\d+)',g)[1])
    for c in git('rev-list',h,*(['^'+prev] if prev else ['--since=2026-12-20'])).decode().split(): arrived.setdefault(c,t)
    prev=h
print('reflog commits',len(arrived)); MISS=C(); MN=C()
def ondev(n,t,c):
    return all((f:=first.get((d,state[c].get(d)))) and arrived.get(f,9e18)<=t for d in {n}|under(n))
begun=set(); V=C(); VN=C(); hr=C(); OV=C(); ON=C()
for r in rows:
    U=[u for u in r.get('units') or [] if u.get('secs') is not None]
    if not U: continue
    c=r['clone']; use=SINCE<=r['t0']<UNTIL and r.get('task'); before=dict(state[c])
    for u in U:
        if u.get('content'): state[c][nz(u['crate'])]=u['content']
    tot=sum(u['secs'] for u in U) or 1; w=ts(r['t1'])-ts(r['t0'])
    if use:
        cs,O,L=info(r); k=(r['f'],r['task']); none=k in nocommit
        # touched: a text staging never held before this task's own commit
        def touched(n,library):
            x=state[c].get(n); f=first.get((n,x))
            return x is not None and (none or not library or n in L or n not in O) and (f is None or f in cs)
    for u in U:
        n=nz(u['crate']); s=w*u['secs']/tot; kind='library' if u['kind'].startswith('lib') else 'tests' if u['kind'].startswith('test') else 'other'
        key=(n,u['kind'],u.get('profile'),tuple(u.get('features') or ()))
        text=(u.get('content'),tuple(sorted((d,state[c].get(d)) for d in under(n))))
        if use:
            if n not in deps: g='outside crate'
            elif touched(n,False): g='own'
            elif any(touched(d,True) for d in under(n)): g='built on own'
            else:
                g='untouched'; was=last[c].get(key)
                h=('not built so in this tree before (since the units are logged)' if was is None else 'same text again' if was==text else 'moved with the base')
                w0='served' if u.get('served') else 'on develop' if ondev(n,ts(r['t0']),c) else 'not yet on develop'; w1=(kind,w0,'to 19:00Z' if r['t0']<'2026-12-26T19' else 'after'); MISS[w1]+=s; MN[w1]+=1
                v='served' if u.get('served') else 'compiled'; sub[h,kind,v]+=s; subn[h,kind,v]+=1; V[g,kind,v]+=s; VN[g,kind,v]+=1; hr[r['t0'][:13],v]+=s
                why[(u.get('why') or 'none').split('/')[0].strip()]+=s; names[n]+=s
                firsts['first build' if (c,k) not in begun else 'later build']+=s
            OV[g,bool(u.get('served'))]+=s; ON[g,bool(u.get('served'))]+=1; T[k]['uc']+=s*(g=='untouched' and not u.get('served'))
            T[k][g]+=s; N[k][g]+=1; T[k][g+' '+kind]+=s
        last[c][key]=text
    if use: T[k]['all']+=w; begun.add((c,k))
A,B=C(),C()
for t in T.values(): A.update(t)
for t in N.values(): B.update(t)
n=len(T); print('\nSPLIT: tasks',n,'(no commit on staging:',len(nocommit),') first line',min(r['t0'] for r in day if r.get('units')),'min',round(A['all']/60),'units',sum(B.values()))
print('| group | crates compiled | min | share | a task: mean min | median min | mean crates |')
for g in ('own','built on own','untouched','outside crate'):
    print(f"| {g} | {B[g]} | {A[g]/60:.0f} | {A[g]/A['all']:.0%} | {A[g]/60/n:.2f} | {st.median(t[g] for t in T.values())/60:.2f} | {B[g]/n:.1f} |", {q:round(A[g+' '+q]/60) for q in ('library','tests','other')})
print('untouched, was it on develop',[(k,round(v/60),MN[k]) for k,v in MISS.most_common()]); print('served?',[(k,round(v/60),ON[k]) for k,v in OV.most_common()]); print('untouched compiled a task: median',round(st.median(t['uc'] for t in T.values())/60,2),'mean',round(st.mean(t['uc'] for t in T.values())/60,2)); print('untouched hours',{h:(round(hr[h,'served']/60),round(hr[h,'compiled']/60)) for h in sorted({x[0] for x in hr})})
print('untouched, by',[(k,round(v/60),subn[k]) for k,v in sub.most_common()])
print('cargo why',[(k,round(v/60)) for k,v in why.most_common(8)]); print('crates',[(k,round(v/60)) for k,v in names.most_common(10)]); print({k:round(v/60) for k,v in firsts.items()})
Z=sorted(((t['untouched']/60,t['all']/60,k) for k,t in T.items()),reverse=True); S=sum(z[0] for z in Z)
print('top five hold',f'{sum(z[0] for z in Z[:5])/S:.0%}',[(z[2][1],round(z[0],1),round(z[1],1)) for z in Z[:5]],'tasks at 1 min or more',sum(z[0]>=1 for z in Z))
json.dump({f'{k[0]} {k[1]}':{g:[N[k][g],round(T[k][g])] for g in ('own','built on own','untouched','outside crate')}|{'all s':round(T[k]['all'])} for k in T},open(sys.argv[4],'w'),indent=0,sort_keys=True)
