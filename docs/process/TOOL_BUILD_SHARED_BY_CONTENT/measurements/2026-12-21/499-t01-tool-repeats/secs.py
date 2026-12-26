# usage: python3 -I secs.py <holds.jsonl> <asks.log>
# 499 T01: each repeat's build seconds, its built line's time less the start of its tree's latest tool-build Hold of that program before it
import json, sys
from datetime import datetime, timezone
def ts(s): return datetime.strptime(s[:19], '%Y-%m-%dT%H:%M:%S').replace(tzinfo=timezone.utc).timestamp()
holds = []
for l in open(sys.argv[1]):
    try: d = json.loads(l)
    except ValueError: continue
    if d.get('ev') == 'Hold' and d.get('step') == 'tool-build': holds.append((ts(d['t0']), d['clone'], d['name']))
seen = set(); tot = 0; n = 0
for l in open(sys.argv[2]):
    p = l.rstrip('\n').split('\t')
    if len(p) < 5: continue
    t, tr, bn, k, o = p[:5]
    if o in ('built', 'unkept') and (bn, k) in seen:
        T = ts(t); names = {bn, 'l7r-tools'} if tr.endswith('/src') else {bn}
        h = [x[0] for x in holds if x[1] in (tr, '/diagram/.worktrees/coordinator') and x[2] in names and x[0] <= T]
        s = round(T - max(h)) if h else None
        print(t, tr.split('/')[-1], bn, o, s); n += 1; tot += s or 0
    seen.add((bn, k))
print('repeats', n, 'seconds', tot)
