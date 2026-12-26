# The window's builds replayed under each policy, places AND tokens: policies.py <extract.json> [t46]
# `t46`: 497 T46's telling, every wide build or check that compiled one crate told short (its record: 907 of 939).
# A build holds its first token to its end and grows by further ones while none waits for a first, as slot/pool.rs does. Its work is the
# token-seconds it had in the window: at each of the sampler's looks (10 s) the rustc then live over the builds then running, at least one,
# at most what a build of its size can use. `today` is the check on the model: its waits beside the observed ones. LEFT OUT: the spells of
# 18:21Z to 19:25Z and 20:40Z to 21:20Z, 497 T12's stuck launchers holding tokens nobody built on (builds of 455 to 955 s). GUESSES: the most rustc a build uses (k);
# no slowdown charged for memory or cores; arrivals as observed, though a builder that waits less asks its next build sooner.
import json,sys
import bisect
from datetime import datetime
X=json.load(open(sys.argv[1])); P=lambda x: datetime.fromisoformat(x).timestamp()
OUT=[(P('2026-12-19T18:00+00:00'),P('2026-12-19T19:25+00:00')),(P('2026-12-19T20:40+00:00'),P('2026-12-19T21:20+00:00'))]
ALL=X['jobs']; S=X['samples']; ST=[x[0] for x in S]
for j in ALL:
    if j[3]=='tool-build' and j[7]=='diagram': j[2]='crit'
if 't46' in sys.argv:
    for j in ALL:
        if j[2]=='wide' and j[3] in('build','check') and j[4]==1: j[2]='lane'
J=[j for j in ALL if not any(j[0]<B and j[6]+j[1]>A for A,B in OUT)]
live=[0]*len(S)
for j in ALL:
    for i in range(bisect.bisect_left(ST,j[6]),bisect.bisect_right(ST,j[6]+j[1])): live[i]+=1
def par(j,k): return k if j[4] is None or j[4]>3 else min(k,2) if j[4]>1 else 1
def works(k):
    out=[]
    for j in J:
        p=par(j,k); r=range(bisect.bisect_left(ST,j[6]),bisect.bisect_right(ST,j[6]+j[1])); v=[max(1,min(p,S[i][1]/max(1,live[i]))) for i in r]
        out.append(j[1]*(sum(v)/len(v) if v else 1))
    return out
