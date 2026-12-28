import json
N=json.load(open('/tmp/standalone-s2632-passed-new.json'));O=json.load(open('/tmp/standalone-s2632-passed-old.json'));Q=json.load(open('/tmp/standalone-s2632-passed.json'))
print(len(N),'old',sum(bool(x['outside']) for x in O),'new',sum(bool(x['outside']) for x in N))
seen=set()
for n,o,q in zip(N,O,Q):
    if n['outside']!=o['outside'] and q['command'] not in seen: seen.add(q['command']); print('DIFF',n['utc'],q['feature'],q['task'],q['tree'][-8:],o['outside'],'->',n['outside'],'|',q['command'][:900].replace('\n',' / '))
