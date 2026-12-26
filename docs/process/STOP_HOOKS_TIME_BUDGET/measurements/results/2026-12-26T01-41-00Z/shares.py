# Slow hook runs (past 3 s) beside the memory sampler's pressure and the event logs' calls: shares.py <pressure.tsv>, made as commands.txt says.
import sys,json,glob,os,collections,bisect,datetime as D
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
psi=[l.rstrip('\n').split('\t') for l in open(sys.argv[1])]
psi=[(P(r[0]),float(r[1] or 0),float(r[3] or 0)) for r in psi]; pt=[p[0] for p in psi]
rows=[]
for f in ('stop-timing.1.tsv','stop-timing.tsv'):
    for l in open(os.path.expanduser('~/.claude/guard-log/'+f)):
        r=l.rstrip('\n').split('\t')
        if len(r)<6: continue
        rows.append((P(r[0]),r[1],r[2],float(r[3]),r[4],r[5]))
t0=max(psi[0][0],rows[0][0]); t1=rows[-1][0]
g=[r for r in rows if r[0]>=t0 and '/' not in r[2] and r[2]!='(all)']
def stalled(r):
    a=r[0]-r[3]-1; i=bisect.bisect_left(pt,a); j=bisect.bisect_right(pt,r[0]+11)
    return max([p[1] for p in psi[i:j]] or [0]),max([p[2] for p in psi[i:j]] or [0])
slow=[r for r in g if r[3]>3]
def others(r,bar=1.0):
    return len({(o[4],o[2]) for o in g if o[3]>=bar and o[4]!=r[4] and o[2]!=r[2] and o[0]>=r[0]-r[3] and o[0]-o[3]<=r[0]})
ev=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    if os.path.getmtime(f)<t0: continue
    for l in open(f,errors='replace'):
        if '"ev":"P' not in l and '"ev":"S' not in l: continue
        try: d=json.loads(l)
        except Exception: continue
        try:t=P(d['t'])
        except Exception: continue
        if t>=t0 and d['ev']!='Phase': ev[(d['ev'],d.get('tool',''))]+=1; ev[(d['ev'],'*')]+=1
# share per (event,tool) of unstalled slow runs; tool found by the event log's line of that session nearest the slow row
idx=collections.defaultdict(list); runs=collections.Counter()
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    if os.path.getmtime(f)<t0: continue
    for l in open(f,errors='replace'):
        if '"ev":"P' not in l and '"ev":"S' not in l and '"ev":"U' not in l: continue
        try: d=json.loads(l); t=P(d['t'])
        except Exception: continue
        if t>=t0-60: idx[(d.get('sid'),d['ev'])].append((t,d.get('tool','')))
        if t>=t0: runs[(d['ev'],d.get('tool',''))]+=1
for v in idx.values(): v.sort()
c=collections.defaultdict(lambda:[0,0,0.0,0.0]); miss=0
for r in slow:
    v=idx.get((r[4],r[1]),[]); w=[x for x in v if r[0]-r[3]-3<=x[0]<=r[0]+3]
    if not w and r[1] in('PreToolUse','PostToolUse'): miss+=1; continue
    tool=min(w,key=lambda x:abs(x[0]-r[0]))[1] if w else ''
    s=stalled(r); st=s[0]>=30 or s[1]>=10
    e=c[(r[1],tool,r[2])]; e[0]+=1; e[1]+=(not st); e[2]+=r[3]; e[3]+=0 if st else r[3]
print('tool not found',miss,'stalled',sum(e[0]-e[1] for e in c.values()),'of',sum(e[0] for e in c.values()))
for k,e in sorted(c.items(),key=lambda x:-x[1][1]/max(1,runs[x[0][:2]])):
    n=runs[k[:2]]; print(k,'runs',n,'slow',e[0],'unstalled',e[1],'share %.3f%%'%(100*e[1]/max(1,n)),'secs %.0f unst %.0f'%(e[2],e[3]))
