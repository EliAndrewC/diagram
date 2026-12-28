# the plan reviews that judged a rule since <SINCE>, by whether their MANIFEST has S2544's order to open no history: price, calls, histories opened
# usage: saved.py <lines of reviews.py> <SINCE>. A review still at work counts at what it has spent so far.
import sys, json, re, os, statistics as st, collections
K = collections.defaultdict(list)
for l in open(sys.argv[1]):
    r = json.loads(l); f = r['first']
    if r['who'] != 'spec-fidelity' or 'PLAN REVIEW' not in f or r['t0'] < sys.argv[2]: continue
    kind = 'rule alone' if 'process rule alone' in f else 'plan'
    m = re.search(r'read (/tmp/l7r-check/\S+)/MANIFEST', f)
    if not m or not os.path.isdir(m[1]): K[kind, 'bundle gone'].append((r['price'], r['n'], 0)); continue
    new = bool(re.search(r'(?i)no history', open(m[1] + '/MANIFEST.md').read()))
    opened = any(re.search(r'\b(cat|sed -n|head|show)\b[^|;]*histor', c[2]) for s in r['seq'] for c in s[4])
    K[kind, 'new form' if new else 'old form'].append((r['price'], r['n'], opened))
for k, v in sorted(K.items()):
    print(*k, len(v), 'price k, the middle one', round(st.median(x[0] for x in v) / 1e3), 'calls', st.median(x[1] for x in v), 'opened a history', sum(x[2] for x in v))
