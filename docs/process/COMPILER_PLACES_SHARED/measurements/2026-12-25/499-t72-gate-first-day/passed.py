# what the others lost: earlier-come waits a gate build passed, and the seconds of builds that ran beside one against the same build's usual
import math
exec(open('windows.py').read().split("for n,(a,b) in wins.items():")[0])
def order(n,a,b):
    a,b=T(a),T(b); g=[d['w'] for d in TB if a<=d['a']<b and d['name']=='l7r-gate' and d['w']]
    p=[(x,w) for x in g for w in W if w['clone']!=x['clone'] and w['for']!='l7r-gate' and w['a']<x['a'] and w['b']>x['b']]
    later=[(x,w) for x in g for w in W if w['clone']!=x['clone'] and w['for']!='l7r-gate' and w['a']>x['a'] and w['b']<x['b']]
    print(n,'gate waits',len(g),'| earlier-come waits passed',len(p),'by',len({id(x) for x,_ in p}),'gate builds, their wait left at that moment',round(sum(w['b']-x['b'] for x,w in p)),'s, distinct waits',len({id(w) for _,w in p}),'| later-come waits served before it',len(later))
for n in wins: order(n,*wins[n])
key=lambda d:(d['step'],d.get('name') or tuple(d.get('crates') or ()))
def beside(n,a,b):
    a,b=T(a),T(b); I=[d for d in C if a<=d['a']<b and d['code']==0 and dur(d)>=2]
    G=[d for d in TB if d['name']=='l7r-gate' and d['b']>a and d['a']<b]
    U=[d for d in TB if d['name']!='l7r-gate' and d['b']>a and d['a']<b]
    by=collections.defaultdict(list)
    for d in I: by[key(d)].append(math.log(dur(d)))
    on,off=[],[]
    for d in I:
        if d['step']=='tool-build' and d['name']=='l7r-gate' or len(by[key(d)])<4: continue
        f=lambda S:sum(max(0,min(d['b'],o['b'])-max(d['a'],o['a'])) for o in S if o['clone']!=d['clone'])/dur(d)
        r=math.log(dur(d))-st.median(by[key(d)])
        if f(G)>=.5: on.append(r)
        elif f(U)>=.5: off.append(r)
    m=lambda x:'n %d, geometric mean %.2f of its usual, median %.2f'%(len(x),math.exp(st.mean(x)),math.exp(st.median(x))) if x else 'none'
    print(n,'\n  half or more beside a gate build:',m(on),'\n  beside another tool build instead:',m(off))
    import random; random.seed(1)
    if on and off:
        z=sorted(math.exp(st.mean(random.choices(on,k=len(on)))-st.mean(random.choices(off,k=len(off)))) for _ in range(2000)); print('  ratio %.2f, 90%% range %.2f to %.2f'%(math.exp(st.mean(on)-st.mean(off)),z[100],z[1900]))
for n in wins: beside(n,*wins[n])
# area programs beside gate builds, long ones alone (told wide)
a,b=map(T,wins['trial, gate builds ran 02:03-15:21'])
for k,f in (('l7r-gate',lambda x:x=='l7r-gate'),('area, told wide',lambda x:x.startswith('l7r-gate-'))):
    s=[d for d in TB if a<=d['a']<b and f(d['name']) and d.get('wide')]; line(k+' wait',[dur(d['w']) if d['w'] else 0 for d in s])
line('l7r-gate wait before, told wide',[dur(d['w']) if d['w'] else 0 for d in TB if d['name']=='l7r-gate' and d.get('wide') and T('2026-12-20T02:03:12')<=d['a']<T('2026-12-20T15:21:00')])
a=T('2026-12-24T02:43:35')
line('other long builds wait, kept tools',[dur(w) for w in W if w['a']>=a and w['for']!='l7r-gate' and w.get('wide')])
print('area builds after the split 05:57Z to 02:43Z 12-24:',sum(1 for d in TB if d['name'].startswith('l7r-gate-') and T('2026-12-21T05:57:20')<=d['a']<a),'whole',sum(1 for d in TB if d['name']=='l7r-gate' and T('2026-12-21T05:57:20')<=d['a']<a))
