import json,collections,sys
sys.argv=['x','none']
exec(open('blocks.py').read().split("def pr(")[0])
n=collections.Counter();G=[]
for k,rows in sorted(T.items()):
    b=[x for x in rows if x['blocked']]
    if any(x.get('by')=='rule-check' for x in rows): continue
    d=drawn(*k); n['rounds','drawn' if d else 'over']+=sum(x.get('by')=='spec-fidelity' for x in rows); n['tasks','drawn' if d else 'over']+=1
    if not b: continue
    ids={j for x in b for j in x['blocked']}; lo=[y for x in b for y in x.get('left_out') or []]
    g='rule/reason' if not ids<={'Attempts'} else 'attempts more' if any(y.get('asks_more') for y in lo) else 'attempts none' if lo else 'attempts unsaid'
    n[g,'drawn' if d else 'over']+=1
    if g=='attempts more': G.append((k,d))
print(n);print(G)
