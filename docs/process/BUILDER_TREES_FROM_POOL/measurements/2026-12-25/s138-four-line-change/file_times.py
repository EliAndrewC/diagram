# handouts of the pool's Rust trees since a time: library files whose content is what the tree last held, given a new time by the
# hand-in's re-apply or by the park at develop
import subprocess,re,sys
from functools import lru_cache
g=lambda *a:subprocess.run(['git','-C','/diagram',*a],capture_output=True,text=True).stdout
@lru_cache(None)
def diff(a,b): return frozenset(p for p in g('diff','--name-only',a,b,'--','rust').split('\n') if p.endswith('.rs') and 'tests' not in p)
crate=lambda p:re.sub(r'/src/.*|/build.rs','',p)
rows=[]
for n in range(1,12):
    lines=g('-C',f'/diagram/.worktrees/b{n}','reflog','--date=iso','-600').split('\n')
    ev=[]
    for l in lines:
        m=re.match(r'(\w+) HEAD@\{(.{19}) .*?\}: (.*)',l)
        if m:ev.append(m.groups())
    ev.reverse()
    work=None;seen=[]
    for sha,t,msg in ev:
        if msg.startswith('commit'): work=sha;seen=[sha]
        elif re.search(r'to task/',msg):
            if work and t>=sys.argv[1]:
                moved=set(diff(work+'^',work))
                for a,b in zip(seen,seen[1:]): moved|=diff(a,b)
                real=diff(work,sha); same=moved-real
                rows.append((f'b{n}',t,msg.split('task/')[-1],len({crate(p) for p in real}),len({crate(p) for p in same}),
                  any('shared/base/' in p for p in real),any('shared/base/' in p for p in same)))
            work=None
        elif work: seen.append(sha)
rows.sort(key=lambda r:r[1])
for r in rows:print(*r,sep='\t')
n=len(rows);print('handouts after a hand-in',n,'| with a library file given a new time at the same content',sum(r[4]>0 for r in rows),
 '| l7r_base so, with no real change of l7r_base',sum(r[6] and not r[5] for r in rows),'| l7r_base really changed',sum(r[5] for r in rows))
def code(sha,p): return [l for l in g('show',f'{sha}:{p}').split('\n') if l.strip() and not l.strip().startswith('//')]
import collections
C=collections.Counter()
for n in range(1,12):
    lines=g('-C',f'/diagram/.worktrees/b{n}','reflog','--date=iso','-600').split('\n');work=None
    for l in reversed(lines):
        m=re.match(r'(\w+) HEAD@\{(.{19}) .*?\}: (.*)',l)
        if not m:continue
        sha,t,msg=m.groups()
        if msg.startswith('commit'):work=sha
        elif 'to task/' in msg:
            if work and t>=sys.argv[1]:
                b=[p for p in diff(work,sha) if 'shared/base/' in p]
                if b:C['comments only' if all(code(work,p)==code(sha,p) for p in b) else 'code']+=1
            work=None
print('l7r_base really changed, by kind',dict(C))
