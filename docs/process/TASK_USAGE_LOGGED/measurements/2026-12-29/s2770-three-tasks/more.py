import json,re,collections as C,statistics as st
import os; W=os.environ['OUT']+'/'
R=[json.loads(l) for l in open(W+'runs.jsonl')]; by={r['f']:r for r in R}
T=json.load(open(W+'tasks.json')); tot=sum(t[0] for t in T)
B=[(t[1],by[f]) for t in T for f in t[8] if by[f]['who']=='builder']
# 1 starts that ended before building, all builders of the day before 04:30Z
print('== ended before building, every builder begun since 12-28T04:30Z')
D=[r for r in R if r['who']=='builder' and r['task'] and r['t0']>='2026-12-28T04:30']
dt=sum(r['price'] for r in R if r['t0']>='2026-12-28T04:30')/1e3
print('day k',round(dt),'builders',len(D),round(sum(r['price'] for r in D)/1e3))
E=[r for r in D if re.search(r'stopped before building|already built|before building',r['last'][:700],re.I)]
print(len(E),round(sum(r['price'] for r in E)/1e3))
for r in sorted(E,key=lambda r:r['t0']): print(' ',r['t0'][5:16],r['task'][:2],round(r['price']/1e3),r['n'],re.sub(r'\s+',' ',r['last'])[:230])
print('== cap'); K=[r for r in D if max(s[1] for s in r['seq'])>=300000]; print(len(K),round(sum(r['price'] for r in K)/1e3),C.Counter(r['task'][0] for r in K),'of',C.Counter(r['task'][0] for r in D))
def first(r):
    for i,s in enumerate(r['seq']):
        for c in s[4]:
            if (c[0]=='editing' and re.search(r'rust/|scripts/|docs/|tests/|\.settings|\.claude|write\(',c[2]) and not re.search(r'/tmp/\S+\.(py|sh)',c[2][:120])) or c[1] in('Edit',): return i
    return None
print('== context at the first edit, evening tasks, by price')
g=C.defaultdict(list)
for k,r in B:
    i=first(r)
    if i is None: continue
    c=r['seq'][i][1]; g[min(c//50000*50,200)].append((r['price']/1e3,sum(s[3] for s in r['seq'][:i])/1e3,max(s[1] for s in r['seq'])/1e3))
for a in sorted(g): x=g[a]; print(a,len(x),'middle price',round(st.median(z[0] for z in x)),'before edit',round(st.median(z[1] for z in x)),'sum',round(sum(z[0] for z in x)),'peak',round(st.median(z[2] for z in x)),'cap',sum(z[2]>=300 for z in x))
print('== turns that only waited'); n=w=0; f=C.Counter()
for k,r in B:
    for s in r['seq']:
        if s[4] and all(c[0] in('checks and tests','hand-in','plan review','guard messages','make decide') for c in s[4]) and sum(c[3] for c in s[4])<900: n+=1; w+=s[3]/1e3; f[k]+=s[3]/1e3
print(n,round(w),f'{w/tot:.1%}',f.most_common(5))
print('== failed calls'); n=w=0
for k,r in B:
    a=r['turns'].get('after a refusal',[0,0]); n+=a[0]; w+=a[1]/1e3
print(n,round(w),f'{w/tot:.1%}')
print('== files read, kinds in task files and closed tasks'); q=C.Counter()
for k,r in B:
    s=r['seq'];N=len(s)
    for i in range(N-1):
        g=max(0,s[i+1][1]-s[i][1]-s[i][2]);z=sum(c[3]+40 for c in s[i][4]) or 1
        for c in s[i][4]:
            v=g*(c[3]+40)/z*(2+.05*(N-i-2))/1e3
            if re.search('tool-results/',c[2]): q['a saved output read back']+=v
            if 'tasks/closed' in c[2] or 'specs/closed' in c[2]: q['closed tasks']+=v
            if 'l7r-gate.sh' in c[2] or 'tool-source.sh' in c[2] or 'tool-refresh.sh' in c[2]: q['launcher scripts']+=v
            if 'plan-section' in c[2]: q['plan-section']+=v
            if 'history' in c[2]: q['histories']+=v
            if re.search(r'git (diff|show)',c[2]): q['git diff/show']+=v
            if 'ident.json' in c[2]: q['ident.json']+=v
print({a:(round(b),f'{b/tot:.1%}') for a,b in q.most_common()})
