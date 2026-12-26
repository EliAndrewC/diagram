import collections,re,json,os,glob,statistics as S
exec(open('/tmp/501-t58-w/list.py').read().split("c=collections")[0])
idx=json.load(open('/tmp/501-t58-w/idx.json'))
PH=collections.defaultdict(list)
for p in glob.glob(C+'/l7r-events/*.jsonl'):
    for v in rd(p):
        if v.get('ev')=='Phase' and v.get('t0') and v.get('t1') and '/b' in v.get('clone',''): PH[v['clone']].append((T(v['t0']),T(v['t1']),v['step'],v.get('make','')))
COST=[('slot wait',{'slot-wait'}),('tool build',{'tool-build'}),('coverage',{'cover-build','cover-run'}),('lint',{'lint','lint-fix'}),('compile',{'build'}),('dependents check',{'check'}),('test',{'test','suite','guard-cases'})]
def calls(p):
    op={};out=[];agents={}
    for v in rd(p):
        m=v.get('message') or {};c=m.get('content')
        if not isinstance(c,list) or not v.get('timestamp'):continue
        t=T(v['timestamp'])
        for x in c:
            if x.get('type')=='tool_use': op[x['id']]=(t,x['name'],json.dumps(x['input']))
            elif x.get('type')=='tool_result' and x['tool_use_id'] in op:
                a=op.pop(x['tool_use_id']); out.append((a[0],t,a[1],a[2]))
    return out
def outer(n,i):
    if n=='Agent' or 'wait-reply' in i: return 'review'
    if 'builder-done' in i: return 'hand-in'
    if re.search(r'make [^;|&]*(builder-checks|crate-checks|rust-test|guard-messages|lint-fix|hooks-test|closing-checks|static)',i): return 'checks'
    if re.search(r'make [^;|&]*(plan-delta|decide|claims-triage|claims-owed|plan-section|spec-lint)',i): return 'plan tools'
    if re.search(r'sleep \d|tail --pid|tail -f',i) or n in('TaskOutput','Monitor'): return 'waiting on a background run'
    if re.search(r'make [^;|&]*(task-add|builder-brief)',i): return 'filing (task-add)'
    if re.search(r'l7r-gate|cargo |make ',i): return 'other make/gate runs'
    if n in('Edit','Write','NotebookEdit'): return 'edits'
    return 'reads, git, other'
rows=[]
for r,vs in R.items():
    b=[v for v in vs if v['event']=='brief'];e=[v for v in vs if v['event'] in('done','moot','withdrawn')]
    if not b or not e: continue
    tree=b[-1]['tree'];t0=T(b[0]['utc']);t1=T(e[0]['utc'])
    if t1<=t0: continue
    tr=sorted({p:(f,p) for f,p,x in idx if f<t1 and f>=t0-30 and (re.search(r'\b'+r+r'\b',x) and tree in x)}.values())
    n=int(t1-t0)+1
    lab=[None]*n
    def put(a,z,l,arr):
        for s in range(max(0,int(a-t0)),min(n,int(z-t0)+1)): arr[s]=l
    cs=[]
    for f,p in tr:
        cs+=calls(p)
    o=[None]*n
    first=min([f for f,p in tr],default=t1); last=t0
    for f,p in tr:
        ts=[T(v['timestamp']) for v in rd(p) if v.get('timestamp')]
        put(min(ts),max(ts),'model',o); last=max(last,max(ts))
    nr=0
    for a,z,nm,i in cs: put(a,z,outer(nm,i),o)
    inn=[None]*n
    for nme,steps in reversed(COST):
        for a,z,s,mk in PH[tree]:
            if s in steps and z>t0 and a<t1 and s!='prewarm': put(a,z,nme,inn)
    acc=collections.Counter()
    for sec,(x,y) in enumerate(zip(o,inn)):
        x=x or ('launch' if t0+sec<first else 'no builder: after its last' if t0+sec>last else 'no builder: between two')
        if x=='hand-in' : acc['hand-in: '+(y or 'other')]+=1
        elif x=='checks': acc['checks: '+(y or 'other')]+=1
        elif x in('plan tools','other make/gate runs','waiting on a background run','filing (task-add)','reads, git, other','review') and y: acc[x+': '+y]+=1
        else: acc[x]+=1
    rounds=sum(1 for c in cs if c[2]=='Agent')
    k=kind.get(r,{}); ty=k.get('kind','?')+'/'+('check' if str(k.get('batch','')).startswith('check') else 'lane')
    rows.append(dict(long=sorted([(round((z-a)/60,1),outer(nm,i),i[:260]) for a,z,nm,i in cs if z-a>90],reverse=True)[:12],files=[p for f,p in tr],r=r,type=ty,why=k.get('why'),end=e[0]['event'],utc=b[0]['utc'],queue=(t0-T(k['utc']))/60 if k else None,min=n/60,tr=len(tr),reviews=rounds,briefs=len(b),units=k.get('units',[]),commit=e[0].get('commit'),acc={a:v/60 for a,v in acc.items()}))
json.dump(rows,open('rows.json','w'))
