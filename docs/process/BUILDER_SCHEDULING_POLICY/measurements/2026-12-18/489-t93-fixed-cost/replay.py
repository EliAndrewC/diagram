"""The tables: the fixed steps against the work by landed size, then the replay of batching. Reads sessions.jsonl, landed.jsonl, opened.json, the lane and pool logs."""
import json,os,re,collections,statistics as st
from datetime import datetime
R=os.path.dirname(os.path.abspath(__file__)); T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
rd=lambda n:[json.loads(l) for l in open(R+'/'+n)]
S=rd('sessions.jsonl'); H=rd('landed.jsonl'); O=json.load(open(R+'/opened.json'))
med=lambda v:st.median(v) if v else float('nan')
def q(v,p): v=sorted(v); return v[int(p*(len(v)-1))] if v else float('nan')
FIX=('brief','plan','checks','file','handin'); ALL=FIX+('read','work','rework','idle')
by=collections.defaultdict(list)
for s in S:
    for t in s['tasks'].split(','): by[s['feature'],t].append(s)
price=lambda v:(v[0]+2*v[1]+.1*v[2]+5*v[3])/1e6 # input 1, 1-hour cache write 2, cache read 0.1, output 5
rows=[]; lost=0; lostat=[]; used=set()
for h in sorted((h for h in H if 'repair_of' not in h and h.get('handed_in')),key=lambda h:h['utc']):
    f,ts=h['detail'].split(' ')[:2]; ts=ts.split(',')+[x.split(':')[-1] for x in h.get('also') or []]; t=T(h['utc'])
    ss=[]; 
    for x in ts:
        for s in by[f,x]:
            if s['t0']<=t and s['file'] not in used and s not in ss: ss.append(s)
    if not any(s['tree']==h['tree'] and s['t0']<=t<=s['t1']+120 for s in ss): lost+=1; lostat.append(h['utc']); continue
    used|={s['file'] for s in ss}
    k=[f+' '+x for x in ts]; line=' '.join(O[x][1] for x in k if x in O)
    sec=collections.Counter(); turns=collections.Counter(); tk=collections.Counter(); pr=collections.Counter()
    for s in ss:
        for p,v in s['sec'].items(): sec[p]+=v/60
        for p,v in s['turns'].items(): turns[p]+=v
        for p,v in s['toks'].items(): tk[p]+=sum(v)/1e6
        tk['plan']+=sum(s['sub'])/1e6; pr['plan']+=price(s['sub'])
        for p,v in s['toks'].items(): pr[p]+=price(v)
    chk=[r[2]/60 for s in ss for r in s['runs'] if r[0]=='checks']
    last=max(ss,key=lambda s:s['t0'])
    m=re.search(r'\[kind: ([a-z]+)/',line)
    rows.append(dict(k=k,n=len(ts),f=f,utc=t,t0=min(s['t0'] for s in ss),open=max([T(O[x][0]) for x in k if x in O] or [0]),sec=sec,turns=turns,tk=tk,pr=pr,ss=len(ss),
      size=h['lines']['src']+h['lines']['test']+h['lines']['doc'],code=h['lines']['src']+h['lines']['test'],crates=set(h['crates']),files=set(h['files']),kind=last['kind'],
      tag=m.group(1) if m else 'untagged',ctx=max(s['ctx'] for s in ss),first=last['first'] or 0,base=last['brief_ctx'] or 0,commit=h['commit'],chk=chk,line=line))
print('hand-ins by a brief (no lane repair) %d, no builder transcript left %d, measured %d; holding several tasks %d'%(len(rows)+lost,lost,len(rows),sum(r['n']>1 for r in rows)))
one=[r for r in rows if r['n']==1 and r['kind']=='fix']
def table(title,groups):
    print('\n## '+title+'\n\n| group | tasks | '+' | '.join(FIX)+' | fixed | read+work | rework | all min | fixed % | turns fixed/all | M tokens fixed/all |\n|'+'---|'*14)
    for g,v in groups:
        if not v: continue
        fx=[sum(r['sec'][p] for p in FIX) for r in v]; al=[sum(r['sec'].values()) for r in v]
        print('| %s | %d | %s | %.1f | %.1f | %.1f | %.1f | %.0f%% | %d/%d | %.2f/%.2f |'%(g,len(v),' | '.join('%.1f'%med([r['sec'][p] for r in v]) for p in FIX),med(fx),med([r['sec']['read']+r['sec']['work'] for r in v]),med([r['sec']['rework'] for r in v]),med(al),100*sum(fx)/sum(al),
          med([sum(r['turns'][p] for p in FIX) for r in v]),med([sum(r['turns'].values()) for r in v]),med([sum(r['tk'][p] for p in FIX) for r in v]),med([sum(r['tk'].values()) for r in v])))
