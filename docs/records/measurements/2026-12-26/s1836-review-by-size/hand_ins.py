import json,re,subprocess,collections,sys
from datetime import datetime as D
f=lambda s:D.fromisoformat(s.replace('Z','+00:00'))
L=[]
for l in open('/diagram/.git/builder-pool.log'):
    try: L.append(json.loads(l))
    except: pass
P={'week':('2026-12-18T05:00:00Z','2026-12-26T05:00:00Z')}
def q(v,p):
    v=sorted(v);i=(len(v)-1)*p;l=int(i);return round(v[l]+(v[min(l+1,len(v)-1)]-v[l])*(i-l),1)
take={};rows=[]
for e in L:
    t=e.get('tree');v=e['event']
    if v=='take': take[t]=dict(e,ev=[])
    if v=='brief':
        if t not in take or take[t]['detail']!=e['detail']: take[t]=dict(e,ev=[])
        take[t]['kind']=e.get('kind')
    if t in take: take[t]['ev'].append(e)
    if v=='done' and e.get('handed_in') and e.get('commit'): rows.append((e,take.get(t)))
def size(c):
    d=subprocess.run(['git','-C','/diagram','show','--format=','-U0','--no-renames',c,'--','*.rs','*.sh'],capture_output=True,text=True,errors='replace').stdout
    add=rem=0;skip=False;any_=False;intest=None;fn=''
    for l in d.split('\n'):
        if l.startswith('diff --git'):
            fn=l.split(' b/')[-1];any_=True
            skip=bool(re.search(r'(^|/)(tests?|benches)/|tests?\.(rs|sh)$|_test',fn))
        elif l.startswith('@@'):
            m=re.search(r'\+(\d+)',l);start=int(m.group(1));intest=False
            if fn.endswith('.rs') and not skip:
                s=subprocess.run(['git','-C','/diagram','show',c+':'+fn],capture_output=True,text=True,errors='replace').stdout.split('\n')
                k=next((i for i,x in enumerate(s) if x.strip().startswith('#[cfg(test)]')),None)
                intest=k is not None and start>k+1
        elif not skip and not intest and l[:1] in '+-' and not l.startswith(('+++','---')):
            x=l[1:].strip()
            if not x or x.startswith('//') or (fn.endswith('.sh') and x.startswith('#')): continue
            if l[0]=='+':add+=1
            else:rem+=1
    return any_,max(add,rem)
from concurrent.futures import ThreadPoolExecutor
A,B=P['week']; rows=[x for x in rows if A<=x[0]['utc']<B]
print(len(rows),flush=True)
with ThreadPoolExecutor(12) as X: S=list(X.map(lambda x:size(x[0]['commit']),rows))
R=[]
for (e,t),(code,n) in zip(rows,S):
    m=(f(e['utc'])-f(t['utc'])).total_seconds()/60 if t and t['detail']==e['detail'] else None
    R.append(dict(utc=e['utc'],task=e['detail'],commit=e['commit'],code=code,n=n,m=m,tree=e['tree'],take=t and t['utc'],kind=t and t.get('kind')))
json.dump(R,open('/tmp/hand-ins.json','w'))
