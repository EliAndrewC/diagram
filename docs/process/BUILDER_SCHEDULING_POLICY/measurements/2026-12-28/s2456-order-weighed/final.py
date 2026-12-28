# The candidate whole, then each part taken off it or added to it alone. Truth as in truth.py; u: what a bug that happened truly saves.
import warnings; warnings.filterwarnings('ignore')
import random,statistics as st
import replay as r
from truth import T,ids,came,band,MEAS,wait
def order(b=True,pres=5,theory=True,cost=False,age=0,exact=False,gm=True,meas=False,tok=0,header=False,bands=1):
    def key(x,t):
        w=x['said'] if header and not (header=='two' and x['id'] in MEAS) else x['text']
        if not exact and w: w=(40 if bands==1 else [20,20,120][band(w)] if bands==2 else [10,40,120][band(w)])
        if not w and x['bug'] and (x['sev']!='D' or not theory): w=pres
        if tok and x['bug'] and x['tok']: w+=tok
        if meas and x['meas']: w+=meas
        if age: w+=age*(r.F(t)-r.F(x['f']))/100
        g=0 if x['block'] else 1 if gm and x['gm'] else 2 if b and x['sev']=='B' else 3
        return (g,-w/(x['guess'] if cost else 1),x['n'])
    return key
pol={'the candidate':order(),'the order that stands':r.stands(),'three bands':order(bands=3),'two bands':order(bands=2),'savings alone':order(b=False,pres=0,gm=False),'savings + the GM names':order(b=False,pres=0),'savings + a bug presumed 5':order(b=False,gm=False),'savings + serious bugs first':order(pres=0,gm=False),'only S2277, S2278 asked':order(header='two'),'off: serious bugs first':order(b=False),'off: a bug presumed 5':order(pres=0),'off: theoretical bugs at 0':order(theory=False),
 'off: savings asked of all':order(header=True),'off: what the GM names first':order(gm=False),'on: exact saving, not bands':order(exact=True),'on: divided by cost':order(cost=True),
 'on: age, 1 a 100 tasks':order(age=1),'on: age, 5 a 100 tasks':order(age=5),'on: age, 20 a 100 tasks':order(age=20),'on: measurements +20':order(meas=20),'on: tokens +10':order(tok=10),'presumed 2':order(pres=2),'presumed 15':order(pres=15)}
if __name__!="__main__": pol={k:pol[k] for k in list(pol)[:2]}
res={n:r.run(k) for n,k in pol.items()}; W={n:wait(f) for n,(s,f) in res.items()}; rn=random.Random(9)
draw=lambda i:T[i]['text'] if i in MEAS else rn.choice(came[band(T[i]['text'])])
allb=ids+[i for i in T if T[i]['bug'] and T[i]['sev']!='D' and not T[i]['text']]
out={n:[] for n in pol}
flat=[c for v in came.values() for c in v]
for u,dr in((0,draw),(1,draw),(5,draw),(1,lambda i:rn.choice(flat))) if __name__=="__main__" else ():
    D=[[(i,dr(i) if T[i]['text'] else u) for i in rn.choices(allb,k=len(allb))] for _ in range(1000)]
    base=[sum(W['the candidate'][i]*w for i,w in d) for d in D]
    for n in pol:
        v=[sum(W[n][i]*w for i,w in d) for d in D]; q=sorted(100*(a/b-1) for a,b in zip(v,base)); out[n].append('%5.0f %+4.0f%% (%+.0f..%+.0f)'%(st.mean(v),st.median(q),q[50],q[950]))
print('%-32s %-24s %-24s %-24s %-24s %s'%('order','bugs truly save 0','1 min/day','5 min/day','1, said tells nothing','serious bugs wait: middle, longest, not started'))
for n in pol if __name__=="__main__" else ():
    s=res[n][0]; old=sum(1 for i,x in T.items() if i not in s and x['sev']=='C')
    print('%-32s %-24s %-24s %-24s %-24s %s; bugs C not started %d'%(n,*out[n],r.g2(s)[:3],old))
