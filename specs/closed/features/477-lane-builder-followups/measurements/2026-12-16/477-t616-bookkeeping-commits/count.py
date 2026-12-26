# 477 T616: staging's changes per correctness snapshot, hand-ins vs bookkeeping, and what the count costs
# (prefix runs of a bisection, check minutes). Run: python3 -I count.py <since-utc>  (read-only)
import collections
import json
import math
import re
import statistics
import subprocess
import sys

SINCE = sys.argv[1]
G = '/diagram/.git'
lane = [json.loads(l) for l in open(G + '/l7r-lane/lane.jsonl') if l.strip().startswith('{')]
pool = [json.loads(l) for l in open(G + '/builder-pool.log') if l.strip().startswith('{')]
handins = {p['commit'] for p in pool if p.get('event') == 'done' and p.get('handed_in') and p.get('commit')}


def subj(c):
    r = subprocess.run(['git', '-C', G, 'log', '-1', '--format=%P%x00%s', c], capture_output=True, text=True)
    if r.returncode:
        return ('?', '')
    p, s = r.stdout.strip().split('\x00', 1)
    return (p, s)


def kind(c):
    if c in handins:
        return 'hand-in'
    p, s = subj(c)
    if len(p.split()) > 1:
        return 'merge'
    if 'refs.json regenerated' in s:
        return 'refs.json'
    if s.startswith('Revert') or ' revert' in s.lower():
        return 'revert'
    return 'other:' + s[:70]


snaps = [e for e in lane if e.get('tier') == 'check' and e.get('event') == 'snapshot' and e['utc'] >= SINCE]
runs = collections.defaultdict(list)
for e in lane:
    if e.get('tier') == 'check' and e.get('event') == 'run' and e['utc'] >= SINCE:
        runs[e['id']].append(e)
kinds = collections.Counter()
other = collections.Counter()
seen = set()
tot = dict(snap=0, ch=0, h=0, wholemin=0.0, pmin=0.0, pruns=0, cf=0, bis=0)
rows, per = [], []
for s in snaps:
    if s['id'] in seen:  # a re-check after an ejection writes a further snapshot line under the same id
        continue
    seen.add(s['id'])
    ch = s.get('changes', [])
    ks = [kind(c) for c in ch]
    for k in ks:
        kinds['other' if k.startswith('other:') else k] += 1
        if k.startswith('other:'):
            other[k[6:]] += 1
    h = ks.count('hand-in')
    rs = runs.get(s['id'], [])
    whole = [r for r in rs if 'prefix' not in r]
    pre = [r for r in rs if 'prefix' in r]
    wm = sum(r.get('minutes', 0) for r in whole)
    pm = sum(r.get('minutes', 0) for r in pre)
    tot['snap'] += 1
    tot['ch'] += len(ch)
    tot['h'] += h
    tot['wholemin'] += wm
    tot['pmin'] += pm
    per.append((len(ch), h, wm))
    if pre:
        n = len(ch)
        cf = math.ceil(math.log2(h)) if h > 1 else 0
        tot['bis'] += 1
        tot['pruns'] += len(pre)
        tot['cf'] += cf
        rows.append((s['id'], s['utc'], n, h, len(pre), math.ceil(math.log2(n)) if n > 1 else 0, cf,
                     round(pm, 1), round(pm / len(pre), 1)))
print('window since', SINCE, '- distinct snapshots', tot['snap'])
print('changes', tot['ch'], 'hand-ins', tot['h'], 'changes per hand-in %.2f' % (tot['ch'] / max(tot['h'], 1)))
print('changes by kind', dict(kinds))
print('other subjects, top 25:')
for s, c in other.most_common(25):
    print('  %3d %s' % (c, s))
print('whole-snapshot run minutes %.1f; prefix (bisection) run minutes %.1f' % (tot['wholemin'], tot['pmin']))
print('bisected snapshots', tot['bis'], 'prefix runs', tot['pruns'],
      'ceil(log2 hand-ins) summed', tot['cf'])
print('id utc changes hand-ins prefix-runs ceil(log2 n) ceil(log2 h) prefix-min min/prefix')
for r in rows:
    print(*r)
for lo, hi in ((1, 1), (2, 3), (4, 7), (8, 15), (16, 1000)):
    b = [m for n, h, m in per if lo <= n <= hi]
    if b:
        print('snapshot changes %d-%d: %d snapshots, median whole-run minutes %.1f, mean %.1f'
              % (lo, hi, len(b), statistics.median(b), statistics.mean(b)))
