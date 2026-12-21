# 499 T69: T50's base-move figures re-run with UTC times, for T50's 208 builds (t0 to its copy's last, 22:56:28.710Z) and the
# day's whole 218; and each of the 208's class beside T50's own (its rows.tsv)
import json, csv, collections, statistics as st
B = json.load(open('/tmp/499-t69-work/day.json'))
CUT = '2026-12-20T22:56:28.710Z'
OLD = {(r['tree'], r['t0']): r for r in csv.DictReader(open('../499-t50-gate-build-seconds/rows.tsv'), delimiter='\t')}
ORDER = ['same base', 'base moved <25%', 'base moved 25-75%', 'base moved >75%', 'served before', 'unknown base', 'failed']
def table(xs, name):
    print('==', name, len(xs), 'builds, cargo %.0f s' % sum(d['wall'] for d in xs))
    print('%-20s %4s %7s %6s %6s %6s %7s %8s %8s %7s' % ('class', 'n', 'cargo', 'median', 'p25', 'p75', 'wait', 'exp all', 'exp edit', 'ratio'))
    for c in ORDER:
        ys = [d for d in xs if d['cls'] == c]
        if not ys: continue
        w = sorted(d['wall'] for d in ys); q = lambda p: w[min(len(w) - 1, int(p * len(w)))]
        r = [d['wall'] / d['expect'] for d in ys if d['expect']]
        print('%-20s %4d %7.0f %6.0f %6.0f %6.0f %7.0f %8.0f %8.0f %7.2f' % (c, len(ys), sum(w), st.median(w), q(.25), q(.75),
              sum(d['wait'] or 0 for d in ys), sum(d['expect'] or 0 for d in ys), sum(d['expect_edit'] or 0 for d in ys), st.median(r) if r else 0))
    ea, ee = sum(d['expect'] or 0 for d in xs), sum(d['expect_edit'] or 0 for d in xs)
    print('modeled at -j 4: %.0f s, the edit alone %.0f s, the base move %.0f s' % (ea, ee, ea - ee))
    big = [d for d in xs if d['cls'] in ('base moved 25-75%', 'base moved >75%')]
    p = sum(d['wall'] * (d['all_rebuild_lines'] - d['edit_rebuild_lines']) / d['all_rebuild_lines'] for d in big if d['all_rebuild_lines'])
    print('over a quarter moved: %d builds, %.0f cargo s; priced at the base move\'s share past the edit: %.0f s' % (len(big), sum(d['wall'] for d in big), p))
    bd = [d for d in big if d.get('make') == 'builder-done']
    print('  of them builder-done: %d builds' % len(bd))
D208 = [d for d in B if d['t0'] <= CUT]
table(D208, "T50's population")
table(B, 'the whole day')
moves = collections.Counter()
for d in D208:
    o = OLD.get((d['tree'], d['t0']))
    moves[(o['class'] if o else '(not in T50)', d['cls'])] += 1
print('== class, T50 -> re-run (the 208)')
for (a, b), n in sorted(moves.items()): print('%-20s -> %-20s %3d' % (a, b, n))
# crowding (T50's conc.txt) on the re-run's expected seconds, and its price: the cargo seconds past the alone builds' ratio times
# the expected cost (T50: 44,208 - 1.14 x 9,239 = 33,675 s)
def crowd(xs, name):
    bins = collections.defaultdict(list)
    for d in xs:
        if not d.get('expect'): continue
        n = d['others']; bins['<1' if n < 1 else '1-2' if n < 2 else '2-3' if n < 3 else '3-4' if n < 4 else '4+'].append(d)
    print('== crowding,', name)
    for k in ['<1', '1-2', '2-3', '3-4', '4+']:
        ys = bins.get(k, [])
        if ys: print('%-4s %4d cargo %6.0f exp %6.0f median ratio %.2f' % (k, len(ys), sum(d['wall'] for d in ys), sum(d['expect'] for d in ys), st.median(d['wall'] / d['expect'] for d in ys)))
    alone = st.median(d['wall'] / d['expect'] for d in bins['<1'])
    w, e = sum(d['wall'] for d in xs), sum(d['expect'] or 0 for d in xs)
    print('priced: %.0f - %.2f x %.0f = %.0f s' % (w, alone, e, w - alone * e))
crowd(D208, "T50's population")
crowd(B, 'the whole day')
