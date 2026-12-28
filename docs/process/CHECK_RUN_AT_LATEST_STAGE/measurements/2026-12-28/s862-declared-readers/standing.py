# (1) promotion's runs on standing programs: seconds and reds. (2) in each pool tree, the crates that declare a named read whose standing
# program is there and no older than the crate's own files (the key itself asks content; this asks times, so it undercounts).
import json,glob,os,re,subprocess,tomllib,collections,statistics as st
from datetime import datetime as D
P=lambda s:D.fromisoformat(s.replace('Z','+00:00')).timestamp()
by=collections.defaultdict(list); reds=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"test-standing"' not in l and 'test on' not in l: continue
        try: r=json.loads(l)
        except ValueError: continue
        if r.get('step')=='test-standing': reds[(r.get('crates') or ['?'])[0]]+=1
print('standing reds',sum(reds.values()),dict(reds))
for f in glob.glob('/diagram/.git/l7r-lane/attempts/check-*.log'):
    if not re.search(r'check-\d+\.log$',f): continue
    for m in re.finditer(r'test on (\S+): only files its tests read moved.*?finished in ([\d.]+)s',open(f,errors='replace').read()): by[m[1]].append(float(m[2]))
for c,v in sorted(by.items(),key=lambda x:-len(x[1])): print(c,len(v),'median',st.median(v),'max',max(v))
print('all',sum(map(len,by.values())))
T='/diagram/.worktrees/'
tot=collections.Counter()
for t in sorted(glob.glob(T+'b*')):
    n=os.path.basename(t); ok=0; of=0; good=[]
    for m in subprocess.run(['git','-C',t,'ls-files','rust/**Cargo.toml'],capture_output=True,text=True).stdout.split():
        if 'fixture' in m: continue
        try: p=tomllib.load(open(f'{t}/{m}','rb')).get('package',{})
        except OSError: continue
        reads=p.get('metadata',{}).get('l7r',{}).get('reads',[])
        if not reads or '.' in reads: continue
        of+=1; d=m[:-10]; rec=f'/diagram/.git/worktrees/{n}/rust-checks/program-{os.path.basename(d.rstrip("/"))}'
        if not os.path.exists(rec): continue
        ex=open(rec).read().split('\n')[1:]
        if not all(os.path.exists(e) for e in ex if e): continue
        own=[os.path.join(a,b) for a,_,bs in os.walk(f'{t}/{d}src') for b in bs]
        if all(os.path.getmtime(o)<=os.path.getmtime(rec) for o in own): ok+=1; tot[d]+=1
    print(n,ok,'of',of)
print(tot)
