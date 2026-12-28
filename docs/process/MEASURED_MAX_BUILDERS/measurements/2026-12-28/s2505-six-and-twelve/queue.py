# how many builds wait for a first compile slot at each moment, from the slot-wait lines' starts and ends; further waits beside
import json,glob,os,sys,datetime as D,collections as C
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00')).timestamp()
now=D.datetime.now(D.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
W=[('12 builders, 10 slots','2026-12-28T10:00:00Z','2026-12-28T15:00:00Z'),('6, 7 slots','2026-12-28T18:20:00Z','2026-12-28T19:36:00Z'),('12, 7 slots','2026-12-28T19:59:00Z','2026-12-28T20:57:00Z'),('6, 7 slots, later','2026-12-28T21:00:00Z','2026-12-28T22:26:00Z'),('6, 9 slots','2026-12-28T22:27:00Z',now)]
S=set();keys=C.Counter();F=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    if os.path.getmtime(f)<P(W[0][1]): continue
    for l in open(f,errors='ignore'):
        if '"Phase"' not in l: continue
        if '"slot-wait"' in l:
            d=json.loads(l); S.add((P(d['t0']),P(d['t1']),d.get('line'),d.get('run')))
        elif 'further' in l or 'short_of' in l:
            d=json.loads(l)
            if d.get('t0','')>'2026-12-28T10': keys.update(k for k in d if 'further' in k or 'short' in k); F.append(d)
for n,a,b in W:
    a,b=P(a),P(b); 
    if b-a<60: continue
    E=[]
    for s,e,ln,_ in S:
        s,e=max(s,a),min(e,b)
        if e>s: E+=[(s,1),(e,-1)]
    E.sort(); t=a;q=0;H=C.Counter()
    for x,dq in E: H[q]+=x-t; t=x; q+=dq
    H[q]+=b-t; T=b-a; cum=0;out=[]
    for k in range(0,max(H)+1): out.append(f'{k}: {100*H[k]/T:.0f}%')
    print(n,f'({T/60:.0f} min)','waiting at once',', '.join(out),'| mean',round(sum(k*v for k,v in H.items())/T,2))
    x=[d for d in F if a<=P(d['t0'])<b]; 
    if x and keys: k=keys.most_common(1)[0][0]; print('    short of a further slot:',len(x),'builds;',k,round(sum(float(d.get(k) or 0) for d in x)/60/(T/3600)),'min/h')
print(keys)
