# Which of the last N pushes to main would the hold, read against main, have refused for a started task of another tree?
import subprocess,json,glob,os,re,hashlib,sys,collections
from datetime import datetime
R='/diagram';C='/diagram/.git';N=int(sys.argv[1])
def git(*a):
    return subprocess.run(['git','-C',R,'-c','core.quotePath=false','-c','diff.renameLimit=1',*a],capture_output=True,text=True,errors='replace').stdout
ts=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
log=[l.split(' ',1) for l in git('reflog','show','origin/main','--format=%H %gd','--date=unix').splitlines()]
pushes=[(h,int(re.search(r'\{(\d+)',d).group(1))) for h,d in log][:N+1]
lo=pushes[-1][1]-8*86400
ed=collections.defaultdict(list); seen=collections.defaultdict(list)
for f in glob.glob(C+'/l7r-events/*.jsonl'):
    feat=os.path.basename(f)[:-6]
    if not re.match(r'\d{3}-|standalone',feat) or os.path.getmtime(f)<lo: continue
    for line in open(f,errors='replace'):
        if '"PostToolUse"' not in line or '"task"' not in line: continue
        try: v=json.loads(line)
        except Exception: continue
        t=v.get('task') or ''
        if not t or v.get('fallback'): continue
        at=ts(v['t'])
        if at<lo: continue
        seen[feat,t].append(at)
        ps=list(v.get('writes') or [])
        if v.get('cat')=='edit' and v.get('path'): ps.append(v['path'])
        for p in ps:
            m=re.match(r'/diagram/(?:\.worktrees/[^/]+/)?(.+)',p)
            if m and not m.group(1).startswith('.git/'): ed[feat,t].append((at,m.group(1),(set(v['adds']),set(v.get('cuts') or [])) if 'adds' in v else None))
def changes(txt):
    o={};at=0
    for l in txt.splitlines():
        if l.startswith('@'): at=int(l[1:])
        elif l and l not in o:o[l]=at
    return o
dg=lambda s:hashlib.sha1(s.encode()).hexdigest()[:12]
tot=collections.Counter()
for (head,at),(base,_) in zip(pushes,pushes[1:]):
    names=set(git('diff','--name-only',base,head).splitlines())
    landed=changes(git('log','--since=%d'%(at-7*86400),'--format=@%ct','--name-only',base))
    com=changes(git('log','--format=@%ct','--name-only',base+'..'+head))
    dirs={}
    for p in git('ls-tree','-r','--name-only',head,'specs/').splitlines():
        m=re.match(r'(specs/(?:[a-z]+/)?((?:\d{3}-|standalone)[^/]+))/tasks\.md$',p)
        if m: dirs[m.group(2)]=m.group(1)
    held=[];live=0
    for (feat,t),es in ed.items():
        s=seen[feat,t]
        if feat not in dirs or not (min(s)<at<max(s)): continue
        if not any(n.startswith(dirs[feat]+'/') for n in names): continue
        txt=git('show',head+':'+dirs[feat]+'/tasks.md')
        if not re.search(r'^- \[ \] '+re.escape(t)+r'\b',txt,re.M): continue
        live+=1; files={}
        for a,p,nm in es:
            if a>at or p not in names or p.startswith(dirs[feat]+'/plan') or p.startswith(dirs[feat]+'/tasks') or 'ledger' in p: continue
            if not (landed.get(p,at-7*86400)<a<com.get(p,0)+1): continue
            how='time'
            if nm:
                k=(base,head,p)
                L=[l for l in git('diff','-U0',base,head,'--',p).splitlines()]
                A={dg(l[1:]) for l in L if l[:1]=='+' and l[:3]!='+++'};Cu={dg(l[1:]) for l in L if l[:1]=='-' and l[:3]!='---'}
                if not(nm[0]&A or nm[1]&Cu): continue
                how='lines'
            if files.get(p)!='lines': files[p]=how
        if files: held.append((feat[:3],t,files))
    tot['pushes']+=1;tot['held']+=bool(held)
    tot['held only by time']+=bool(held) and all('lines' not in f.values() for _,_,f in held)
    print(datetime.fromtimestamp(at),head[:10],'files',len(names),'started+open',live,'HELD' if held else 'free')
    for f,t,fs in held: print('    ',f,t,len(fs),'files:',list(fs.items())[:3])
print(dict(tot))
