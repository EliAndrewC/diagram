# per builder-tree l7r-gate tool build on 2026-12-20 (UTC): its span, slot wait, make, task, wide reason, from the Phase lines
import json, glob, os, sys
from datetime import datetime, timezone
DAY = sys.argv[1] if len(sys.argv) > 1 else '2026-12-20'
# 499 T69: the Phase lines' times are UTC (...Z); T50 read them as naive local (TZ=America/New_York), 18,000 s late
def ts(s): return datetime.strptime(s[:23], '%Y-%m-%dT%H:%M:%S.%f').replace(tzinfo=timezone.utc).timestamp() if '.' in s else datetime.strptime(s[:19], '%Y-%m-%dT%H:%M:%S').replace(tzinfo=timezone.utc).timestamp()
builds, waits = [], []
for f in glob.glob('/tmp/499-t69-logs/*.jsonl'):
    feat = os.path.basename(f)[:3]
    for line in open(f, errors='replace'):
        if '"Phase"' not in line or ('tool-build' not in line and 'slot-wait' not in line): continue
        try: d = json.loads(line)
        except Exception: continue
        c = d.get('clone', '')
        if not c.startswith('/diagram/.worktrees/b'): continue
        if not d.get('t0', '')[:10] in ('2026-12-19', DAY): continue
        d['feat'] = feat; d['a'] = ts(d['t0']); d['b'] = ts(d['t1'])
        if d.get('step') == 'tool-build' and d.get('name') == 'l7r-gate': builds.append(d)
        elif d.get('step') == 'slot-wait': waits.append(d)
builds.sort(key=lambda d: d['a'])
# dedupe (a line may be written to two feature logs)
seen, out = set(), []
for d in builds:
    k = (d['clone'], d['t0'])
    if k in seen: continue
    seen.add(k); out.append(d)
for d in out:
    w = [x for x in waits if x['clone'] == d['clone'] and -1 <= d['a'] - x['b'] <= 5]
    w.sort(key=lambda x: d['a'] - x['b'])
    d['wait'] = (w[0]['b'] - w[0]['a']) if w else None
json.dump(out, open('/tmp/499-t69-work/builds.json', 'w'), indent=0)
print(len(out), 'builds;', sum(1 for d in out if d['wait'] is not None), 'with a wait line')
