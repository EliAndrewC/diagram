# 499 T01: tool-build Hold lines in a window, by program, beside asks.log's builds
# usage: python3 -I holds.py <holds.jsonl> <window start Z> <window end Z>
import json, sys
from collections import Counter
a, b = sys.argv[2], sys.argv[3]
c = Counter()
for l in open(sys.argv[1]):
    try: d = json.loads(l)
    except ValueError: continue
    if d.get('ev') == 'Hold' and d.get('step') == 'tool-build' and a <= d.get('t0', '') < b: c[d.get('name')] += 1
print('tool-build holds', sum(c.values()), dict(c))
