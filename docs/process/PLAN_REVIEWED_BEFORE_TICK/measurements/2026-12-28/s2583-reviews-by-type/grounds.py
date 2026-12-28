# S2583: what the blocked plan reviews blocked on: the decisions ruled NOT LEGITIMATE in the kept records, by kind. usage: grounds.py <SINCE day>
import json, glob, sys, re, collections as C
K = C.Counter(); per = C.Counter(); ex = C.defaultdict(list); n = 0; seen = set()
def kind(i):
    j = i.lower()
    if re.search(r'attempt|reasons|no rule|process rule|process change|^process \d', j): return 'process rule: rule, attempts, reasons, its six questions'
    if re.match(r'(aim|measurement|speed-up|lane|hook|check|task handling|review|rule text|move|token\S*|map|research)\W*\d', j): return "a type's question list, aims with it"
    if re.search(r'found and left|decided by|performance|approach (1|3|9|12)|filing', j): return 'the section: found and left, the aim, done measured'
    return 'a decision of the design'
for f in glob.glob('/diagram/.git/l7r-plan-reviews/*.json'):
    try: r = json.load(open(f))
    except ValueError: continue
    rows = list(r.get('block_reviews') or []) + [x for x in (r.get('tasks') or {}).values()] + [x for L in ((r.get('earlier') or {}).get('tasks') or {}).values() for x in L]
    for x in rows:
        if x.get('verdict') != 'BLOCKED' or x.get('reviewed', '') < sys.argv[1]: continue
        bad = [d for d in x.get('decisions') or [] if 'NOT LEGIT' in str(d.get('ruling'))]
        key = json.dumps(bad, sort_keys=True)
        if not bad or key in seen: continue
        seen.add(key)
        n += 1; ks = {kind(d['id']) for d in bad}
        for d in bad: K[kind(d['id'])] += 1; ex[kind(d['id'])].append(d['id'])
        per['+'.join(sorted(k.split(':')[0] for k in ks))] += 1
print(n, 'blocked verdicts'); print('decisions refused', K.most_common()); print('verdicts by what they blocked on')
for k, v in per.most_common(): print(v, k)
for k in ex: print(k, C.Counter(ex[k]).most_common(14))
