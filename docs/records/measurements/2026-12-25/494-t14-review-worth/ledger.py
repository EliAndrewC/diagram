#!/usr/bin/env python3
# 494 T14: the reviews' cost from the review ledger, the batch review's findings by class and the plan rounds the arbiter ruled, 2026-12-01 on.
# usage, from a tree of the repository: ledger.py <lane dir>
import collections, glob, json, re, statistics as S, sys
rows = []
for f in sorted(glob.glob('docs/records/review-ledger/2026-12*.md')):
    for l in open(f):
        c = [x.strip() for x in l.strip().strip('|').split(' | ')]
        if l.startswith('| 2026-12') and len(c) >= 10 and c[1] == 'spec-fidelity': rows.append(c)
sec = lambda c: int(m[1]) if (m := re.search(r'(\d+) s', c[8])) else 0
tok = lambda c: (float(m[1]) + float(m[2])) / 1000 if (m := re.search(r'([\d.]+)k in.*?/ ([\d.]+)k out', c[9])) else 0
def say(name, v): print(name, len(v), 'BLOCKED', sum('BLOCKED' in c[3] for c in v), 'h', round(sum(map(sec, v)) / 3600, 2), 'median s', S.median(map(sec, v)), 'M tokens', round(sum(map(tok, v)), 1), sep='\t')
plan = [c for c in rows if 'PLAN REVIEW' in c[2].upper()]
batch = [c for c in rows if c[2].startswith('MODE 4') and 'PLAN REVIEW' not in c[2]]
say('plan reviews', plan); say('plan reviews since 12-19', [c for c in plan if c[0] >= '2026-12-19']); say('batch reviews and their fix-up checks', batch)
for d in sorted({c[0] for c in plan}): say('  plan ' + d, [c for c in plan if c[0] == d])
F = [r for r in map(json.loads, open(sys.argv[1] + '/findings.jsonl')) if r['utc'] >= '2026-12-01']
fx = {i for r in F if r['event'] == 'fixed' for i in r.get('ids', [])}; de = {r['id'] for r in F if r['event'] == 'deferred'}
D = collections.defaultdict(collections.Counter)
for r in F:
    if r['event'] == 'finding':
        for k in (r['class'], 'ALL'): D[k].update(n=1, occurred=r['occurred'] is True, fixed_before_main=r['id'] in fx, filed=r['id'] in de - fx, neither=r['id'] not in fx | de)
for k, v in D.items(): print('batch finding', k, dict(v))
A = [r for f in glob.glob('specs/*/arbiter.jsonl') for r in map(json.loads, open(f)) if (r.get('utc') or '') >= '2026-12-01' and '|plan:' in r.get('trigger', '')]
print('plan rounds ruled by the arbiter', len(A), dict(collections.Counter(r['ruling'] for r in A)), 'at round', dict(collections.Counter(r['trigger'].split('@')[-1] for r in A)))
