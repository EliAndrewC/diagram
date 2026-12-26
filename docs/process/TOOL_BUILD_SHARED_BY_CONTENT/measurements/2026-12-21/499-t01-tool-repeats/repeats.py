# 499 T01: tool builds that repeat content already built, from the tool store's asks.log (497 T90)
# usage: python3 -I repeats.py <asks.log> <window start Z> <window end Z>
import sys
from collections import Counter, defaultdict
from datetime import datetime, timezone
KEEP = 12  # tool_store_prune's L7R_TOOLS_STORE_KEEP default
def ts(s): return datetime.strptime(s, '%Y-%m-%dT%H:%M:%SZ').replace(tzinfo=timezone.utc).timestamp()
rows = []
for l in open(sys.argv[1]):
    p = l.rstrip('\n').split('\t')
    if len(p) >= 5: rows.append((ts(p[0]), p[1], p[2], p[3], p[4]))  # a make target and a task added since 2026-12-21T15:04Z
a, b = ts(sys.argv[2]), ts(sys.argv[3])
def tree(t):
    t = t.replace('/diagram/.worktrees/', '')
    return 'builder' if t[:1] == 'b' and t[1:].isdigit() else ('light' if t.startswith('light') else t.split('/')[-1])
seen = {}           # (bin, key) -> list of (time, outcome, tree)
kept_order = defaultdict(list)  # bin -> [(time, key)] of 'built' lines (kept)
out = Counter(); rep = Counter(); causes = Counter(); hours = Counter(); bybin = Counter(); repbin = Counter(); bytree = Counter(); reptree = Counter()
detail = []
for t, tr, bn, k, o in rows:
    prev = seen.get((bn, k), [])
    if a <= t < b:
        out[o] += 1
        if o in ('built', 'unkept'):
            hours[datetime.fromtimestamp(t, timezone.utc).strftime('%H')] += 1
            bybin[bn] += 1; bytree[tree(tr)] += 1
        if o in ('built', 'unkept') and prev:
            rep[o] += 1; repbin[bn] += 1; reptree[tree(tr)] += 1
            last_kept = max((p for p in prev if p[1] == 'built'), default=None)
            if last_kept is None:
                c = 'never kept before (earlier ' + '/'.join(sorted({p[1] for p in prev})) + ')'
            else:
                newer = {kk for tt, kk in kept_order[bn] if tt > last_kept[0] and kk != k}
                c = 'pruned (%d other keys kept since)' % len(newer) if len(newer) >= KEEP else 'kept and not pruned (%d other keys since)' % len(newer)
            if t - max(p[0] for p in prev) < 600: c += ', earlier ask under 10 min before'
            causes[c] += 1
            detail.append((datetime.fromtimestamp(t, timezone.utc).strftime('%H:%M:%S'), tree(tr), bn, o, c))
    seen.setdefault((bn, k), []).append((t, o, tr))
    if o == 'built': kept_order[bn].append((t, k))
print('window', sys.argv[2], sys.argv[3], 'hours', round((b - a) / 3600, 2))
print('lines by outcome', dict(out))
nb = out['built'] + out['unkept']
print('builds (built+unkept)', nb, 'per hour', round(nb / ((b - a) / 3600), 1))
print('repeats (a key an earlier line has)', dict(rep), 'total', sum(rep.values()))
print('builds by binary', dict(bybin)); print('repeats by binary', dict(repbin))
print('builds by tree', dict(bytree)); print('repeats by tree', dict(reptree))
print('builds by UTC hour', dict(sorted(hours.items())))
print('causes'); [print(' ', n, c) for c, n in causes.most_common()]
print('detail'); [print(' ', *d) for d in detail]
