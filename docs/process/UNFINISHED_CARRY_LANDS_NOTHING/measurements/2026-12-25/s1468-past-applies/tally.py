import json,re,collections
seen={}
for l in open('/tmp/standalone-s1468-res.jsonl'):
    try:r=json.loads(l)
    except: continue
    seen[(r['form'],r.get('commit'),r.get('base'))]=r
def kind(p):
    b=p.rsplit('/',1)[-1]
    if re.match(r'specs/.*/tasks\.md$',p) or re.match(r'specs/open/standalone-tasks/S\d+',p) :return 'tasks'
    if b=='plan-review.json':return 'review-record'
    if p.startswith('specs/') and b=='plan.md':return 'plan'
    if b=='request.md':return 'request'
    if '/archive/' in p or b in('plan-done.md','tasks-done.md'):return 'archive'
    if 'review-ledger' in p:return 'ledger'
    if b.endswith('.jsonl'):return 'jsonl'
    if b in('refs.json','make-targets.html'):return 'generated:'+b
    if b=='ident.json':return b
    if b.startswith('claims-') or b in('queue.txt','guard-messages.tsv','Cargo.lock','measurements.json'):return 'keyed'
    if '/briefs/' in p:return 'brief'
    if b.endswith('.md'):return 'md'
    if b=='Makefile':return b
    if b.endswith('.rs'):return 'rs'
    return 'other:'+b
if __name__=='__main__':
    c=collections.Counter();ex={}
    ts=[r['t'] for r in seen.values()]
    print(len(seen),min(ts),max(ts),collections.Counter(k[0] for k in seen))
    for r in seen.values():
        for p in {q for v in r['conflicts'].values() for q in v}:
            k=kind(p);c[k]+=1;ex.setdefault(k,p)
    for k,n in c.most_common():print(n,k,ex[k])
