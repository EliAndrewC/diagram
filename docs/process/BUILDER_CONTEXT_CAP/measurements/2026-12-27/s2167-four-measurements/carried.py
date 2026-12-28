# What a record read once costs over the model calls that follow it. The tokens a call's results added are measured, not estimated: the
# next call's context less this one's and its output, shared among the results by bytes. Each is then read again by every later call until
# the session ends or its context falls (a compaction, which starts over).
import json, re, sys
from collections import defaultdict
def cls(t):
    s = t[1] + ' ' + t[3]
    if t[0] not in ('Read', 'Bash', 'Grep', 'Glob'): return 'other tools'
    if 'l7r-handoffs' in s: return 'handoff files'
    if re.search(r'(^|[\s/"\'=])specs/|plan-section|plan(-done)?\.md|tasks(-done)?\.md|request\.md|make (tasks|run-list|task-show)', s): return 'feature and task records'
    if re.search(r'docs/|CLAUDE\.md', s): return 'process documents'
    if re.search(r'research/|map-data/', s): return 'research and map data'
    if re.search(r'\brust/|\bl7r/|scripts/|tests/', s): return 'code'
    return 'other calls'
S = defaultdict(lambda: defaultdict(lambda: [0, 0, 0.0, 0]))   # kind -> class -> reads, tokens, carried, bytes
TOT = defaultdict(lambda: [0, 0, 0, 0, 0]); per = defaultdict(list); share = defaultdict(list); ratio = []
early = defaultdict(list); comp = defaultdict(int); day = defaultdict(lambda: [0, 0, 0, 0])
for l in open('sessions.jsonl'):
    s = json.loads(l); C = [e for e in s['ev'] if isinstance(e, dict)]
    if len(C) < 5: continue
    if s['first'].startswith('BUILDER-BRIEF'): kind = 'builders'
    elif 'dee7e504-e8dc-424a-812b-0370fcfbf1fd.jsonl' in s['f'] and 'subagents' not in s['f']: kind = 'coordinator'
    else: continue
    ctx = [sum(c['u'][:4]) for c in C]; n = len(C)
    # ends[i]: the first call at or after which the context fell by a third or more
    ends = [n] * n; e = n
    for i in range(n - 1, 0, -1):
        ends[i] = e
        if ctx[i] < ctx[i - 1] * 2 / 3: e = i; comp[kind] += 1
    ends[0] = e
    mine = 0; mt = 0; q = TOT[kind]; q[0] += 1; q[1] += n; q[2] += sum(ctx); q[3] += sum(c['u'][1] + c['u'][2] for c in C); q[4] += sum(c['u'][4] for c in C)
    for i, c in enumerate(C[:-1]):
        if not c['tools'] or ends[i] <= i + 1: continue
        b = [t[4][0] for t in c['tools']]; sb = sum(b)
        d = ctx[i + 1] - ctx[i] - c['u'][4]
        if sb <= 0 or d <= 0: continue
        if sb > 3000: ratio.append(sb / d)
        d = min(d, sb)          # a prompt or a notice came too: never above one token a byte
        later = ends[i] - (i + 2)
        for t, x in zip(c['tools'], b):
            k = cls(t); r = S[kind][k]; tk = d * x / sb
            r[0] += 1; r[1] += tk; r[2] += tk * later; r[3] += x
            if k == 'feature and task records':
                mine += tk * later; mt += tk
                if kind == 'coordinator': z = day[c['t0'][:10]]; z[0] += tk; z[1] += tk * later
    if kind == 'coordinator':
        for i, c in enumerate(C): z = day[c['t0'][:10]]; z[2] += ctx[i]; z[3] += 1
    else: per[kind].append((mt, mine, sum(ctx), n)); share[kind].append(mine / sum(ctx))
med = lambda x: sorted(x)[len(x) // 2]
print('bytes a token, median over calls returning 3 kB or more: %.2f (n %d)' % (med(ratio), len(ratio)))
for k in S:
    q = TOT[k]
    print('\n==', k, 'sessions %d, calls %d, input tokens read %.1fM, written to cache %.1fM, output %.1fM, context falls %d' % (q[0], q[1], q[2] / 1e6, q[3] / 1e6, q[4] / 1e6, comp[k]))
    print('%-26s %8s %10s %12s %8s %8s' % ('class', 'results', 'tokens k', 'carried M', 'x', '% input'))
    for c, r in sorted(S[k].items(), key=lambda x: -x[1][2]): print('%-26s %8d %10.0f %12.1f %8.1f %8.2f' % (c, r[0], r[1] / 1e3, r[2] / 1e6, r[2] / max(1, r[1]), 100 * (r[1] + r[2]) / q[2]))
p = per['builders']
print('\na builder, records: tokens read once median %.0f mean %.0f; carried median %.0f mean %.0f; share of its input median %.3f mean %.3f p90 %.3f' % (med([x[0] for x in p]), sum(x[0] for x in p) / len(p), med([x[1] for x in p]), sum(x[1] for x in p) / len(p), med(share['builders']), sum(share['builders']) / len(p), sorted(share['builders'])[int(.9 * len(p))]))
print('calls median', med([x[3] for x in p]))
print('\ncoordinator by day: records k tokens, carried M, input M, calls, share')
for d in sorted(day): z = day[d]; print(d, '%.0f %.1f %.1f %d %.3f' % (z[0] / 1e3, z[1] / 1e6, z[2] / 1e6, z[3], (z[0] + z[1]) / z[2]))
