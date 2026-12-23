#!/usr/bin/env python3
# 489 T90: what each plan review asked again after a CLEAR had changed, read-only. The passes are 489 T82's (../489-t82-task-reviews/audit.py).
# usage: again.py <the directory audit.py wrote its passes to>
import difflib, json, re, sys
d = sys.argv[1]
# read by hand from the changes printed below, pair by pair
KINDS = {'a stub removed, nothing else': [0, 8, 10, 13, 25], 'a stub removed and text changed': [30], 'asked beside the first': [3, 23, 28],
         'a follow-up filed': [12, 26, 29], 'figures, method or wording': [2, 14, 15, 16, 18, 24, 27]}
P = [r for r in json.load(open(d + '/489-t82-passes.json')) if r['type'] == 'plan']
seen, again = {}, []
for r in P:
    k = (r['parent'], tuple(r['tasks']))
    if r['brief'] and k in seen and seen[k]['verdict'] == 'CLEAR': again.append(r)
    seen[k] = r
def text(c): return c if isinstance(c, str) else '\n'.join(x.get('text', '') for x in c or [] if isinstance(x, dict) and x.get('type') == 'text')
for i, r in enumerate(again):
    now, was = {}, {}  # the bundle's blocks.md and earlier.md, as the reviewer read them
    for l in open(r['file'], errors='replace'):
        try: x = json.loads(l)
        except ValueError: continue
        c = (x.get('message') or {}).get('content')
        for z in c if x.get('type') == 'user' and isinstance(c, list) else []:
            if z.get('type') != 'tool_result': continue
            s = re.split(r'(?m)^<!-- block "(.*?)" (sha256|verdict) (\S+) -->\n', re.sub(r'(?m)^ *\d+\t', '', text(z['content'])))
            for j in range(1, len(s) - 3, 4): (now if s[j + 1] == 'sha256' else was).setdefault(s[j], (s[j + 2], s[j + 3].split('\n# ')[0]))
    print('=====', i, r['tasks'], r['kind'], r['t0'])
    for k, (v, x) in was.items():
        if k.startswith('(removed)'): print('  REMOVED', k[:130], v, len(x)); continue
        if k not in now: print('  NO TEXT NOW', k[:80], v); continue
        a, c = x.split(), now[k][1].split(); print('  CHANGED', k[:70], v, len(a), '->', len(c))
        for op, p, q, m, n in [o for o in difflib.SequenceMatcher(None, a, c, autojunk=False).get_opcodes() if o[0] != 'equal'][:8]:
            print('     -', ' '.join(a[p:q])[:200], '\n     +', ' '.join(c[m:n])[:360])
    for k in now:
        if k not in was: print('  NEW', k[:130])
KINDS['the work or its rule described anew'] = [i for i in range(len(again)) if not any(i in v for v in KINDS.values())]
print('\nkind\tpasses\tk tokens\tseconds')
for k, v in KINDS.items():
    w = [again[i] for i in v]
    print(k, len(w), round(sum(r['fresh'] + r['cached'] + r['out'] for r in w) / 1e3), sum(r['wall'] for r in w), sep='\t')
