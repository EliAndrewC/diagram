# 499 T01: the lines not kept (unkept, failed), each with what later asks of its key show
# usage: python3 -I notkept.py <asks.log>
import sys
from collections import Counter
rows = [l.rstrip('\n').split('\t') for l in open(sys.argv[1])]
rows = [r for r in rows if len(r) >= 5]
c = Counter()
for i, r in enumerate(rows):
    if r[4] in ('unkept', 'failed'):
        later = [x[4] for x in rows[i + 1:] if x[2] == r[2] and x[3] == r[3]]
        tr = r[1].replace('/diagram/.worktrees/', '')
        kind = 'same key later built' if 'built' in later else ('same key later served' if 'served' in later or 'waited' in later else 'key never asked again')
        c[(r[4], 'builder' if tr[:1] == 'b' and tr[1:].isdigit() else tr, kind)] += 1
        if r[4] == 'unkept': print('unkept', r[0], tr, r[2], later)
for k, n in sorted(c.items()): print(n, *k)
