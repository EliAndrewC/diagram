# The same orders scored by what a saving is likely to have been, not by what its filer said: for each task a true saving is drawn
# from the 33 (said, came) pairs of its band of said saving. The order sees only what was said.
import warnings; warnings.filterwarnings('ignore')
import random,sys,collections,statistics as st
import replay as r
T=r.T; pairs=[tuple(map(float,l.split()[1:])) for l in open('said_came.tsv')]
band=lambda w:0 if w<20 else 1 if w<60 else 2
came={b:[c for a,c in pairs if band(a)==b] for b in range(3)}
MEAS={'S2277':1,'S2278':1}   # counted minutes, not guesses: kept as said
ids=[i for i in T if T[i]['text']]
def wait(f): return {i:(r.F(min(f.get(i,r.T1),r.T1))-r.F(T[i]['f']))/r.N*100/r.DAY for i in T}
def coarse(x): return 0 if not x['text'] else [10,40,120][band(x['text'])]
for x in T.values(): x['coarse']=coarse(x)
U=lambda u:(lambda x,t:0)
def presumed(u,by=True):
    def key(x,t):
        w=x['text'] or (u if x['bug'] and x['sev']!='D' else 0)
        return (0 if x['block'] else 1 if x['gm'] else 2,-w/(x['guess'] if by else 1),x['n'])
    return key
def stable_random(seed):
    rn=random.Random(seed); o={i:rn.random() for i in T}; return lambda x,t:(0 if x['block'] else 1,o[x['id']])
pol={'what happened':None,'order that stands':r.stands(),'number alone':lambda x,t:(0 if x['block'] else 1,x['n']),'chance':stable_random(3),
 'saving by cost':r.score(),'saving alone':r.score(by=False),'three bands by cost':r.score('coarse'),'three bands, no cost':r.score('coarse',by=False),
 'saving by cost, header only':r.score('said'),'+age .1':r.score(age=.1),'+age .02':r.score(age=.02),'B first, then saving':r.score(sever={'B':99}),
 'B first, bands, no cost':r.score('coarse',by=False,sever={'B':99}),'bugs C presumed 5':presumed(5),'bugs C presumed 20':presumed(20)}
fins={}
for n,k in pol.items():
    fins[n]=({i:r.R[i]['done'] if 'done'in r.R[i] else r.T1 for i in T if T[i]['start']},{}) if k is None else r.run(k)[::-1]
W={n:wait(f[0]) for n,f in fins.items()}
rn=random.Random(5)
def table(ids,title,truth):
    D=[]
    for _ in range(2000):
        k=rn.choices(ids,k=len(ids)); D.append([(i,truth(i)) for i in k])
    print('\n'+title); base=[sum(W['order that stands'][i]*w for i,w in d) for d in D]
    for n in pol:
        v=[sum(W[n][i]*w for i,w in d) for d in D]; q=sorted(100*(a/b-1) for a,b in zip(v,base))
        print('%-30s G1 %6.0f  against the order that stands %+5.0f%% (%+.0f..%+.0f)'%(n,st.mean(v),st.median(q),q[100],q[1900]))
draw=lambda i:T[i]['text'] if i in MEAS else rn.choice(came[band(T[i]['text'])])
if __name__=='__main__':
    table(ids,'A. truth drawn from what came; S2277 and S2278 as counted',draw)
    rest=[i for i in ids if i not in r.TEXT]; table(rest,'B. the same without the six read from their text',draw)
    allb=ids+[i for i in T if T[i]['bug'] and T[i]['sev']!='D' and not T[i]['text']]
    for u in(1,3,5,10): table(allb,f'C. as A, and each bug that happened truly saves {u} min/day',lambda i:draw(i) if T[i]['text'] else u)
    # inflation: one filer in five says five times its guess
    for x in T.values(): x['inf']=x['text']*(5 if rn.random()<.2 else 1)
    for n,k in(('inflated, saving by cost',r.score('inf')),('inflated, saving alone',r.score('inf',by=False))): W[n]=wait(r.run(k)[1]); pol[n]=k
    for x in T.values(): x['ib']=[10,40,120][band(x['inf'])] if x['inf'] else 0
    W['inflated, three bands']=wait(r.run(r.score('ib',by=False))[1]); pol['inflated, three bands']=1
    table(ids,'D. as A, one in five inflated five times',draw)
    print('\nharm of what happened, by task: minutes lost while waiting in the window, as said')
    v=sorted(((W['what happened'][i]*T[i]['text']*r.N/100,i) for i in ids),reverse=True)
    print(round(sum(a for a,_ in v)),[(i,round(a),r.F(min(fins['what happened'][0].get(i,r.T1),r.T1))-r.F(T[i]['f'])) for a,i in v[:14]])
    print('median wait to start, tasks finished:'); 
    act={i:x['start'] for i,x in T.items() if x['start']}
    for g,t in(('blocking',lambda x:x['block']),('saving 20+',lambda x:x['text']>=20),('saving under 20',lambda x:0<x['text']<20),('bug B',lambda x:x['sev']=='B'),('bug C',lambda x:x['sev']=='C'),('bug D',lambda x:x['sev']=='D'),('rest',lambda x:not x['text'] and not x['bug'])):
        s=[x for x in T.values() if t(x)]; w=sorted(r.F(act.get(x['id'],r.T1))-r.F(x['f']) for x in s)
        print(' ',g,len(s),'median',st.median(w),'never started',sum(not x['start'] for x in s),'minutes of builders',round(sum(x['cost'] for x in s if x['start'])))
