#!/usr/bin/env python3
# 494 T14: in each builder with a plan review, the minutes and output spent writing plan text, and whether a block answered in text saw source written later.
# usage: builders.py <dir of 489-t82-passes.json>
import json, re, sys, os, datetime as dt
from collections import Counter, defaultdict
R = [r for r in json.load(open(sys.argv[1] + '/489-t82-passes.json')) if r['type'] == 'plan' and r['brief']]
iso = lambda t: dt.datetime.fromisoformat(t[:19]).timestamp()
W = re.compile(r"sed -i|perl -\S*i|write_text|\.write\(|open\([^)]*['\"]w|cat >|tee ")
# a write whose own file (Edit/Write path, or a path in quotes or after > ) is plan text, or source
PLAN = re.compile(r"specs/\d{3}[^/\s'\"]*/(?:plan[/.]|tasks/)")
SRC = re.compile(r"(?:p\s*=\s*|open\(|\(|> ?|ed\(|sub\()['\"]?(?:rust|scripts|tests)/[\w/.-]+\.(?:rs|sh|toml|md)")
by = defaultdict(list)
for r in R: by[r['parent']].append(r)
act = plan = 0; nplan = n = 0; after = Counter(); order = Counter()
for f, v in by.items():
    if not os.path.exists(f): continue
    prev, seen_src, w, p = None, [], 0, 0; last = {}
    for l in open(f, errors='replace'):
        try: x = json.loads(l)
        except ValueError: continue
        if not x.get('timestamp'): continue
        t = iso(x['timestamp']); gap = t - prev if prev and 0 <= t - prev < 1800 else 0; prev = t; w += gap
        if x.get('type') != 'assistant': continue
        for c in (x['message'].get('content') or []):
            if not isinstance(c, dict) or c.get('type') != 'tool_use': continue
            i = c.get('input') or {}; path = i.get('file_path') or ''; cmd = i.get('command') or ''
            edit = c.get('name') in ('Edit', 'Write')
            if edit and PLAN.search(path) or cmd and W.search(cmd) and PLAN.search(cmd): p += gap; gap = 0
            if edit and re.search(r'/(rust|scripts|tests)/', path) or cmd and W.search(cmd) and SRC.search(cmd): seen_src.append(t)
    n += 1; act += w; plan += p; nplan += p > 0
    first = min(r['t0'] for r in v); order['source written before the first pass' if any(s < iso(first) for s in seen_src) else 'none before it'] += 1
    for r in v:
        if r['verdict'] != 'BLOCKED': continue
        ends = r['end'] and iso(r['t0']) + r['wall']
        nxt = min([iso(q['t0']) for q in v if q['t0'] > r['t0'] and q['tasks'] == r['tasks']], default=1e12)
        k = 'source before the next pass' if any(ends - 5 <= s <= nxt for s in seen_src) else 'source after the next pass only' if any(s > nxt for s in seen_src) else 'filed' if r['filed'] else 'no source after'
        after[k] += 1
print(f'builders {n}, writing plan text at least {plan/3600:.1f} h, in {nplan} of them')
print('first pass:', dict(order)); print('after a BLOCKED (stricter reading):', dict(after))
