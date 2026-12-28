# The queue of standalone tasks, 2026-12-25T22:00Z to 12-28T14:34Z, worked again in other orders with the same builder minutes.
import json,re,math,random,bisect,statistics as st,collections,sys
from datetime import datetime,timedelta
from sev import sev
R=json.load(open('rows.json')); PR=json.load(open('prio.json'))
T0='2026-12-25T22:00:00Z'; T1='2026-12-28T14:34:00Z'; DAY=240
TEXT={'S2277':326,'S2278':395,'S2274':8.5,'S2275':3.3,'S2409':90,'S2417':74}  # minutes a day read from the filing text by hand
def said(x):
    m=re.match(r'([\d.]+) min',x['benefit'] or '') or re.search(r'\[benefit: ([\d.]+) min',x['title']); return float(m[1]) if m else 0.
def cost(x):
    if 'min' not in x: return None
    return x['min'] if x['min']<=240 else x['tok']/1e6/0.202
done=sorted(x['done'] for x in R.values() if 'done' in x)
F=lambda t:bisect.bisect(done,t)
K=collections.defaultdict(list)
for x in R.values():
    if 'done' in x and cost(x): K[x['kind']].append(cost(x))
KM={k:st.median(v) for k,v in K.items()}; ALL=st.median(sum(K.values(),[]))
T={}
for i,x in R.items():
    if x['filed']>T1 or x.get('start','9')<T0: continue
    if 'start' not in x and not x.get('open'): continue            # closed with no builder: no work of the queue
    ti=x['title']
    if 'start' not in x and ('/map' in (x['kind'] or '') or 'Research' in (x['type'] or '') or 'Map' in (x['type'] or '')): continue  # held kinds
    w=said(x); text=max(w,TEXT.get(i,0)); g=KM.get(x['kind'],ALL)
    T[i]=dict(id=i,n=int(i[1:]),f=max(x['filed'],T0),filed=x['filed'],start=x.get('start') if x.get('start','9')<=T1 else None,
      light=bool(x.get('light')) if 'start' in x else (x['kind'] or '').startswith('docs'),cost=cost(x) or g,guess=g,said=w,text=text,
      block=x['blocking']=='yes' or '[blocking]' in ti,det=x['detection']=='yes' or '[detection]' in ti,bug=x['bugfix']=='yes' or '[bugfix]' in ti,
      perf='Speed-up' in (x['type'] or '') or '[perf]' in ti,meas=(x['type'] or '').split(',')[0]=='Measurement',
      gm=bool(re.search(r"the GM,? [^'\"]{0,60}['\"]|priority of the GM",ti)),tok='token' in ti,waits=re.findall(r'S\d+',x['waits-on'] or ''))
    T[i]['sev']=sev(ti) if T[i]['bug'] else ''
import calendar
sec=lambda t:calendar.timegm(datetime.strptime(t,'%Y-%m-%dT%H:%M:%SZ').timetuple())
iso=lambda s:datetime.utcfromtimestamp(s).strftime('%Y-%m-%dT%H:%M:%SZ')
P=[(u,l) for u,_,l in PR]
def plist(t):
    k=bisect.bisect([u for u,_ in P],t)-1
    return {s.split()[-1]:i for i,s in enumerate(P[k][1] or [])} if k>=0 else {}
LISTS={}
def stands(uselist=True):
    def key(x,t):
        pl=LISTS.setdefault(t,plist(t)) if uselist else {}
        c=0 if x['block'] else 1 if x['id'] in pl else 2 if x['det'] else 3 if x['meas'] else 4 if x['perf'] and x['said']>=5 else 5 if x['bug'] else 6 if x['perf'] else 7
        return (c,pl.get(x['id'],0) if c==1 else -x['said'] if c in(4,6) else 0,x['n'])
    return key
def score(v='text',by=True,age=0,typ=None,sever=None,gm=True,tok=0,theory=False,newest=False,div=None):
    def key(x,t):
        w=x[v]/DAY*100                                   # minutes saved for 100 tasks finished
        s=w/(x['guess'] if by else 30)
        if sever and x['bug']: s+=sever.get(x['sev'],0)
        if typ: s+=typ(x)
        if tok and x['tok'] and x['bug']: s+=tok
        if age: s+=age*(F(t)-F(x['f']))/100
        last=1 if theory and x['bug'] and x['sev']=='D' else 0
        return (0 if x['block'] else 1 if gm and x['gm'] else 2,last,-s,x['n'])
    return key
