# S1978: how much a change grew after its plan review blocked it. Each code line the commit added is looked for in what its builder had
# typed (every tool call, edits by shell among them) before the block came back, and after it. A review sent before the work was written
# says nothing of growth, so a block is read as "work done first" only where a check of the whole tree (make builder-checks) ran before it.
# usage: growth.py <dir of S1836's reviews.json, blocks.json> <out json>
import sys,os,re,json,glob,subprocess
from datetime import datetime,timedelta
from concurrent.futures import ThreadPoolExecutor,ProcessPoolExecutor
d,out=sys.argv[1:3]
B=json.load(open(d+'/blocks.json'))
def text(c): return c if isinstance(c,str) else '\n'.join(x.get('text','') for x in c or [] if isinstance(x,dict) and x.get('type')=='text')
def lines(f):
    with open(f,errors='replace') as h:
        for l in h:
            try: yield json.loads(l)
            except ValueError: pass
want={}
for i,b in enumerate(B): want.setdefault(b['t0'][:19],[]).append(i)
def head(f):
    try:
        for k,r in enumerate(lines(f)):
            if r.get('type')=='user': return f,text((r.get('message') or {}).get('content')),(r.get('timestamp') or '')[:19]
            if k>40: break
    except OSError: pass
    return f,'',''
T=re.compile(r'(^|/)(tests?|benches)/|tests?\.(rs|sh)$|_test')
def norm(s): return re.sub(r'\s+','',s.replace('\\n','').replace('\\t','').replace('\\',''))
def added(c):
    t=subprocess.run(['git','-C','/diagram','show','--format=','-U0','--no-renames',c,'--','*.rs','*.sh'],capture_output=True,text=True,errors='replace').stdout
    L=[];fn='';stop=False
    for l in t.split('\n'):
        if l.startswith('diff --git'): fn=l.split(' b/')[-1];stop=bool(T.search(fn))
        elif l.startswith('+') and not l.startswith('+++') and not stop:
            x=l[1:].strip()
            if x=='#[cfg(test)]': stop=True; continue
            if x.startswith('//') or (fn.endswith('.sh') and x.startswith('#')) : continue
            if len(norm(x))>=8: L.append(norm(x))   # a brace or a bare word says nothing of when it was typed
    return L
CHECK=re.compile(r'make (?:builder-checks|crate-checks|hooks-test|static)')
def one(job):
    i,parent=job;b=B[i]
    cut=(datetime.fromisoformat(b['t0'][:19])+timedelta(seconds=b['wall'])).isoformat()
    pre=[];post=[];check=False
    for r in lines(parent):
        if r.get('type')!='assistant' or not r.get('timestamp'): continue
        for c in r['message'].get('content') or []:
            if not isinstance(c,dict) or c.get('type')!='tool_use': continue
            s='\n'.join(str(v) for k,v in (c.get('input') or {}).items() if k!='old_string')
            t=r['timestamp'][:19]
            if t<b['t0'][:19] and c['name']=='Bash' and CHECK.search(s): check=True
            (pre if t<=cut else post).append(norm(s))
    p='\n'.join(pre);q='\n'.join(post);L=added(b['commit'])
    x=sum(l in p for l in L);y=sum(l not in p and l in q for l in L)
    return dict(i=i,task=b['task'],commit=b['commit'][:10],n=b['n'],lines=len(L),before=x,after=y,checked=check)
if __name__=='__main__':
    fs=glob.glob(os.path.expanduser('~/.claude/projects')+'/-diagram*/**/subagents/**/*.jsonl',recursive=True)
    with ThreadPoolExecutor(8) as X:
        jobs=[(i,f.split('/subagents/')[0]+'.jsonl') for f,p,t in X.map(head,fs) if t in want and p.startswith('MODE 4') for i in want[t] if p[:200]==B[i]['prompt'][:200]]
    jobs=[j for j in jobs if os.path.exists(j[1])]
    with ProcessPoolExecutor(6) as X: json.dump(list(X.map(one,jobs)),open(out,'w'))
