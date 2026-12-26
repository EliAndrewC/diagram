# the notices (no forced turn): did the reader's next turn do what the notice asks?
import json,glob,collections
A,B='2026-12-15','2026-12-25'
Q=[('ledger-owed: ','ledger-owed: the passes',lambda c:any('ledger-owed' in x for x in c)),
('arbiter owed','ARBITER OWED',lambda c:any('arbiter' in x for x in c)),
('batching','BATCHING NOTICE',lambda c:len(c)>1),('wake-calls','WAKE NOTICE',lambda c:len(c)>1),
('last-run','last-run: not run again',lambda c:any('/last-run/' in x or 'LAST_RUN_OK' in x for x in c)),
('memwatch','MEMGUARD at',lambda c:False),('blocked-fetch attempts','attempts: ',lambda c:False)]
R={q[0]:[0,0,0,0,collections.Counter()] for q in Q};seen=set();base=[0,0]
for f in glob.glob('/tmp/494-t15-ev?.jsonl'):
    for l in open(f):
        e=json.loads(l)
        if e['uuid'] in seen or not A<=e['ts'][:10]<B: continue
        seen.add(e['uuid'])
        if e['k']!='context': continue
        hit=False
        for n,w,fn in Q:
            if w in e['text'][:3000]:
                hit=True; c=e.get('ncalls') or []
                R[n][0]+=1; R[n][1]+=bool(fn(c)); R[n][2]+=('Nothing of yours was killed' in e['text']); R[n][4][e['text'][:400]]+=1
        if not hit and e['event']=='PreToolUse': base[0]+=1; base[1]+=len(e.get('ncalls') or [])>1
for n,r in R.items(): print(n,'fired',r[0],'acted next turn',r[1],f"{r[1]/max(1,r[0]):.1%}",'said nothing of yours',r[2],'distinct texts',len(r[4]))
print('other PreToolUse notices, next turn with 2+ calls',base, base[1]/base[0])
