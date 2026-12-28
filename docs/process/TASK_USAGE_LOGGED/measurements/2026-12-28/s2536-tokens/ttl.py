# S2536: what the runs that write their cache for an hour would have cost writing it for five minutes: each write 1.25 in place of 2, and
# the whole context written again after every gap of over 270 s between two calls. usage: ttl.py <runs.jsonl> <SINCE> <UNTIL>
import sys, json, collections as C
from datetime import datetime as Q
g = C.defaultdict(lambda: [0, 0.0, 0.0, 0.0, 0, 0])
for r in map(json.loads, open(sys.argv[1])):
    if not sys.argv[2] <= r['t0'] < sys.argv[3] or not r['tot']['w1'] or 'opus' not in r['model']: continue
    x = g[r['who']]; x[0] += 1; x[1] += r['price']; x[2] += r['tot']['w1'] * .75; x[5] += r['n']
    s = r['seq']
    for p, q in zip(s, s[1:]):
        if (Q.fromisoformat(q[0]) - Q.fromisoformat(p[0])).total_seconds() > 270: x[3] += p[1] * 1.2; x[4] += 1
print('| agent | runs | price M | saved on writes M | lost to gaps M | gaps of calls | net M | net share |')
for w, x in sorted(g.items(), key=lambda q: -q[1][1])[:8]: print(f"| {w} | {x[0]} | {x[1]/1e6:.1f} | {x[2]/1e6:.1f} | {x[3]/1e6:.1f} | {x[4]} of {x[5]} | {(x[2]-x[3])/1e6:.1f} | {(x[2]-x[3])/x[1]:.1%} |")
