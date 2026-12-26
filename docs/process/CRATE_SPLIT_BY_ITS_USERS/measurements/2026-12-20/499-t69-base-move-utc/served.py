# per builder-tree gate build after the store's start: was the tree's previous l7r-gate ask a served one (its cargo state older than its binary)
import json
from datetime import datetime, timezone
asks = []
for l in open('/tmp/499-t69-logs/asks.log'):
    p = l.rstrip('\n').split('\t')
    if len(p) == 5 and p[2] == 'l7r-gate' and p[1].startswith('/diagram/.worktrees/b'):
        asks.append((datetime.strptime(p[0], '%Y-%m-%dT%H:%M:%SZ').replace(tzinfo=timezone.utc).timestamp(), p[1], p[4]))
B = json.load(open('/tmp/499-t69-work/day.json'))
start = min(a[0] for a in asks)
n = s = 0; walls = []
for d in B:
    if d['a'] < start: d['prev_ask'] = None; continue
    prev = [a for a in asks if a[1] == d['clone'] and a[0] < d['a'] - 1]
    d['prev_ask'] = prev[-1][2] if prev else 'none'
    n += 1
    if d['prev_ask'] in ('served', 'waited'): s += 1; walls.append((d['tree'], d['t0'][11:19], round(d['wall']), d.get('wide')))
json.dump(B, open('/tmp/499-t69-work/day.json', 'w'), indent=0)
print('store start', datetime.fromtimestamp(start, timezone.utc), 'builds since', n, 'prev ask served/waited', s)
for w in walls: print(w)