B=[(0,50),(51,150),(151,300),(301,600),(601,10**9)]
table('Minutes a task by lines landed (medians; specs, ledgers and refs left out)',[('%d-%s'%(a,b if b<10**9 else 'up'),[r for r in one if a<=r['size']<=b]) for a,b in B]+[('all',one)])
table('By kind tag',[(g,[r for r in one if r['tag']==g]) for g in sorted({r['tag'] for r in one})])
table('By the number of tasks in the hand-in',[('1',one)]+[('2-3',[r for r in rows if r['n'] in(2,3) and r['kind']=='fix']),('4+',[r for r in rows if r['n']>3])])
print('\nCheck commands a task: median %.0f; the longest one %.1f min of %.1f in all (medians)'%(med([len(r['chk']) for r in one]),med([max(r['chk'],default=0) for r in one]),med([sum(r['chk']) for r in one])))
print('Checks min by crates touched:',{n:(sum(len(r['crates'])==n for r in one),round(med([r['sec']['checks'] for r in one if len(r['crates'])==n]),1)) for n in range(6)})
# what the kind tag says of the size, the only size known before the work
for g in('local','docs','mechanism','structural','speed','untagged'):
    v=[r['size'] for r in one if r['tag']==g]
    if v: print('size by tag %s: n %d median %d p90 %d, at most 150 lines %.0f%%'%(g,len(v),med(v),q(v,.9),100*sum(x<=150 for x in v)/len(v)))
# the lane: ejections a change
com={r['commit']:r for r in rows}; ej=collections.defaultdict(list); snap=[];moved={}
for l in open('/diagram/.git/l7r-lane/lane.jsonl'):
    r=json.loads(l)
    if r['utc']<'2026-12-09': continue
    if r['event']=='eject' and r['change'] in com: ej[r['change']].append(r)
    if r['event']=='snapshot': snap.append(r)
    if r['event'] in('moved','run') and r.get('tier')=='check' and r.get('id'): moved[r['id']]=r.get('minutes') or 0
red=lambda v:'%d of %d (%.0f%%)'%(sum(r['commit'] in ej for r in v),len(v),100*sum(r['commit'] in ej for r in v)/max(1,len(v)))
print('\nput back by the lane: one task %s; several %s; by size'%(red(one),red([r for r in rows if r['n']>1])),{'%d-%d'%(a,b):red([r for r in one if a<=r['size']<=b]) for a,b in B})
g=collections.defaultdict(list)
for s in snap:
    if s['id'] in moved: g[min(len(s['changes']),6)].append(moved[s['id']])
print('correctness tier minutes a snapshot by its changes (6 = 6 or more):',{k:(len(v),round(med(v),1)) for k,v in sorted(g.items())})
# held trees, for the waits
P=[json.loads(l) for l in open('/diagram/.git/builder-pool.log') if l.startswith('{')]; held={}; spans=[]
for r in P:
    if r['utc']<'2026-12-08': continue
    if r['event']=='take': held[r['tree']]=(T(r['utc']),r['detail'])
    elif r['event'] in('release','hand-release') and r.get('tree') in held: a,d=held.pop(r['tree']); spans.append((a,T(r['utc']),d))
own={}
for r in rows:
    for k in r['k']: own[k]=r
cap=[(T(x['utc']),x['builders']) for x in P if x.get('builders')]; import bisect
edges=sorted({a for a,b,d in spans}|{b for a,b,d in spans}); nheld=[]; ev=sorted([(a,1) for a,b,d in spans]+[(b,-1) for a,b,d in spans]); i=n=0
for e in edges:
    while i<len(ev) and ev[i][0]<=e: n+=ev[i][1]; i+=1
    nheld.append(n)
capt=[c[0] for c in cap]
def free(a,b):
    "seconds of a..b with fewer trees held than the builder count"
    i=max(0,bisect.bisect_right(edges,a)-1); w=0
    while i<len(edges) and edges[i]<b:
        x=max(a,edges[i]); y=min(b,edges[i+1] if i+1<len(edges) else b); c=cap[max(0,bisect.bisect_right(capt,x)-1)][1]
        if nheld[i]<c: w+=max(0,y-x)
        i+=1
    return w
def overlapwait(r):
    """minutes r, open, could not start because a held tree's task shared a crate, its last such spell running up to r's start"""
    t=r['t0']; w=0
    for _ in range(50):
        c=[a for a,b,d in spans if b>=t-300 and a<t-300 and any((own.get(d.split(' ')[0]+' '+x) or {}).get('crates',set())&r['crates'] and own[d.split(' ')[0]+' '+x] is not r for x in d.split(' ')[-1].split(','))]
        if not c: break
        n=max(min(c),r['open']); w+=free(n,t)
        if n>=t or n==r['open']: break
        t=n
    return w/60
