# usage: python3 -I tier_waits.py - the check tree's tool-build slot waits per snapshot around 477 T706, the pre-warm builds it killed,
# and the link heals in a killed build's tree within 24 h. Reads <git common dir>/l7r-events/*.jsonl and l7r-lane/lane.jsonl.
import glob, json
from datetime import datetime
G = '/diagram/.git/'
B0, B1 = '2026-12-17T03:38', '2026-12-17T06:45'  # 477 T706's before window
A0 = '2026-12-17T09:07:43Z'  # check-3002, the first snapshot whose build-slot.sh holds critical-wait
A15 = '2026-12-17T12:53:23Z'  # check-3017, so 15 snapshots
A1 = '2026-12-20T05:03:50Z'  # check-3358, the first with 494 T22 (213059fdaa: a build waits for a token, not a place)

def ts(s): return datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
def secs(ds): return sum(ts(d['t1']) - ts(d['t0']) for d in ds)
def union(ds):
    total = end = 0
    for d in sorted(ds, key=lambda d: d['t0']):
        a, b = max(ts(d['t0']), end), ts(d['t1'])
        if b > a: total, end = total + b - a, b
    return total

rows = {'slot-wait': [], 'tool-build': [], 'prewarm': [], 'link-heal': []}
for f in glob.glob(G + 'l7r-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if not any('"%s"' % s in l for s in rows): continue
        try: d = json.loads(l)
        except ValueError: continue
        if d.get('ev') == 'Phase' and d.get('step') in rows: rows[d['step']].append(d)
snaps = []
for l in open(G + 'l7r-lane/lane.jsonl'):
    if '"event":"snapshot"' in l and '"tier":"check"' in l: snaps.append(json.loads(l)['utc'])
CHECK = '/diagram/.worktrees/check'

def window(name, a, b):
    n = sum(a <= u < b for u in snaps)
    w = [d for d in rows['slot-wait'] if d['clone'] == CHECK and a <= d['t0'] < b]
    tool, cargo = [d for d in w if 'crates' not in d], [d for d in w if 'crates' in d]
    built = [d for d in rows['tool-build'] if d.get('clone') == CHECK and a <= d['t0'] < b]
    top = max([secs([d]) for d in tool] or [0])
    print('%s: %d snapshots; tool waits %d, %.1f min (%.1f with overlaps once), %.2f min a snapshot (%.2f), max %.0f s; tool builds %d, wait a build %.0f s; cargo waits %d, %.1f min' % (
        name, n, len(tool), secs(tool) / 60, union(tool) / 60, secs(tool) / 60 / n, union(tool) / 60 / n, top, len(built), secs(tool) / max(1, len(built)), len(cargo), secs(cargo) / 60))

window('before', B0, B1)
window('before, to the fix', B0, A0)
window('after, first 15', A0, A15)
window('after, to 494 T22', A0, A1)
for a, b in [(A1, '2026-12-22')] + [('2026-12-%d' % d, '2026-12-%d' % (d + 1)) for d in (22, 23, 24)]: window('later ' + a[:10], a, b)

# a yielded pre-warm build carries code 137, as a hung one does at 900 s
killed = sorted((d for d in rows['prewarm'] if d['code'] == 137 and secs([d]) < 890 and d['t0'] >= A0), key=lambda d: d['t1'])
for name, ks in (('all', killed), ('to 494 T22', [k for k in killed if k['t0'] < A1])):
    near = sum(any(ts(w['t0']) <= ts(k['t1']) + 1 and ts(w['t1']) >= ts(k['t1']) - 3 and w['clone'].split('/')[-1] in ('check', 'land') for w in rows['slot-wait']) for k in ks)
    print('killed pre-warm builds, %s: %d, %.1f min, median %.0f s, max %.0f s, first %s last %s; %d with a wait of the check or land tree at the kill' % (
        name, len(ks), secs(ks) / 60, sorted(secs([k]) for k in ks)[len(ks) // 2], max(secs([k]) for k in ks), ks[0]['t1'], ks[-1]['t1'], near))
heals = [h for h in rows['link-heal'] if A0 <= h['t0'] < '2026-12-24T05:48']
print('link heals %s to the last pre-warm: %d' % (A0, len(heals)))
for h in sorted(heals, key=lambda h: h['t0']):
    ks = [k for k in killed if k['clone'] == h['clone'] and 0 <= ts(h['t0']) - ts(k['t1']) < 86400]
    print(' ', h['t0'], h['clone'].split('/')[-1], h.get('task'), h['crates'], '%.0f s' % secs([h]), 'kills in the tree in the 24 h before:', [(k['t1'][5:16], k['crates'][0]) for k in ks])
