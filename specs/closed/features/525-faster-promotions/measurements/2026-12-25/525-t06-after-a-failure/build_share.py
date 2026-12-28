import sys,glob,json,collections,bisect
import os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));sys.dont_write_bytecode=True
import after_failure as A
lane,red,tips,sub,hand=A.load();sec=A.sec
iv=collections.defaultdict(list);seen=set()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if 'worktrees/check"' in l and ('"step":"build"' in l or '"step":"test"' in l or '"step":"slot-wait"' in l or '"step":"tool-build"' in l):
            r=json.loads(l)
            if A.BEGIN<=r['t0']<=A.END and r['clone'].endswith('/check'):iv[r['step']].append((sec(r['t0']),sec(r['t1'])))
def un(v):
    o=[]
    for a,b in sorted(v):
        if o and a<=o[-1][1]:o[-1][1]=max(b,o[-1][1])
        else:o.append([a,b])
    return o
U={k:un(v) for k,v in iv.items()}
def ins(k,t):
    v=U[k];i=bisect.bisect_right(v,[t,9e18])-1
    return i>=0 and v[i][1]>t
sp,fails=A.spans(lane,red,tips,sub)
mv=sorted([sec(r['utc']) for r in lane if r['event']=='moved' and not r.get('prefix')]+hand)
ends={}
for f in fails:ends.setdefault(mv[bisect.bisect_right(mv,f['at'])],[]).append(f)
c=collections.defaultdict(collections.Counter)
for e,fs in ends.items():
    for p,s,t in A.spans_to_parts(min(f['at'] for f in fs),e,sp):
        x=s
        while x<t:
            b,q=ins('build',x),ins('test',x)
            k='build+test' if b and q else 'build' if b else 'test' if q else 'slot-wait' if ins('slot-wait',x) else 'tool-build' if ins('tool-build',x) else 'none'
            c[p][k]+=min(2,t-x);x+=2
for p in c:print(p,{k:round(v/60,1) for k,v in c[p].most_common()})