TOPS=('rust/','scripts/','tests/','dev/','docs/','specs/','l7r/','pool/','research/','.claude/','.specify/')
MK=set(re.findall(r'^([a-z][a-z-]*):',open(R+'/../../../../../../Makefile').read(),re.M))
def touches(r):
    "policy/bundle.rs touches(), its mechanism test read as the kind tag and its GM quotations left out"
    if r['tag'] in('mechanism','structural'): return set()
    w=[x.strip("()`'\",;:.[]") for x in r['line'].split()]; ps={x for x in w if x.startswith(TOPS)}; mk={b for a,b in zip(w,w[1:]) if a=='make' and b in MK}
    if len(ps)>1 or len(mk)>1: return set()
    out={'make '+m for m in mk}
    for x in ps: m=re.match(r'(rust/.*?)/(src|tests)(/|$)',x); out.add(m.group(1) if m else x)
    return out
def replay(limit,share,most,gap,tags=None):
    pool=[r for r in one if r['size']<=limit and (tags is None or r['tag'] in tags) and (share!='line' or touches(r))]; left=set(range(len(pool))); out=[]
    order=sorted(left,key=lambda i:pool[i]['t0'])
    for i in order:
        if i not in left: continue
        left.discard(i); a=pool[i]; grp=[a]
        for j in order:
            if len(grp)==most: break
            b=pool[j]
            if j in left and b['f']==a['f'] and b['open']<=a['t0'] and b['t0']-a['t0']<=gap*3600 and (a['crates']&b['crates'] if share=='crate' else touches(a)&touches(b) if share=='line' else a['files']&b['files']): grp.append(b); left.discard(j)
        if len(grp)>1: out.append(grp)
    return pool,out
def saving(g):
    """low: the brief and the hand-in of every task but the first. high: also its plan step, and checks at the group's longest alone"""
    low=sum(r['sec']['brief']+r['sec']['handin'] for r in g[1:]); hi=low+sum(r['sec']['plan'] for r in g[1:])*.5+sum(r['sec']['checks'] for r in g)-max(r['sec']['checks'] for r in g)
    tl=sum(r['pr']['brief']+r['pr']['handin'] for r in g[1:]); th=tl+sum(r['pr']['plan'] for r in g[1:])*.5+sum(r['pr']['checks'] for r in g)-max(r['pr']['checks'] for r in g)
    carry=0; c=0
    for a,b in zip(g,g[1:]):
        c+=max(0,a['ctx']-a['base']); carry+=c*(b['turns']['read']+b['turns']['work']+b['turns']['plan'])*.1/1e6
    ctx=g[0]['base']+sum(max(0,r['ctx']-r['base']) for r in g)
    return low,hi,tl,th,carry,ctx
days=(max(r['utc'] for r in rows)-min(r['t0'] for r in rows))/86400; tot=sum(sum(r['sec'].values()) for r in one)
print('\n## The replay (%.1f days, %.0f h of one-task builders)\n\n| small is | joined by | at most | within h | small tasks | groups | tasks in them | saved h low-high | of all builder time | M input-token equivalents saved low-high | added by the carried context | context median / p90 k | over 300k | overlap wait ended h |\n|'%(days,tot/60)+'---|'*14)
for limit,share,most,gap,tags in [(150,'crate',2,1e9,None),(150,'crate',3,1e9,None),(150,'crate',3,4,None),(150,'file',3,1e9,None),(300,'crate',3,1e9,None),(50,'crate',3,1e9,None),(10**9,'crate',3,1e9,('local','docs')),(10**9,'file',3,1e9,('local','docs')),(10**9,'line',3,1e9,None)]:
    pool,G=replay(limit,share,most,gap,tags); v=[saving(g) for g in G]
    if not v: continue
    s=[sum(x[i] for x in v) for i in range(5)]
    w=sum(overlapwait(r) for g in G for r in g[1:] if r['crates'])/60
    print('| %s | %s | %d | %s | %d | %d | %d | %.1f-%.1f | %.1f-%.1f%% | %.1f-%.1f | %.1f | %.0f / %.0f | %d of %d | %.1f |'%('tag '+'/'.join(tags) if tags else '<=%d lines'%limit,share,most,'any' if gap>1e8 else gap,len(pool),len(G),sum(map(len,G)),s[0]/60,s[1]/60,100*s[0]/tot,100*s[1]/tot,s[2],s[3],s[4],med([x[5] for x in v])/1e3,q([x[5] for x in v],.9)/1e3,sum(x[5]>3e5 for x in v),len(v),w))
