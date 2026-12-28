# results.md's figures of the week: prices and reds of the hand-ins, and how far neighboring stretches stand apart by each way of reading them.
import json,re,sys,statistics as st,datetime as d,subprocess
G='/diagram/.git/'
P={'claude-opus':(4,5,.2,20),'claude-sonnet':(2,2.5,.1,10),'claude-haiku':(.1,.125,.01,.5),'claude-fable-5-2':(8,10,.2,40),'claude-fable':(10,12.5,.25,50)}
ts=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
def price(r):
    s=0
    for p in (r['parts'] if isinstance(r.get('parts'),list) else []):
        t=p['tokens'];m=p.get('model','')
        q=next((v for k,v in P.items() if m.startswith(k)),P['claude-opus'])
        s+=(t['fresh']*q[0]+t['cache_write']*q[1]+t['cache_read']*q[2]+t['output']*q[3])/1e6
    return s
tasks={}
for l in open(G+'l7r-events/usage/usage.jsonl'):
    r=json.loads(l)
    if not r.get('tasks') or not r.get('parts'):continue
    k=(r.get('feature'),tuple(r['tasks']))
    a=tasks.setdefault(k,[None,0,0,r.get('for')])
    if 'after' in r:a[2]+=price(r)
    else:
        a[0]=ts(r['utc']);a[1]=price(r);a[2]=0
done=[]
for l in open(G+'builder-pool.log',errors='replace'):
    if '"event":"done"' in l:
        try:done.append(json.loads(l))
        except:pass
print('done',len(done),done[-1])
ej=[json.loads(l) for l in open(G+'l7r-lane/lane.jsonl') if '"event":"eject"' in l]
ej=[e for e in ej if e['why'] in('red','with') or 1]
dc={x.get('commit'):ts(x['utc']) for x in done if x.get('commit')}
red=[e for e in ej if e['why']=='red' and e['utc']>'2026-12-20']
hit=[(ts(e['utc'])-dc[e['change']])/60 for e in red if e['change'] in dc]
print('red ejects',len(red),'matched to hand-in',len(hit),'lag min',sorted(round(x) for x in hit))
print('unmatched',[(e['utc'],e['change'][:8],e.get('batch')) for e in red if e['change'] not in dc][:12])
import collections
now=max(a[0] for a in tasks.values() if a[0])
wk=[(k,a) for k,a in tasks.items() if a[0] and a[0]>now-7*86400 and not a[3]]
v=[a[1]+a[2] for k,a in wk]
print('tasks',len(v),'zero',sum(x==0 for x in v),'mean',st.mean(v),'median',st.median(v),'after share',sum(a[2] for _,a in wk)/sum(v))
print('q',[round(x,2) for x in st.quantiles(v,n=10)])
print('keys sample',[k for k,_ in wk[:6]])
print('=====')
names=collections.Counter(re.sub(r'\d+$','',x['tree'].split('/')[-1]) for x in done);print(names)
def key(x):
    p=x.get('detail','').split(' ',1); return (p[0],tuple(re.split(r'[ ,]+',p[1]))) if len(p)>1 else None
w=[x for x in done if ts(x['utc'])>now-7*86400]
J=[];miss=[]
redc={e['change']:ts(e['utc']) for e in red}
shas=[x['commit'] for x in w if x.get('commit')]
o=subprocess.run(['git','-C','/diagram','show','--ignore-missing','--no-renames','--name-only','--format=commit %H']+shas,capture_output=True,text=True,errors='replace').stdout
comp=set();c=''
for l in o.splitlines():
    if l.startswith('commit '):c=l[7:]
    elif l.endswith('.rs') or l.endswith('Cargo.toml') or l.endswith('Cargo.lock'):comp.add(c)
for x in w:
    a=tasks.get(key(x)); 
    pr=a[1]+a[2] if a and a[0] and a[1]+a[2]>0 else None
    if pr is None: miss.append(x['detail'])
    light=re.sub(r'\d+$','',x['tree'].split('/')[-1]) not in('b',)
    J.append((ts(x['utc']),pr,'C' if x['commit'] in comp and not light else 'D',x['commit'] in redc))
print('handins',len(J),'unpriced',len(miss),miss[:15])
for k in 'CD':
    v=[j[1] for j in J if j[2]==k and j[1]]
    print(k,len(v),'mean %.2f median %.2f'%(st.mean(v),st.median(v)),'red',sum(j[3] for j in J if j[2]==k))
usual={k:st.median([j[1] for j in J if j[2]==k and j[1]]) for k in 'CD'}
umean={k:st.mean([j[1] for j in J if j[2]==k and j[1]]) for k in 'CD'}
def near(H,f,few=8):
    t=now-7*86400;m=[]
    while t+H*3600<=now:
        s=[j for j in J if t<=j[0]<t+H*3600]
        m.append(f(s) if len(s)>=few else None);t+=H*3600
    ps=[(b-a) for a,b in zip(m,m[1:]) if a is not None and b is not None]
    lv=st.mean([x for x in m if x is not None])
    return '%dh n=%d level %.2f 1.96rms %.2f = %.0f%%; past 20%%: %d up'%(H,len(ps),lv,1.96*(sum(p*p for p in ps)/len(ps))**.5,100*1.96*(sum(p*p for p in ps)/len(ps))**.5/lv,sum(p>=.2*lv for p in ps))
fs={'median all':lambda s:st.median([j[1] for j in s if j[1]] or [0]),'mean all':lambda s:st.mean([j[1] for j in s if j[1]] or [0]),
'median compiled':lambda s:st.median([j[1] for j in s if j[1] and j[2]=='C'] or [0]),
'median by kind':lambda s:st.median([j[1]/usual[j[2]] for j in s if j[1]] or [0]),
'mean by kind':lambda s:st.mean([j[1]/umean[j[2]] for j in s if j[1]] or [0]),
'red share %':lambda s:100*sum(j[3] for j in s)/max(1,len(s)),
'red an hour':lambda s:sum(j[3] for j in s)}
for n,f in fs.items():
    for H in(4,8,12): print(n,near(H,f))
print('reds in 4h, neighbors', )
for H in (4,):
    t=now-7*86400;m=[]
    while t+H*3600<=now:
        s=[j for j in J if t<=j[0]<t+H*3600];m.append(100*sum(j[3] for j in s)/len(s) if len(s)>=8 else None);t+=H*3600
    ps=[b-a for a,b in zip(m,m[1:]) if a is not None and b is not None]
    print('reds a hundred 4h, up by 5 or more:',sum(p>=5 for p in ps),'by 3',sum(p>=3 for p in ps),'of',len(ps))
ks=collections.Counter(key(x) for x in w);print('dup keys',sum(n>1 for n in ks.values()),'multi',[x['detail'] for x in w if len(key(x)[1])>1][:4])
print('overall reds a hundred',100*sum(j[3] for j in J)/len(J),len(J))
