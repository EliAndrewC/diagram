# Do the records a builder reads grow as its feature ages? For each feature whose builders ran on 5 or more days: tokens of records read
# once, and with every later call that reads them again, a builder, in the feature's first third of builders against its last third.
# Run where S2167's extract.py wrote sessions.jsonl: python3 -I growth.py <repo>/docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-27/s2167-four-measurements/carried.py, whose cls() it takes.
import json, re, sys, random
from collections import defaultdict
src = open(sys.argv[1]).read(); exec(src[src.index('def cls'):src.index('S = default')])
F = defaultdict(list)
for l in open('sessions.jsonl'):
    s = json.loads(l); C = [e for e in s['ev'] if isinstance(e, dict)]
    if len(C) < 5: continue
    m = re.match(r'BUILDER-BRIEF (\S+) ', s['first'])
    if not m: continue
    ctx = [sum(c['u'][:4]) for c in C]; n = len(C); ends = [n] * n; e = n
    for i in range(n - 1, 0, -1):
        ends[i] = e
        if ctx[i] < ctx[i - 1] * 2 / 3: e = i
    ends[0] = e; once = carr = 0
    for i, c in enumerate(C[:-1]):
        if not c['tools'] or ends[i] <= i + 1: continue
        b = [t[4][0] for t in c['tools']]; sb = sum(b); d = ctx[i + 1] - ctx[i] - c['u'][4]
        if sb <= 0 or d <= 0: continue
        d = min(d, sb)
        for t, x in zip(c['tools'], b):
            if cls(t) == 'feature and task records': once += d * x / sb; carr += d * x / sb * (ends[i] - i - 1)
    F[m[1]].append((C[0]['t0'], once, carr / sum(ctx)))
med = lambda x: sorted(x)[len(x) // 2]
print('%-34s %5s %5s %22s %22s' % ('feature', 'days', 'n', 'read once, median', 'share of input, median')); R = []; H = []
for f, v in sorted(F.items(), key=lambda x: -len(x[1])):
    v.sort(); days = len({x[0][:10] for x in v}); k = len(v) // 3
    if days < 5 or k < 5 or f == 'main': continue   # main: briefs that name no feature
    a, z = v[:k], v[-k:]
    print('%-34s %5d %5d %10.0f -> %8.0f %10.3f -> %8.3f' % (f[:34], days, len(v), med([x[1] for x in a]), med([x[1] for x in z]), med([x[2] for x in a]), med([x[2] for x in z])))
    if f != 'standalone': R.append(med([x[1] for x in z]) / max(1, med([x[1] for x in a]))); H.append(med([x[2] for x in z]) / max(1e-6, med([x[2] for x in a])))
print('features %d of %d; last third over first, median: read once %.2f, share %.2f' % (len(R), len(F), med(R), med(H)) if R else 'none')
