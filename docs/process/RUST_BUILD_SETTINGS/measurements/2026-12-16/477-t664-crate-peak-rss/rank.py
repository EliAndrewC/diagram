# 477 T664: each workspace crate's rustc peak RSS ranked, from wrap.sh's rss.tsv and crates.py's crates.tsv; prints a markdown
# table and writes <W>/ranked.tsv. A crate's "lib" peak is the largest of its library rustc runs (two passes at opt-level 2, the
# first stopped by l7r_embed's missing pin file), its "test" peak the largest of its --test runs (its lib.rs test harness;
# a binary's own --test run is a fraction of a second and 0.1-0.2 GB).
# usage: python3 -I rank.py <W>
import csv, sys
from collections import defaultdict

W = sys.argv[1]
crates = {r['crate']: r for r in csv.DictReader(open(W + '/crates.tsv'), delimiter='\t')}
peak = defaultdict(int)
secs = {}
for row in csv.reader(open(W + '/rss.tsv'), delimiter='\t'):
    cfg, name, kind, rss, t, rc = row[0], row[1], row[2], int(row[4]), float(row[5]), row[6]
    if name not in crates or rc != '0':
        continue
    k = 'test' if kind == 'test' else 'lib'
    key = (cfg, name, k)
    if rss > peak[key]:
        peak[key] = rss
        secs[key] = t
gb = lambda k: peak[k] / 1048576 if k in peak else float('nan')
rows = []
for n, c in crates.items():
    rows.append((n, int(c['loc']), int(c['test_loc']), int(c['dependents']),
                 gb(('opt2', n, 'lib')), gb(('opt2', n, 'test')), secs.get(('opt2', n, 'test'), float('nan')),
                 gb(('opt0', n, 'lib')), gb(('opt0', n, 'test')), secs.get(('opt0', n, 'test'), float('nan'))))
rows.sort(key=lambda r: -max(r[4], r[5]) if r[5] == r[5] else -r[4])
hdr = ['crate', 'LOC', 'test LOC', 'dependents', 'lib GB o2', 'test GB o2', 'test s o2', 'lib GB o0', 'test GB o0', 'test s o0']
with open(W + '/ranked.tsv', 'w') as f:
    f.write('\t'.join(hdr) + '\n')
    for r in rows:
        f.write('\t'.join(str(round(x, 3)) if isinstance(x, float) else str(x) for x in r) + '\n')
print('| ' + ' | '.join(hdr) + ' |')
print('|' + '---|' * len(hdr))
for r in rows:
    print('| ' + ' | '.join(f'{x:.2f}' if isinstance(x, float) and 'GB' else (f'{x:,}' if isinstance(x, int) else str(x)) for x in r) + ' |')
