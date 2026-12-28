import json,glob,hashlib,collections,sys
def drawn(of,i): return int(hashlib.sha256(f'lot 2022: {of} {i}'.encode()).hexdigest()[:12],16)%5==0
T=collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-plan-reviews/*.json'):
    try:r=json.load(open(f))
    except Exception: continue
    of=f.split('/')[-1].split('-')[0]
    for x in r.get('rule_rounds') or []: T[(of,x['task'])].append(x)
A,B=[],[]
for (of,i),rows in sorted(T.items()):
    b=[x for x in rows if x.get('blocked')]
    if not b or drawn(of,i): continue
    ids={j for x in b for j in x['blocked']}
    lo=[y for x in b for y in (x.get('left_out') or [])]
    if not ids<={'Attempts'}: A.append((of,i,rows))
    elif not lo: B.append((of,i,rows))
if __name__=='__main__':
    for n,L in(('RULE',A),('ATT',B)):
        print(n,len(L))
        for of,i,rows in L: print(of,i,[(x['reviewed'][5:],x.get('blocked')) for x in rows],rows[-1].get('rule','')[:110])
