#!/usr/bin/env python3
# 494 T14: how often a plan reviewer's closing reply says the request holds none of the GM's words on the task it judged - a floor, replies that do not say so are not counted.
# usage: words.py <dir of 489-t82-passes.json>
import json, re, sys
P = [r for r in json.load(open(sys.argv[1] + '/489-t82-passes.json')) if r['type'] == 'plan']
A = r"request\.md`?\*{0,2}[^.\n]{0,40}\b(?:has|contains|holds|have|says|quotes|had|held|gives)\b[^.\n]{0,12}\b(?:none|nothing|no words|no word)\b"
B = r"\b(?:none|no words) of the GM's (?:own )?words[^.\n]{0,60}\b(?:about|on|for|in)\b|nothing (?:quotes|from) the GM|no GM words"
X = re.compile(A + '|' + B)
hit = [r for r in P if X.search(r['last'])]
b = lambda v: sum(r['verdict'] == 'BLOCKED' for r in v)
print(f'plan reviews {len(P)}; replies saying the request holds none of the GM\'s words on the task: {len(hit)} ({100*len(hit)/len(P):.0f}%), blocked {b(hit)}; the rest {len(P)-len(hit)}, blocked {b(P)-b(hit)}')
for r in hit[::max(1, len(hit) // 25)]: m = X.search(r['last']); print(r['tasks'][0], '|', r['last'][max(0, m.start()-60):m.end()+80].replace('\n', ' '))
