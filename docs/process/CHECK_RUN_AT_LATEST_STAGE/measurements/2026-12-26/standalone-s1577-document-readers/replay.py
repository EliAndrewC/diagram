import subprocess,re,collections,tomllib,sys
def g(*a): return subprocess.run(['git',*a],capture_output=True,text=True).stdout
man=[m for m in g('ls-files','rust/**Cargo.toml','rust/Cargo.toml').split() if 'fixture' not in m]
cr={}
for m in man:
    t=tomllib.load(open(m,'rb'))
    if 'package' not in t: continue
    l=t['package'].get('metadata',{}).get('l7r',{})
    cr[m[:-10]]=(l.get('reads',[]),l.get('readers',[]))
dirs=sorted(cr,key=len,reverse=True)
def own(f):
    for d in dirs:
        if f.startswith(d): return d
log=g('log','--no-merges','--since=2026-12-23','--format=@%h %s','--name-only','develop').split('\n@')
N=0;hit=0;extra=collections.Counter();per=[];docs=0
for c in log:
    h,*fs=c.lstrip('@').split('\n'); fs=[f for f in fs if f and not f.startswith('specs/')]; DOC=True
    if not re.match(r'\w+ (S\d+|\d+ T\d+)',h) or 'filed from' in h or not fs: continue
    N+=1
    named={own(f) for f in fs if f.startswith('rust/')}-{None}
    add=set()
    for d,(reads,_) in cr.items():
        if d in named: continue
        for r in reads:
            if r=='.': continue
            if any(not f.startswith(('scripts/','Makefile','rust/','tests/')) and (f==r or (r.endswith('/') and f.startswith(r))) for f in fs): add.add(d);break
    if add: hit+=1
    if not named: docs+= bool(add)
    per.append(len(add)); extra.update(add)
print(N,'hand-in commits; with an unnamed reader crate:',hit,'of which name no crate:',docs,'mean crates',sum(per)/N, 'median',sorted(per)[N//2],'max',max(per))
for k,v in extra.most_common(): print(v,k,'readers' if cr[k][1] else 'whole')
