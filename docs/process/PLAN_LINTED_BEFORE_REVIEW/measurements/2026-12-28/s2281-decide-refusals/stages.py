# The process rule's questions in two refusals running: which stage the first stopped at, which the second told. python3 -I stages.py <pairs.json>
import json, sys, collections as C
from datetime import datetime
S = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def stage(o):
    return next((n for n, w in [('no rule', 'names no process rule'), ('no block', 'holds none of the questions on a process change'),
        ('not answered', 'questions on a process change are not all answered'), ('entries left out', 'of the history entries to read first')] if w in o), '-')
c, t = C.Counter(), C.Counter()
for r in json.load(open(sys.argv[1])):
    k = (stage(r['first']), stage(r['second'])); c[k] += 1; t[k] += S(r['b']) - S(r['a'])
for k, n in c.most_common(): print(f'{n:4} {k[0]} -> {k[1]}, {t[k] / 60:.0f} min between the two')