print('\nhand-ins holding several tasks, measured:')
for r in rows:
    if r['n']>1: print(' ',r['k'],r['kind'],'lines',r['size'],'min %.0f'%sum(r['sec'].values()),'fixed %.0f'%sum(r['sec'][p] for p in FIX),'ctx %dk'%(r['ctx']/1e3),'sessions',r['ss'],'put back' if r['commit'] in ej else '')

# the risk side
done=collections.defaultdict(list)
for h in H:
    if h.get('repair_of'): done[h['repair_of']].append(T(h['utc']))
back=[]
for c,v in ej.items():
    for e in v:
        n=[t for t in done.get(e.get('repair'),[]) if t>T(e['utc'])]
        if n: back.append((min(n)-T(e['utc']))/60)
print('\nput back to handed in again: %d of %d followed, median %.0f min, p90 %.0f'%(len(back),sum(map(len,ej.values())),med(back),q(back,.9)))
why=collections.Counter(e.get('why') for v in ej.values() for e in v); print('why put back',dict(why))
print('window: first measured builder',datetime.utcfromtimestamp(min(r['t0'] for r in rows)),'hand-ins lost by day',dict(collections.Counter(u[:10] for u in lostat)))
hand={h['commit'] for h in H}; g=collections.defaultdict(list)
for s in snap:
    n=sum(c in hand for c in s['changes'])
    if s['id'] in moved and n: g[min(n,4)].append(moved[s['id']])
print('tier minutes by the hand-ins in the snapshot (4 = 4 or more): n, median, sum',{k:(len(v),round(med(v),1),round(sum(v))) for k,v in sorted(g.items())})
print('context at the end over 300k: %d of %d one-task; median %.0fk'%(sum(r['ctx']>3e5 for r in one),len(one),med([r['ctx'] for r in one])/1e3))
# the conclusion's test: every fixed step of every task but the first saved whole, and what a put-back would cost the mates
print('\nThe most batching could save, every fixed step of each later task saved whole:')
for limit in(50,150,300):
    pool,G=replay(limit,'crate',3,1e9); m=sum(sum(r['sec'][p] for p in FIX) for g in G for r in g[1:])/60; pt=sum(sum(r['pr'][p] for p in FIX) for g in G for r in g[1:]); add=sum(saving(g)[4] for g in G)
    later=sum(len(g)-1 for g in G); mates=sum((r['commit'] in ej)*(len(g)-1) for g in G for r in g)
    print('  <=%d lines: %.1f h (%.1f%%), %.1f M token equivalents against %.1f added; %d hand-ins fewer, %.1f h of the correctness tier at %.1f min each; %d mates put back with another, %.1f h at the median return'%(limit,m,100*m*60/tot,pt,add,later,later*2720/460/60,2720/460,mates,mates*med(back)/60))
print('All one-task builders: token equivalents %.0f M; repeat check commands (all but the longest) %.0f h of %.0f h'%(sum(sum(r['pr'].values()) for r in one),sum(sum(r['chk'])-max(r['chk'],default=0) for r in one)/60,sum(r['sec']['checks'] for r in one)/60))
bt=[r for r in one if touches(r)]; print("the standing rule's 'small' by the task line: %d tasks, median %d lines landed, %.0f%% at most 150"%(len(bt),med([r['size'] for r in bt]),100*sum(r['size']<=150 for r in bt)/len(bt)))
# what the several-task hand-ins are, and the per-task table the record keeps
several=[h for h in H if len(h['detail'].split(' ')[-1].split(','))>1 or h.get('also')]
print('\nhand-ins since 2026-12-09 holding several tasks: %d - the lane\'s own batch repairs %d, one task with absorbed ones (ALSO=) %d, briefed as a bundle %d'%(len(several),sum('repair_of' in h for h in several),sum('repair_of' not in h and bool(h.get('also')) for h in several),sum('repair_of' not in h and not h.get('also') for h in several)))
b={r['detail'] for r in P if r['event']=='brief' and r['utc']>='2026-12-09' and r.get('kind')!='fixup' and not r.get('repair') and ',' in r['detail'].split(' ')[-1]}
print('bundles briefed since 2026-12-09 (no lane repair):',sorted(b))
with open(R+'/tasks.tsv','w') as o:
    o.write('handed_in\ttasks\tkind\ttag\tlines\tcrates\tsessions\t'+'\t'.join(ALL)+'\tmax_context\tput_back\tcommit\n')
    for r in rows: o.write('\t'.join(map(str,[datetime.utcfromtimestamp(r['utc']).strftime('%Y-%m-%dT%H:%MZ'),','.join(r['k']),r['kind'],r['tag'],r['size'],len(r['crates']),r['ss']]+['%.1f'%r['sec'][p] for p in ALL]+[r['ctx'],int(r['commit'] in ej),r['commit'][:10]]))+'\n')
