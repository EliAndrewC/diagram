# S1954: promotion's and the builders' compile seconds, L7R_BUILDER_NICE 10 against 15, at 12 builders. Standard library alone; reads only.
import json,glob,math,random,bisect,collections,statistics as st,datetime as D
ts=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
G='/diagram/.git/l7r-events/'
# 12 builders set and 10 compiler places (from 04:59:50Z) throughout
W10=[('2026-12-26T05:00:00Z','2026-12-26T08:00:00Z'),('2026-12-26T10:00:00Z','2026-12-26T12:00:00Z'),('2026-12-26T14:00:00Z','2026-12-26T19:24:00Z')]
NEAR=W10[2:]                                    # the hours just before, the same day and count
W15=[('2026-12-26T19:30:00Z','2026-12-27T02:30:00Z')]   # develop's tools hold d5d3a628f9 from 19:24:20Z; compiling stops at about 02:40Z
MAKES=('check-tier','builder-checks')
inw=lambda t,w:any(ts(a)<=t<ts(b) for a,b in w)
builds={};waits={}
for f in glob.glob(G+'*.jsonl'):
    for l in open(f,errors='replace'):
        if '"ev":"Phase"' not in l or '"src":"rust"' not in l or not('"step":"build"' in l or '"step":"slot-wait"' in l) or not('"check-tier"' in l or '"builder-checks"' in l):continue
        e=json.loads(l)
        if not '2026-12-26T02'<=e['t0']<'2026-12-27T04' or e['make'] not in MAKES:continue
        (builds if e['step']=='build' else waits)[e['t0'],e['t1'],e['clone'],tuple(e.get('crates') or ())]=e
sa=[]
for f in glob.glob(G+'samples/mem-samples*.jsonl'):
    for l in open(f,errors='replace'):
        try:e=json.loads(l)
        except ValueError:continue
        if '2026-12-26T02'<=e.get('utc','')<'2026-12-27T04':sa.append((ts(e['utc']),e['load1'],len(e['held']),e['rustc']))
sa.sort();T=[s[0] for s in sa]
def load(a,b):
    x=sa[max(0,bisect.bisect_left(T,a)-1):bisect.bisect_right(T,b)+1]
    return st.mean(v[1] for v in x)
wt=collections.defaultdict(list)
for e in waits.values():wt[e['clone'],e.get('run')].append((ts(e['t0']),ts(e['t1'])))
B=[];U=[]   # (make, key, log seconds, log load, start)
for e in builds.values():
    a,b=ts(e['t0']),ts(e['t1'])
    if e['code']!=0 or not e.get('compiled'):continue
    us=e.get('units') or [];l=math.log(max(load(a,b),.1))
    s=b-a-sum(max(0,min(b,y)-max(a,x)) for x,y in wt[e['clone'],e.get('run')])
    if s>=2 and not any(u.get('served') for u in us):B.append((e['make'],(tuple(e['crates']),e['compiled']),math.log(s),l,a))
    for u in us:   # programs and test programs alone: a library may have come from the compiler cache unmarked before S2005
        if not u.get('served') and u.get('secs',0)>=1 and not u['kind'].startswith('lib') and u['kind']!='build-script':
            U.append((e['make'],(u['crate'],u['kind'],u['profile'],tuple(u['features'])),math.log(u['secs']),l,a))
def fit(P,Q,like=True):
    g=collections.defaultdict(list)
    for i,R in enumerate((P,Q)):
        for r in R:g[r[1]].append((r[2],float(i),r[3]))
    X=[];n=[0,0];k=0
    for v in g.values():
        if len({x[1] for x in v})<2:continue
        k+=1;m=[st.mean(c) for c in zip(*v)]
        for x in v:X.append([p-q for p,q in zip(x,m)]);n[int(x[1])]+=1
    if k<3:return None
    s=lambda i,j:sum(x[i]*x[j] for x in X)
    if not like:return s(0,1)/s(1,1),k,n
    d=s(1,1)*s(2,2)-s(1,2)**2
    return ((s(0,1)*s(2,2)-s(0,2)*s(1,2))/d,k,n) if d>0 else None
def redraw(P,Q,like,N=400):   # whole clock hours redrawn, each side apart: builds of one hour share its crowding, so a crate is no independent draw
    hs=[collections.defaultdict(list),collections.defaultdict(list)]
    for h,R in zip(hs,(P,Q)):
        for r in R:h[int(r[4]//3600)].append(r)
    random.seed(1);o=[]
    for _ in range(N):
        p,q=([r for k in random.choices(sorted(h),k=len(h)) for r in h[k]] for h in hs)
        f=fit(p,q,like)
        if f:o.append(f[0])
    return o
pc=lambda x:f"{100*(math.exp(x)-1):+.0f}%"
def rng(o):s=sorted(o);return f"[{pc(s[int(.05*len(s))])}..{pc(s[int(.95*len(s))-1])}]"
def table(what,R,p,q,name):
    for like in(True,False):
        eff={}
        for m in MAKES:
            P=[r for r in R if r[0]==m and inw(r[4],p)];Q=[r for r in R if r[0]==m and inw(r[4],q)]
            f=fit(P,Q,like)
            if not f:print(f"{what:6}{name:22}{m:15} too few");continue
            o=redraw(P,Q,like);eff[m]=(f[0],o)
            print(f"{what:6}{name:22}{m:15}{'like load' if like else 'raw':10} kinds {f[1]:3} n {f[2][0]:4}/{f[2][1]:4} {pc(f[0]):>5} {rng(o)}")
        if len(eff)==2:
            a,b=(eff[m] for m in MAKES);print(f"{what:6}{name:22}{'promotion against builders':25} {pc(a[0]-b[0]):>5} {rng([x-y for x,y in zip(a[1],b[1])])}")
if __name__=='__main__':
    for n,w in(('10, all 12-builder',W10),('10, just before',NEAR),('15',W15)):
        v=[s for s in sa if inw(s[0],w)];print(f"{n:22} hours {sum(ts(b)-ts(a) for a,b in w)/3600:.1f} builders held {st.mean(s[2] for s in v):.1f} load {st.mean(s[1] for s in v):.1f} compilers {st.mean(s[3] for s in v):.1f}")
    for what,R in(('unit',U),('build',B)):
        table(what,R,W10,W15,'10 all v 15');table(what,R,NEAR,W15,'10 just before v 15')
        table(what,R,W10[:2],NEAR,'10 v 10 (no change)')
    print('kinds of unit left in:',collections.Counter(r[1][1].split('-')[0] for r in U).most_common(8))
    print('served marks by kind:',collections.Counter(u['kind'].split('-')[0] for e in builds.values() for u in e.get('units') or [] if u.get('served')).most_common(8))
