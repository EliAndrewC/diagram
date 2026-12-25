# S157: who uses which part: each file of the eight, the commits that edit it, the crates that name it, and what stands above
import sys,os,collections as C
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from replay import *
sys.setrecursionlimit(9999)
W=World('/diagram/.worktrees/b5','/diagram/.git',os.path.expanduser('~/.claude/jobs/dee7e504/tmp/ttt-1225/phase.jsonl'),'2026-12-25T10')
out=subprocess.run(['git','-C','/diagram/.worktrees/b5','log','--no-merges','--since','2026-12-20','--format=@%h','--name-only','HEAD','--','rust'],capture_output=True,text=True).stdout
ed=C.defaultdict(set)
for b in out.split('@')[1:]:
    h,*ps=b.split()
    for p in ps:
        x=W.home(p)
        if x and not is_test(x[1]): ed[x].add(h)
_,dep,_,_,_=graph(W,{})
rev=C.defaultdict(set)
for a,d in dep.items():
    for b in d: rev[b].add(a)
def up(x):
    s,st={x},[x]
    while st:
        for y in rev[st.pop()]:
            if y not in s: s.add(y); st.append(y)
    return s-{x}
use=C.defaultdict(lambda:C.defaultdict(set))
for (c,p),rs in W.refs.items():
    if is_test(p): continue
    for a,f,i in rs:
        if a!=c and a in EIGHT and c in rev[a]: use[a,f][c].add(i)
for c in EIGHT:
    al=set().union(*[ed[c,f] for f in W.files[c]])
    print(f'## {c}: {sum(W.lib[c,f] for f in W.files[c])} library lines, {len(rev[c])} crates name it, {len(up(c))} above, {len(al)} commits edit it')
    for f in sorted((f for f in W.files[c] if not is_test(f)),key=lambda f:-len(ed[c,f])):
        u=use[c,f]
        if ed[c,f] or u: print(f'{len(ed[c,f]):3} commits {W.lib[c,f]:5} lines {len(u):3} crates name it  {f}'+('  <- '+' '.join(sorted(x.replace("l7r_","") for x in u)) if 0<len(u)<=8 else ''))
