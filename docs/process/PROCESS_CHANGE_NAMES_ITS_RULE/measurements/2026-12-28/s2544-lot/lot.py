# the lot applied to every task whose rule was judged since the verdicts are kept (all features): what it would have skipped, what let by
import json,glob,hashlib,collections
def drawn(of,i): return int(hashlib.sha256(f'lot 2022: {of} {i}'.encode()).hexdigest()[:12],16)%5==0
T=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-plan-reviews/*.json'):
    try:r=json.load(open(f))
    except Exception: continue
    of=f.split('/')[-1].split('-')[0]
    for x in r.get('rule_rounds') or []: T[(of,x['task'])].append(x)
c=collections.Counter()
for (of,i),rows in T.items():
    b=[x for x in rows if x.get('blocked')]
    if not b: k='never blocked'
    else:
        ids={j for x in b for j in x['blocked']}
        lo=[y for x in b for y in (x.get('left_out') or [])]
        if ids<={'Attempts'}:
            am=any((y.get('asks_more') if isinstance(y,dict) else y) for y in lo)
            k='attempts, asks more' if am else 'attempts, asks nothing more' if lo else 'attempts, not said'
        else: k='other: rule, reasons, no rule'
    c[(k,'drawn' if drawn(of,i) else 'passed over')]+=1
    c[('rounds','drawn' if drawn(of,i) else 'passed over')]+=len(rows)
for k in sorted(c): print(k,c[k])
print(len(T))
for of,i in [('999','T01'),('999','T02'),('standalone','S1'),('standalone','S2'),('standalone','S3'),('999','T03')]: print(of,i,drawn(of,i))
