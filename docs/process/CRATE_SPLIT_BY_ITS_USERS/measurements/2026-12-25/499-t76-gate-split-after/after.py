# 499 T76: what l7r-gate's builds cost once it was split into one program per area (499 T38), beside 499 T31's day.
# python3 after.py <dir of l7r-events copies> - reads asks.log(.1), holds(.1).jsonl, build.log and the event logs' tool-build Phase lines
import json,os,re,sys,glob,collections,statistics as st,datetime as dt
H=os.path.expanduser('~/.cache'); EV=sys.argv[1]
def ts(s): return dt.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
WIN=[('before: T31\'s window','2026-12-20T12:16:00Z','2026-12-20T21:27:00Z'),
 ('day 1 on develop','2026-12-21T13:35:47Z','2026-12-22T13:35:47Z'),
 ('day 2','2026-12-22T13:35:47Z','2026-12-23T13:35:47Z'),
 ('day 3, cut short','2026-12-23T13:35:47Z','2026-12-24T02:43:35Z'),
 ('since f61079d451','2026-12-24T02:43:35Z','2026-12-25T02:43:35Z')]
def cls(c):
    n=c.rstrip('/').split('/')[-1]
    if 'l7r-tools' in c: return 'src'
    if re.fullmatch(r'b\d+',n): return 'builder'
    return 'other'
gate=lambda n:n=='l7r-gate' or (n or '').startswith('l7r-gate-')
P=[];seen=set()
for f in glob.glob(EV+'/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"tool-build"' not in l: continue
        try:r=json.loads(l)
        except ValueError: continue
        if r.get('ev')!='Phase' or r.get('step')!='tool-build' or r['t0']<'2026-12-20T10': continue
        k=(r['t0'],r['clone'],r['name'])
        if k in seen: continue
        seen.add(k); P.append(r)
asks=[]
for f in ('asks.log.1','asks.log'):
    for l in open(f'{H}/l7r-tools/store/{f}'):
        a=l.rstrip('\n').split('\t')
        if gate(a[2]): asks.append((ts(a[0]),a[1],a[2],a[4]))
holds=[]
for f in ('holds.1.jsonl','holds.jsonl'):
    for l in open(f'{H}/l7r-build-slots/{f}',errors='replace'):
        if '"tool-build"' in l:
            try: r=json.loads(l)
            except ValueError: continue
            if gate(r.get('name')) and r.get('ev')=='Hold': holds.append((ts(r['t0']),r['clone'],r['name'],r['pid']))
def q(v,p): v=sorted(v); return v[min(len(v)-1,int(p*len(v)))] if v else 0
def f(v): return f'{len(v)} builds {sum(v):.0f} s (median {st.median(v):.0f}, p90 {q(v,.9):.0f}, max {max(v):.0f})' if v else '0 builds'
out={}
for w,a,b in WIN:
    a,b=ts(a),ts(b); h=(b-a)/3600
    print(f'\n== {w}: {h:.1f} h')
    G=[r for r in P if gate(r['name']) and a<=ts(r['t0'])<b]
    ok=[r for r in G if r['code']==0]
    print(' phase lines',len(G),'ended not 0:',len(G)-len(ok))
    B=[r for r in ok if cls(r['clone'])=='builder' and ts(r['t1'])-ts(r['t0'])<3600]  # two builds the machine's halt of 2026-12-22 09:00-12:01Z ran through are left out
    sec=lambda r:ts(r['t1'])-ts(r['t0'])
    print(' BUILDERS',f([sec(r) for r in B]))
    # wait for a slot: phase start to its Hold
    W=[]
    for r in B:
        m=[x[0] for x in holds if x[1]==r['clone'] and x[2]==r['name'] and ts(r['t0'])-900<=x[0]<=ts(r['t1'])]
        if m: W.append(max(m)-ts(r['t0']))
    if W: print('  hold less phase start: n',len(W),'median %.1f min %.1f max %.1f'%(st.median(W),min(W),max(W)))
    print(' OTHER TREES',f([sec(r) for r in ok if cls(r['clone'])=='other']))
    for n in sorted({r['name'] for r in B}|{x[2] for x in asks if a<=x[0]<b and cls(x[1])=='builder'}):
        A=collections.Counter(x[3] for x in asks if a<=x[0]<b and x[2]==n and cls(x[1])=='builder')
        print(f'   {n:18}',f([sec(r) for r in B if r['name']==n]),'| asks',dict(A))
    T=collections.defaultdict(list)
    for r in B:T[(r['clone'],r.get('task'))].append(sec(r))
    print('  tasks (tree, task):',len(T),'seconds a task: mean %.0f'%(sum(map(sum,T.values()))/max(1,len(T))),'median %.0f'%(st.median(map(sum,T.values())) if T else 0))
    M=collections.defaultdict(list)
    for r in B:M[r.get('make')or'-'].append(sec(r))
    print('  by make:',', '.join(f'{k} {len(v)}/{sum(v):.0f}s' for k,v in sorted(M.items(),key=lambda x:-sum(x[1]))[:9]))
    kk=collections.Counter((r.get('kept_why')or '-')[:60] for r in B);print('  kept_why',kk.most_common(6))
    # shared copies: the l7r-tools phase holding a built l7r-gate ask, its start to that ask
    S=[]
    L=[r for r in P if r['name']=='l7r-tools']
    for x in asks:
        if a<=x[0]<b and x[3]=='built' and cls(x[1])=='src':
            m=[ts(r['t0']) for r in L if ts(r['t0'])<=x[0]<=ts(r['t1'])+5]
            if m:S.append(x[0]-max(m))
            else:S.append(None)
    print(' SHARED',f([s for s in S if s is not None]),'no phase:',S.count(None))
