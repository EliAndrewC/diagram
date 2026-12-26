# tree builds of a staging tip's own key: by program, minutes, and what a look at that tip could have done
import json,glob,datetime as D,collections as C
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
tips={}
for l in open('/tmp/501-t73-tips.txt'):
    a,b=l.split(); tips[a]=P(b)
key=C.defaultdict(list)
for n in range(6):
    for l in open(f'/tmp/501-t73-keys.{n}'):
        s,b,k=l.split()
        if s in tips: key[b,k].append(tips[s])
asks=[l.rstrip('\n').split('\t') for l in open('/tmp/501-t73-asks.tsv')]
asks=[a for a in asks if len(a)>4]
ph=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f):
        if '"tool-build"' in l:
            try: v=json.loads(l)
            except Exception: continue
            if v.get('t0','')>='2026-12-20T12': ph.append((v.get('clone'),v.get('name'),P(v['t0']),P(v['t1']),v['code']))
N=C.Counter();M=C.Counter();seen=set()
first={}
for a in asks:
    if a[4]=='built': first.setdefault((a[2],a[3]),(a[0],a[1]))
det=[]
for a in asks:
    t=P(a[0]);
    if a[4] not in('built','unkept') or 'l7r-tools' in a[1]: continue
    m=[p for p in ph if p[0]==a[1] and p[1]==a[2] and abs(p[3]-t)<40]
    mins=(m[0][3]-m[0][2])/60 if m else 0
    k=key.get((a[2],a[3]))
    c='no tip' if not k else ('tip moved after' if min(k)>t else 'tip')
    who=a[1].split('/')[-1]; who='b' if who[0]=='b' else who
    N[a[2],who,c]+=1;M[a[2],who,c]+=mins
    if c=='tip': det.append((round(mins,1),a[0],a[2],a[1].split('/')[-1],round((t-min(k))/60),a[5:7]))
for k in sorted(N): print(*k,N[k],round(M[k],1))
print('\nTIP total', sum(v for k,v in N.items() if k[2]=='tip'), round(sum(v for k,v in M.items() if k[2]=='tip')), 'other', sum(v for k,v in N.items() if k[2]!='tip'), round(sum(v for k,v in M.items() if k[2]!='tip')))
for d in sorted(det,reverse=True)[:40]: print(*d)
# the look's lag: from a tip's move to its three being kept
lag=[]
for a in asks:
    if '/staging/' in a[1] and a[2]=='l7r-rust':
        k=key.get((a[2],a[3])); 
print('\nBY PROGRAM, tip only'); T=C.Counter();TN=C.Counter()
for (b,w,c),v in M.items():
    if c=='tip': T[b]+=v;TN[b]+=N[b,w,c]
for b,v in T.most_common(): print(b,TN[b],round(v,1))
# lag of the look: each tip whose l7r-gate key is new: move -> first store line of it
newk={}
for (b,k),ts in key.items():
    if b in('l7r-gate','l7r-rust','l7r-guard','l7r-gate-checks'):
        newk[b,k]=min(ts)
for b in('l7r-gate','l7r-rust','l7r-guard'):
    L=[]; miss=0
    for (bb,k),t in newk.items():
        if bb!=b: continue
        f=[P(a[0]) for a in asks if a[2]==b and a[3]==k and a[4] in('built','served','waited')]
        if not f: miss+=1
        else: L.append((min(f)-t)/60)
    L.sort(); pos=[x for x in L if x>0]
    print(b,'keys',len(L)+miss,'never kept',miss,'kept before the tip',len(L)-len(pos),'lag min median',round(pos[len(pos)//2],1),'p90',round(pos[int(len(pos)*.9)],1),'max',round(pos[-1],1))
sb=[p for p in ph if p[1]=='l7r-tools']
print('shared refresh builds',len(sb),'min',round(sum(p[3]-p[2] for p in sb)/60), 'failed',sum(p[4]!=0 for p in sb), sorted({p[0] for p in sb}))
