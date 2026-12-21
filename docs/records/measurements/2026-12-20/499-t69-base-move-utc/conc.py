# every cargo span of the day (all Phase steps that compile, any tree) and, per gate build, the mean count of OTHER spans overlapping it
import json, glob, bisect, statistics as st, collections
from datetime import datetime, timezone
def ts(s): return datetime.strptime(s[:19], '%Y-%m-%dT%H:%M:%S').replace(tzinfo=timezone.utc).timestamp() + (float('0' + s[19:23]) if s[19:20] == '.' else 0)
spans, seen = [], set()
for f in glob.glob('/tmp/499-t69-logs/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"Phase"' not in line or '2026-12-20' not in line: continue
        try: d = json.loads(line)
        except Exception: continue
        if d.get('step') not in ('build', 'check', 'lint', 'prewarm', 'tool-build', 'cover-build', 'guard-cases'): continue
        k = (d.get('clone'), d['t0'], d.get('step'))
        if k in seen: continue
        seen.add(k); spans.append((ts(d['t0']), ts(d['t1']), d.get('clone'), d['step']))
B = json.load(open('/tmp/499-t69-work/day.json'))
for d in B:
    a, b = d['a'], d['b']; dur = max(b - a, 1)
    ov = 0.0
    for s in spans:
        if s[2] == d['clone'] and abs(s[0] - a) < 0.01 and s[3] == 'tool-build': continue
        o = min(b, s[1]) - max(a, s[0])
        if o > 0: ov += o
    d['others'] = ov / dur
json.dump(B, open('/tmp/499-t69-work/day.json', 'w'), indent=0)
print('spans', len(spans))
bins = collections.defaultdict(list)
for d in B:
    if not d.get('expect'): continue
    n = d['others']; k = '<1' if n < 1 else '1-2' if n < 2 else '2-3' if n < 3 else '3-4' if n < 4 else '4+'
    bins[k].append(d)
for k in ['<1', '1-2', '2-3', '3-4', '4+']:
    xs = bins.get(k, [])
    if xs: print(k, len(xs), 'wall', round(sum(d['wall'] for d in xs)), 'exp', round(sum(d['expect'] for d in xs)), 'median ratio %.2f' % st.median(d['wall'] / d['expect'] for d in xs))
S = [d for d in B if d['cls'] == 'served before']
for d in S: print(d['tree'], d['t0'][11:19], d.get('make'), round(d['wall']), d['rebuild_lines'], d['edit_rebuild_lines'], d['head'][:8] if d['head'] else None, (d['prev_head'] or '')[:8], d['prev_t1'])