def run(key,items=None):
    items=items or T; start={}; fin={}
    for light in(False,True):
        ev=sorted((x['start'],x['cost']) for x in items.values() if x['light']==light and x['start'])
        pool=[x for x in items.values() if x['light']==light]; credit=0.
        for t,c in ev:
            credit+=c
            while credit>0:
                free=[x for x in pool if x['id'] not in start and x['f']<=t and all(w not in items or fin.get(w,'9')<=t for w in x['waits'])]
                if not free: break
                x=min(free,key=lambda x:key(x,t)); start[x['id']]=t; fin[x['id']]=iso(sec(t)+x['cost']*60); credit-=x['cost']
    return start,fin
N=F(T1)-F(T0)
def g1(fin,truth='text',mult=None,items=None):
    s=0
    for i,x in (items or T).items():
        if x[truth]: s+=x[truth]/DAY*(mult[i] if mult else 1)*(F(min(fin.get(i,T1),T1))-F(x['f']))
    return s/N*100
def g2(start,cls='B'):
    v=sorted((F(start.get(i,T1))-F(x['f']),i not in start) for i,x in T.items() if x['sev']==cls)
    return st.median(a for a,_ in v),v[-1][0],sum(b for _,b in v),len(v)
if __name__=='__main__':
    print('tasks',len(T),'started',sum(bool(x['start']) for x in T.values()),'finished in the window',N,'with a saving said',sum(x['said']>0 for x in T.values()),'by text too',sum(x['text']>0 for x in T.values()))
    act={i:x['start'] for i,x in T.items() if x['start']}; af={i:R[i]['done'] if 'done'in R[i] else T1 for i in act}
    typ=lambda x:{'det':3,'meas':2}.get('det' if x['det'] else 'meas' if x['meas'] else '',0)
    pol=[('what happened',None),('order that stands',stands()),('  without the priority list',stands(False)),('number alone',lambda x,t:(0 if x['block'] else 1,x['n'])),
     ('newest first',lambda x,t:(0 if x['block'] else 1,-x['n'])),
     ('saving by cost',score()),('saving by cost, GM words not first',score(gm=False)),('saving alone',score(by=False)),('saving by cost, header only',score('said')),
     ('+age .1',score(age=.1)),('+age .3',score(age=.3)),('+age 1',score(age=1)),('+type',score(typ=typ)),
     ('+severity B first',score(sever={'B':99,'C':0,'D':0})),('+severity B .5',score(sever={'B':.5})),('+severity B 1',score(sever={'B':1})),('+tokens .5',score(tok=.5)),('+theoretical last',score(theory=True)),
     ('B first, theoretical last',score(sever={'B':99},theory=True))]
    random.seed(7)
    base=None; out=[]
    for n,k in pol:
        s,f=(act,af) if k is None else run(k); out.append((n,s,f))
    b=[o for o in out if o[0]=='saving by cost'][0]
    ids=[i for i in T if T[i]['text']]
    draws=[random.choices(ids,k=len(ids)) for _ in range(2000)]
    def per(f): return {i:T[i]['text']/DAY*(F(min(f.get(i,T1),T1))-F(T[i]['f']))/N*100 for i in ids}
    pb=per(b[2])
    print('%-36s %8s %7s  %-14s %s'%('order','G1','v base','90% range','bugs B: middle, longest, never, of | S2277 S2278 wait | done'))
    for n,s,f in out:
        p=per(f); d=sorted((sum(p[i]-pb[i] for i in k)/max(1e-9,sum(pb[i] for i in k))) for k in draws)
        w=[F(s.get(i,T1))-F(T[i]['f']) if i in s else '-' for i in('S2277','S2278')]
        print('%-36s %8.0f %+6.0f%%  %+4.0f..%+4.0f%%   %s %s %d'%(n,sum(p.values()),100*(sum(p.values())/sum(pb.values())-1),100*d[100],100*d[1900],g2(s),w,sum(v<=T1 for v in f.values())))
