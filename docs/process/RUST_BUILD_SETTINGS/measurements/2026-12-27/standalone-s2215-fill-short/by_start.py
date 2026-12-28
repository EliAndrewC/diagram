# What compiling libraries staging had and develop not yet cost builders' trees, by where the tree stood; and how many tasks' trees
# started at a commit develop did not hold (S2215). Runs S1811's split.py with one more list kept, then reads the trees' own reflogs.
# python3 by_start.py <common .git dir> <since> <until> <out.json>   Reads only.
import os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
src = open(here + '/../standalone-s1811-share-served/split.py').read()
kept, n = re.subn(r"(w1=\(kind,w0,.*?\)); MISS\[w1\]", r"\1; w0=='not yet on develop' and LOG.append((r['t0'],c.rsplit('/',1)[-1],r['task'],r.get('make'),n,s)); MISS[w1]", src)
assert n == 1, 'split.py has changed'
LOG = []
exec(compile(kept, 'split.py', 'exec'))
def heads(tree):
    out=[]
    try: ls=open(f'{G}/worktrees/{tree}/logs/HEAD',errors='replace')
    except OSError: return out
    for l in ls:
        a,_,m=l.rstrip('\n').partition('\t'); w=a.split(); out.append((int(w[-2]),w[1],m))
    return out
H={}; CL=C(); CN=C(); HR=D(C); anc={}
def on(c,t):
    # whether develop held commit c at time t
    return arrived.get(c,9e18)<=t+5
for t0,tree,k,mk,n,s in LOG:
    h=H.setdefault(tree,heads(tree)); t=ts(t0); past=[x for x in h if x[0]<=t]
    start=None
    for i,x in enumerate(past):
        if 'to task/' in x[2] and 'Reset' not in x[2]: start=i
    if start is None: g='unknown'
    else:
        moved=[x for x in past[start+1:] if 'to task/' not in x[2] and 'Reset' not in x[2]]
        g=('moved onto staging in the task (a conflict, ONTO_STAGING, a refused hand-in)' if moved else 'started at staging') if not on((moved or [past[start]])[-1][1],t) or moved else 'started at develop'
    CL[g]+=s; CN[g]+=1; HR[t0[:13]][g]+=s
print('BY START',[(g,CN[g],round(v)) for g,v in CL.most_common()])
A,B=ts(SINCE),ts(UNTIL); ST=C()
for p in glob.glob(G+'/worktrees/b[0-9]*/logs/HEAD'):
    for x in heads(p.split('/')[-3]):
        if A<=x[0]<B and 'to task/' in x[2]: ST['at develop' if on(x[1],x[0]) else 'at staging']+=1
print('STARTS',dict(ST))
