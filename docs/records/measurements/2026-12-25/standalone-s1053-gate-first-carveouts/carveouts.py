# what the two builds 499 T57's rule leaves ahead of a builder's gate build cost it: the short builds' first places and the critical builds
# reads /tmp/499-t72-logs/rows.json (499 T72's scan.py) and the holds logs beside the build slots, for which place each build took
import json,re,os,sys,statistics as st,collections
from datetime import datetime
T=lambda s:datetime.fromisoformat(s.replace('Z','')+'+00:00').timestamp()
LOGS=sys.argv[1] if len(sys.argv)>1 else os.path.expanduser('~/.cache/l7r-build-slots')
R=[d for d in json.load(open('/tmp/499-t72-logs/rows.json')) if d.get('clone') and not d.get('scratch')]
H=[]
for f in ('holds.1.jsonl','holds.jsonl'):
    for l in open(os.path.join(LOGS,f)):
        try: h=json.loads(l)
        except ValueError: continue
        if h['ev']=='Hold': h['a']=T(h['t0']); H.append(h)
WINS={'before, 12-20 02:09-15:21':('2026-12-20T02:08:54','2026-12-20T15:21:00'),
 'the trial, 12-21 02:03-15:21':('2026-12-21T02:03:12','2026-12-21T15:21:00'),
 'since, 12-24 02:43 to 12-25 13:20':('2026-12-24T02:43:35','2026-12-25T13:20:00')}
COMP=('build','check','lint','lint-fix','prewarm','tool-build','cover-build','guard-cases')
bt=lambda d:re.search(r'/\.worktrees/b\d+$',d['clone'])
key=lambda d:(d['clone'],d['step'],d.get('name') or tuple(d.get('crates') or ()))
by=collections.defaultdict(list)
for h in H: by[key(h)].append(h)
dur=lambda d:d['b']-d['a']
bytree=collections.defaultdict(list)
for h in H: bytree[h['clone']].append(h)
def named(h,make):
    # a run of the correctness tier or of the landing is critical in any place: it takes a wide one where the critical one is held
    if make in ('check-tier','land') or h and h['slot'].startswith('critical'): return 'critical'
    return 'unknown' if not h else 'short' if h['slot'].startswith('small') else 'long'
def kind(d):
    # the hold line of its own step and crates nearest its start; with none, the last one its tree wrote for that make in the
    # half hour before, since a run that keeps its place between builds writes no second line
    c=[h for h in by[key(d)] if -5<=d['a']-h['a']<=900]
    if not c:
        c=[h for h in bytree[d['clone']] if h.get('make')==d.get('make') and h['step']==d['step'] and -5<=d['a']-h['a']<=1800]
    return named(min(c,key=lambda h:abs(d['a']-h['a'])) if c else None,d.get('make'))
def wkind(w):
    # a wait begins as its build's place is taken: the hold line nearest its start
    c=[h for h in bytree[w['clone']] if h.get('make')==w.get('make') and w['a']-5<=h['a']<=w['b']+5]
    return named(min(c,key=lambda h:abs(w['a']-h['a'])) if c else None,w.get('make'))
C=[d for d in R if d['step'] in COMP and dur(d)>0 and (d.get('crates') or d['step']=='tool-build')]
WA=[d for d in R if d['step']=='slot-wait']
lo=min(T(a) for a,_ in WINS.values()); C=[d for d in C if d['b']>lo]; WA=[w for w in WA if w['b']>lo]
byc=collections.defaultdict(list)
for w in WA: byc[w['clone']].append(w); w['kind']=wkind(w)
for d in C:
    c=[w for w in byc[d['clone']] if -1<=d['a']-w['b']<=5]
    d['w']=min(c,key=lambda w:abs(d['a']-w['b'])) if c else None
    d['kind']=kind(d); d['from']=d['a']
    # a cargo call's line opens before its wait: it compiles from the wait's end
    for w in byc[d['clone']]:
        if d['step']!='tool-build' and abs(w['a']-d['a'])<=3 and w['b']<=d['b']+1: d['from']=max(d['from'],min(w['b'],d['b']))
def cover(iv):
    s,e=0,None
    for a,b in sorted(iv):
        if e is None or a>e: s+=b-a; e=b
        elif b>e: s+=b-e; e=b
    return s
clip=lambda x,a,b:(max(x.get('from',x['a']),a),min(x['b'],b))
for n,(a,b) in WINS.items():
    a,b=T(a),T(b)
    G=[d for d in C if a<=d['a']<b and d['step']=='tool-build' and d.get('name')=='l7r-gate' and bt(d)]
    print('\n'+n,'| gate builds',len(G),'| cargo s',round(sum(map(dur,G))),'| kinds of place',dict(collections.Counter(d['kind'] for d in G)))
    waits=[d['w'] for d in G if d['w']]; tot=sum(map(dur,waits)); print(' waited',len(waits),'builds',round(tot),'s')
    for k in ('short','critical','long'):
        s=0; per=[]
        for w in waits:
            o=[clip(x,w['a'],w['b']) for x in WA if x['clone']!=w['clone'] and x['b']>w['a'] and x['a']<w['b'] and x['kind']==k]
            u=cover(o); s+=u; per.append(u)
        print('  while a %s build of another tree waited for its first place too: %d s, %.0f%% of the wait, in %d of %d waits, longest %d s'%(k,s,100*s/tot if tot else 0,sum(x>0 for x in per),len(per),max(per or [0])))
    un=[x for x in WA if any(x['clone']!=w['clone'] and x['b']>w['a'] and x['a']<w['b'] for w in waits)]
    print('  waits overlapping a gate wait: %d, of an unknown kind %d'%(len(un),sum(x['kind']=='unknown' for x in un)))
    sec=collections.Counter(); anyc=0; rows=[]
    for g in G:
        O=[x for x in C if x['clone']!=g['clone'] and x['b']>g['a'] and x['from']<g['b']]; mine=collections.Counter()
        for x in O: p=clip(x,g['a'],g['b']); mine[x['kind']]+=p[1]-p[0]
        sec.update(mine); anyc+=cover([clip(x,g['a'],g['b']) for x in O if x['kind']=='critical'])
        rows.append((mine['critical']/sum(mine.values()) if mine else 0,dur(g)))
    t=sum(sec.values()); cs=sum(map(dur,G))
    print(' compile seconds beside them',round(t),'|',', '.join('%s %d (%.0f%%)'%(k,v,100*v/t) for k,v in sec.most_common()))
    print('  others at once, mean %.1f, critical ones %.1f; a critical build beside for %.0f%% of their cargo seconds'%(t/cs,sec['critical']/cs,100*anyc/cs))
    z=sorted(r for r,_ in rows); m=st.median(z)
    lo_=[d for r,d in rows if r<=m]; hi=[d for r,d in rows if r>m]
    print('  median critical share %.0f%%; gate build s, median: at or below it %d (n %d), above it %d (n %d)'%(100*m,st.median(lo_),len(lo_),st.median(hi) if hi else 0,len(hi)))