# places: wide places (None: none); common, own, reserve: the tokens' split; borrow: growth tokens may come from the lane's own and the
# reserve too while nobody entitled to them waits; freeze: one build waiting for a first token stops every build's growth, as the one
# `token-want` mark does; short: a short build is served first among those waiting for a first common token
def run(k,places,common,own=2,reserve=2,borrow=False,short=True,lanes=2,freeze=False):
    W=works(k); wait=[0]*len(J); end=[0]*len(J); act={}; q=[]; i=0; t=J[0][0]; used=0.0; over={}
    while i<len(J) or q or act:
        while i<len(J) and J[i][0]<=t+1e-9: q.append(i); i+=1
        q.sort(key=lambda x:(J[x][2]!='crit',J[x][2]!='lane' if short else 0,J[x][0])); left=[]
        firsts={'wide':0,'lane':0,'crit':0}; held={'common':0,'own':0,'res':0}; pl={'wide':0,'lane':0}
        for x in act.values(): held[x['tok']]+=1; pl[x['place']]=pl.get(x['place'],0)+1
        for x in q:
            c=J[x][2]; place='crit' if c=='crit' else 'lane' if c=='lane' and pl['lane']<lanes else 'wide' if places is None or pl['wide']<places else None
            tok=None
            if place:
                if c=='crit': tok='res' if held['res']<reserve else 'common' if held['common']<common else 'own' if held['own']<own else None
                elif held['common']<common: tok='common'
                elif c=='lane' and held['own']<own: tok='own'
            if not tok: left.append(x); continue
            held[tok]+=1; pl[place]=pl.get(place,0)+1; act[x]={'w':W[x],'tok':tok,'place':place,'r':1.0}; wait[x]=t-J[x][0]
        q=left
        # growth: the free tokens shared evenly among builds that can use more; critical ones reach every token
        for x in act: act[x]['r']=1.0
        stop=freeze and any(places is None or pl['wide']<places or J[x][2]!='wide' for x in q)
        free=common-held['common']; spare=own-held['own']+reserve-held['res']; hung=[] if stop else [x for x in act if par(J[x],k)>1]
        crit=[x for x in hung if J[x][2]=='crit']; rest=[x for x in hung if J[x][2]!='crit']
        for group,n in ((crit,spare+free),(rest,None)):
            if n is None: n=free+(spare if borrow else 0) if not crit else max(0,free+(spare if borrow else 0)-sum(act[x]['r']-1 for x in crit))
            g=list(group)
            while g and n>1e-9:
                s=n/len(g); full=[x for x in g if par(J[x],k)-act[x]['r']<=s]
                if not full:
                    for x in g: act[x]['r']+=s
                    break
                for x in full: n-=par(J[x],k)-act[x]['r']; act[x]['r']=par(J[x],k); g.remove(x)
        nxt=min([t+a['w']/a['r'] for a in act.values()]+([J[i][0]] if i<len(J) else [])); dt=nxt-t; tot=sum(a['r'] for a in act.values()); used+=tot*dt
        b=round(tot); over[b]=over.get(b,0)+dt; t=nxt
        for x in list(act):
            act[x]['w']-=act[x]['r']*dt
            if act[x]['w']<=1e-6: end[x]=t; del act[x]
    f=lambda c:[x for x in range(len(J)) if J[x][2]==c]; T=sum(over.values())
    m=lambda v:sum(v)/60
    s=sorted(end[x]-J[x][0] for x in f('lane')); w=sorted(end[x]-J[x][0] for x in f('wide'))
    return 'wait wide %5.0f lane %4.0f crit %4.0f min | arrival to done, wide %5.0f min (p50 %4.0f p90 %4.0f s) lane %4.0f (p90 %4.0f) crit %4.0f | rustc mean %.1f, at 7+ %4.1f%% of the time'%(m(wait[x] for x in f('wide')),m(wait[x] for x in f('lane')),m(wait[x] for x in f('crit')),sum(w)/60,w[len(w)//2],w[int(.9*len(w))],sum(s)/60,s[int(.9*len(s))],m(end[x]-J[x][0] for x in f('crit')),used/T,100*sum(v for b,v in over.items() if b>=7)/T)
h=(J[-1][0]-J[0][0])/3600
print('%.1f h; observed wait: wide %.0f, lane %.0f, crit %.0f min'%((h,)+tuple(sum(j[5] for j in J if j[2]==c)/60 for c in('wide','lane','crit'))))
for k in (2,4,6):
    print('a build uses at most',k,'rustc at once')
    for name,a in (('today: 4 places, 2+2+4 tokens',dict(places=4,common=4,freeze=True)),
        ('no places, nothing else changed',dict(places=None,common=4,freeze=True)),
        ('places, long and short alike, borrow',dict(places=4,common=4,borrow=True,short=False)),
        ('5 places, 2+2+5 tokens',dict(places=5,common=5,freeze=True)),
        ('4 places, 2+2+4, borrowing',dict(places=4,common=4,borrow=True)),
        ('3 places, 2+2+4, borrowing',dict(places=3,common=4,borrow=True)),
        ('no places, 2+2+4, borrowing',dict(places=None,common=4,borrow=True)),
        ('no places, 2+1+5, borrowing',dict(places=None,common=5,own=1,borrow=True)),
        ('the same, short not first',dict(places=None,common=5,own=1,borrow=True,short=False)),
        ('no places, 2+0+6, borrowing',dict(places=None,common=6,own=0,borrow=True)),
        ('no places, 1+2+5, borrowing',dict(places=None,common=5,reserve=1,borrow=True)),
        ('no places, 1+1+6, borrowing',dict(places=None,common=6,own=1,reserve=1,borrow=True)),
        ('no places, 2+2+5 (9), borrowing',dict(places=None,common=5,borrow=True))): print('  %-38s'%name,run(k,**a))
