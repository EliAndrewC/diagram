# the correctness tier's slot-wait Phase lines over a window, each with the critical builds whose spans overlap it
import json,glob,os,re,collections
from datetime import datetime
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
# usage: day.py [<from> <to>], UTC; S1716's own window where none is given
import sys
A,B=map(T,sys.argv[1:3] or ('2026-12-24T21:16:00Z','2026-12-25T21:36:00Z'))
seen=set();ph=[]
for f in glob.glob('/diagram/.git/l7r-events*/**/*.jsonl',recursive=True):
    if os.path.getmtime(f)<A: continue
    for l in open(f,errors='replace'):
        if '"Phase"' not in l or l in seen: continue
        seen.add(l)
        try: r=json.loads(l); a,b=T(r['t0']),T(r['t1'])
        except Exception: continue
        if b>A and a<B: ph.append((a,b,r))
print('phases',len(ph),collections.Counter(r['step'] for _,_,r in ph).most_common(14))
ws=[p for p in ph if p[2]['step']=='slot-wait']
print('slot-waits by tree',[(k,n,round(sum(b-a for a,b,r in ws if r.get('clone','').split('/')[-1]==k)/60,1)) for k,n in collections.Counter(r.get('clone','').split('/')[-1] for _,_,r in ws).most_common(12)])
tools=[(a,b) for a,b,r in ph if r['step']=='tool-build' and (r.get('name')=='l7r-tools' or 'l7r-tools' in str(r.get('crates')))]
print('refreshes',len(tools),round(sum(b-a for a,b in tools)/60,1),'min')
# first tokens on 0 or 1 (a critical build's, or one lent): token-1/0 marks
P=os.path.expanduser('~/.cache/l7r-build-slots/')
marks=[]
for f in('holds.1.jsonl','holds.jsonl'):
    for l in open(P+f):
        try:r=json.loads(l)
        except: continue
        if r['ev']=='Token' and A-7200<T(r['t0'])<B: marks.append((T(r['t0']),r))
cw=sorted((a,b,r) for a,b,r in ws if r.get('clone','').endswith('/check') and a>=A)
print('tier waits',len(cw),round(sum(b-a for a,b,_ in cw)/60,1),'min; >=60s',sum(b-a>=60 for a,b,_ in cw),'max',max((b-a for a,b,_ in cw),default=0))
g=collections.Counter();m=collections.Counter()
for a,b,r in cw:
    ov=any(x<b and y>a for x,y in tools)
    k='refresh running' if ov else 'no refresh'
    g[k]+=1;m[k]+=b-a
    if b-a>=60:
        first=[x for x in marks if x[1]['token'] in('token-0','token-1') and x[0]<a][-2:]
        print(r['t0'][5:19],round(b-a),k,[(datetime.utcfromtimestamp(t).strftime('%H:%M:%S'),x['clone'].split('/')[-1],x['token'][-1]) for t,x in first])
print(g,{k:round(v/60,1) for k,v in m.items()})
print('--- refresh peaks')
R=[(b-a,r) for a,b,r in ph if r['step']=='tool-build' and r.get('name')=='l7r-tools' and a>=A]
print({k:v for k,v in R[-1][1].items() if k!='crates'})
c=collections.defaultdict(list)
for d,r in R: c[str(r.get('tokens_lent'))].append(d)
for k,v in sorted(c.items()): print('grew by',k,'n',len(v),'min',round(sum(v)/60,1),'median s',round(sorted(v)[len(v)//2]))
# lent place 1 to an ordinary tree and a refresh on 0, during a tier wait
n=s=0
for a,b,r in cw:
    f={x[1]['token']:x[1]['clone'].split('/')[-1] for x in marks if x[0]<a and x[1]['token'] in('token-0','token-1')}
    if f.get('token-1') not in('coordinator','check',None) and f.get('token-0') in('coordinator','check'): n+=1;s+=b-a
print('place 1 last marked by another tree, 0 by a critical:',n,round(s/60,1),'min')
