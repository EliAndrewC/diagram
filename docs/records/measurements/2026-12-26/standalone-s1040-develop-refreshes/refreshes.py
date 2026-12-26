# develop's tool refreshes on the critical slot: each Hold mark joined to its tool-build Phase line, and the other builds beside it
# usage: refreshes.py <from> <to>, UTC
import collections, glob, json, os, sys
from datetime import datetime

T = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
A, B = map(T, sys.argv[1:3])
marks, phases, seen = [], [], set()
for f in ('holds.1.jsonl', 'holds.jsonl'):
    for l in open(os.path.expanduser('~/.cache/l7r-build-slots/') + f):
        try: r = json.loads(l)
        except ValueError: continue
        if r['ev'] == 'Hold' and r.get('slot') == 'critical' and r.get('name') == 'l7r-tools' and "of develop's" in r.get('who', ''):
            if A <= T(r['t0']) < B: marks.append((T(r['t0']), r))
for f in glob.glob('/diagram/.git/l7r-events*/**/*.jsonl', recursive=True):
    if os.path.getmtime(f) < A: continue
    for l in open(f, errors='replace'):
        if '"Phase"' not in l or l in seen: continue
        seen.add(l)
        try: r = json.loads(l); a, b = T(r['t0']), T(r['t1'])
        except (ValueError, KeyError): continue
        if b > A and a < B: phases.append((a, b, r))
tools = sorted((p for p in phases if p[2]['step'] == 'tool-build' and p[2].get('name') == 'l7r-tools'), key=lambda p: p[0])
builds = [p for p in phases if p[2]['step'] in ('build', 'check', 'lint', 'test-build', 'tool-build', 'clippy')]
print('steps', collections.Counter(p[2]['step'] for p in phases).most_common(12))
rows, used = [], set()
for t, m in sorted(marks, key=lambda x: x[0]):
    near = [(abs(p[0] - t), i) for i, p in enumerate(tools) if i not in used and abs(p[0] - t) < 2]
    if not near: continue
    i = min(near)[1]; used.add(i); a, b, r = tools[i]
    cpu = sum(u.get('secs', 0) for u in r.get('units', []))
    beside = {p[2].get('clone') for p in builds if p[2] is not r and p[0] < b and p[1] > a and p[2].get('clone') != r.get('clone')}
    rows.append((b - a, r['t0'], r.get('tokens_lent'), len(r.get('rebuilt', [])), cpu, len(beside), r.get('code'), m['who'][-10:]))
d = sorted(x[0] / 60 for x in rows)
print('marks', len(marks), 'joined', len(rows))
if d: print('minutes: median %.2f, worst %.1f, second %.1f, sum %.1f; past 5.9: %d, of them with others beside: %d' % (
    d[len(d) // 2], d[-1], d[-2], sum(d), sum(x > 5.9 for x in d), sum(x[0] > 354 and x[5] > 0 for x in rows)))
print('minutes | start | grew by | crates rebuilt | compile seconds in its units | other trees building beside | exit | commit')
for x in sorted(rows, reverse=True)[:15]: print('%.1f | %s | %s | %d | %.0f | %d | %s | %s' % ((x[0] / 60,) + x[1:]))
slow = [x for x in rows if x[0] > 354]
for name, group in (('past 5.9 min', slow), ('60 s to 5.9 min', [x for x in rows if 60 < x[0] <= 354]), ('under 60 s', [x for x in rows if x[0] <= 60])):
    g = sorted(x[2] for x in group if x[2] is not None)
    print(name, 'n', len(group), 'minutes %.1f' % (sum(x[0] for x in group) / 60), 'grew by: median', g[len(g) // 2] if g else '-', 'spread', sorted(collections.Counter(g).items()), 'failed', sum(x[6] != 0 for x in group))
w = [(x[4] / x[0], 1 + (x[2] or 0), x) for x in rows if x[4] and x[0] > 60]
if w:
    print('unit seconds known, past 60 s:', len(w), '; compilers busy on average over the most places held:')
    for c, p, x in sorted(w, key=lambda v: -v[2][0]): print('  %s %.1f min: %.2f of %d = %.2f' % (x[1][5:16], x[0] / 60, c, p, c / p))
alltools = [p for p in tools if p[2].get('clone', '').endswith('/coordinator') and A <= p[0] < B and p[2].get('tokens_lent') is not None]
print('another way: every tool-build line of the coordinator tree that compiled:', len(alltools), 'sum %.1f min' % (sum(p[1] - p[0] for p in alltools) / 60))
