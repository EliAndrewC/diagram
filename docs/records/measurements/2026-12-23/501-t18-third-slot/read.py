# The builders' waits before and after 501 T06's cut, and the memory beside the compilers: read.py [<events dir>]
# Waits are the slot-wait Phase lines of pool trees (b<n>); tree-hours are the sampler's held trees, a gap between two samples
# counted as 120 s at most. The shared cap moved (8 to 12 GiB), so memory is judged by the room left under the cap in force: memguard kills
# at about 9.3 of 10 GiB, so with 0.7 GiB left.
import collections, glob, json, re, sys
from datetime import datetime, timezone

EV = sys.argv[1] if len(sys.argv) > 1 else '/diagram/.git/l7r-events'
G = 1 << 30


def ts(s):
    return datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()


def q(x, p):
    x = sorted(x)
    return x[min(len(x) - 1, int(p * len(x)))] if x else 0


KILL = 0.7


def room(s):
    return (s['shared']['max'] - s['shared']['used']) / G


# T06 (21720abff7) committed 2026-12-21T16:46:41Z; the hour after it is left out. END is this reading's own.
CUT, AFTER, END = '2026-12-21T16:46:41Z', '2026-12-21T17:46:41Z', '2026-12-23T21:00:00Z'
WINDOWS = [('before', '2026-12-18T00:00:00Z', CUT), ('  before, tokens lent', '2026-12-20T07:06:19Z', CUT), ('  8 tokens, before the trial', '2026-12-20T07:06:19Z', '2026-12-21T14:45:00Z'),
           ('after', AFTER, END), ('  12 tokens on trial', AFTER, '2026-12-21T23:00:00Z'),
           ('  after, 12-22', '2026-12-22T00:00:00Z', '2026-12-23T00:00:00Z'), ('  after, 12-23', '2026-12-23T00:00:00Z', END)]
LO = ts(WINDOWS[0][1])

S = []
for f in sorted(glob.glob(EV + '/samples/mem-samples*.jsonl')):
    for line in open(f, errors='replace'):
        try:
            s = json.loads(line)
            t = ts(s['utc'])
        except (ValueError, KeyError):
            continue
        if t >= LO:
            S.append((t, s))
S.sort(key=lambda x: x[0])

P = []
for f in glob.glob(EV + '/*.jsonl'):
    for line in open(f, errors='replace'):
        if '"ev":"Phase"' not in line or '/.worktrees/b' not in line:
            continue
        try:
            e = json.loads(line)
            if re.fullmatch(r'/diagram/\.worktrees/b\d+', e['clone']) and ts(e['t0']) >= LO and not e.get('scratch'):
                P.append((ts(e['t0']), ts(e['t1']), e['step'], e.get('make', '')))
        except (ValueError, KeyError):
            continue

print('WAITS                         tree-h  trees held  waits  hours  min/tree-h  p50 s  p90 s  max s | builder-checks: wait h, share of its phase h | samples with room under 0.7')
for name, a, b in WINDOWS:
    a, b = ts(a), ts(b)
    th = sum(min(S[i + 1][0] - S[i][0], 120) * len(S[i][1].get('held', [])) for i in range(len(S) - 1) if a <= S[i][0] < b) / 3600
    held = [len(s.get('held', [])) for t, s in S if a <= t < b]
    mem = [s for t, s in S if a <= t < b and 'shared' in s and s['shared'].get('used')]
    w = [y - x for x, y, s, _ in P if a <= x < b and s == 'slot-wait']
    bc = [(s, y - x) for x, y, s, m in P if a <= x < b and m == 'builder-checks']
    bw, tot = sum(d for s, d in bc if s == 'slot-wait') / 3600, sum(d for s, d in bc) / 3600
    print('%-29s %6.1f %8.1f %9d %6.1f %8.1f %8.1f %6.1f %6.0f | %5.1f of %5.1f = %2.0f%% | %4.1f%%' % (
        name, th, sum(held) / max(len(held), 1), len(w), sum(w) / 3600, sum(w) / 60 / max(th, 1e-9), q(w, .5), q(w, .9), max(w or [0]), bw, tot, 100 * bw / max(tot, 1e-9),
        100 * sum(room(s) < KILL for s in mem) / max(len(mem), 1)))

live = [s for t, s in S if ts('2026-12-20T07:06:19Z') <= t < ts(END) and 'shared' in s and s['shared'].get('used')]
print('\nMEMORY since 2026-12-20T07:06:19Z, %d samples; shared = every container, anon + kernel, against its cap' % len(live))
print('rustc  samples | own anon GiB p50/p90/max | shared used p50/p90/max | room under the cap p50/p10/least | room under 0.7')
by = collections.defaultdict(list)
for s in live:
    by[min(s['rustc'], 12)].append(s)
for k in sorted(by):
    a = [s['anon'] / G for s in by[k]]
    u = [s['shared']['used'] / G for s in by[k]]
    r = [room(s) for s in by[k]]
    print('%4d%s %7d |  %.2f / %.2f / %.2f |  %.2f / %.2f / %.2f |  %.2f / %.2f / %.2f | %4.1f%%' % (
        k, '+' if k == 12 else ' ', len(u), q(a, .5), q(a, .9), max(a), q(u, .5), q(u, .9), max(u),
        q(r, .5), q(r, .1), min(r), 100 * sum(x < KILL for x in r) / len(r)))
caps = collections.Counter(round(s['shared']['max'] / G, 1) for s in live)
print('the shared cap, GiB: samples', dict(caps))

busy = [s for s in live if s['rustc'] >= 7]
print('now: of %d samples at 7 or more rustc, room under 0.7 GiB in %.1f%%' % (len(busy), 100 * sum(room(s) < KILL for s in busy) / len(busy)))
for extra in (1, 2, 4):
    for each in (0.235, 1.42):
        n = sum(room(s) - extra * each < KILL for s in busy)
        print('  %d more at %.3f GiB each: %.1f%%' % (extra, each, 100 * n / len(busy)))
tens = collections.Counter(s['utc'][5:13] for s in live if s['rustc'] >= 10)
print('hours (UTC) with 30 or more samples at 10 or more rustc:', ', '.join('%s: %d' % x for x in sorted(tens.items()) if x[1] >= 30))
low = [s for s in live if room(s) < KILL]
print('samples with room under 0.7 GiB: %d; by trees held:' % len(low), dict(sorted(collections.Counter(len(s.get('held', [])) for s in low).items())))
print('  their largest program, by samples:', collections.Counter((s.get('top') or '?', round(s.get('top_rss', 0) / G)) for s in low).most_common(5))

peak, mean = collections.defaultdict(float), collections.defaultdict(list)
for t, s in S:
    for k, v in (s.get('tree_pss') or {}).items():
        peak[k] = max(peak[k], v / G)
        mean[k].append(v / G)
m = [sum(v) / len(v) for v in mean.values()]
print('\nTREES: %d holders with tree_pss; peak GiB p10/p50/p90/p99 %s; mean %s' % (
    len(peak), ' / '.join('%.2f' % q(list(peak.values()), p) for p in (.1, .5, .9, .99)), ' / '.join('%.2f' % q(m, p) for p in (.1, .5, .9, .99))))
first = [s['utc'] for t, s in S if s.get('tree_pss')]
print('tree_pss from', first[0] if first else None, 'in', len(first), 'samples')

print('\nTHE TRIAL HELD AGAINST LIKE HOURS: each UTC hour since 2026-12-20T08Z, by most rustc seen (10 or more: past the 8 tokens and the ninth), trees held and cap')
rows = []
h = ts('2026-12-20T08:00:00Z')
while h < ts(END):
    x = [s for t, s in S if h <= t < h + 3600 and 'shared' in s and s['shared'].get('used')]
    if len(x) >= 100:
        held = sum(len(s.get('held', [])) for s in x) / len(x)
        rows.append((q([s['rustc'] for s in x], .9), held, min(s['shared']['max'] for s in x) / G, 100 * sum(room(s) < KILL for s in x) / len(x),
                     sum(y - z for z, y, s, _ in P if h <= z < h + 3600 and s == 'slot-wait') / 60 / max(held, .1), q([room(s) for s in x], .1)))
    h += 3600
print('p90 rustc | trees held | least cap |  hours | wait min/tree-h, median hour (all) | room p10, median hour | samples with room under 0.7')
for rn, rf in (('10 or more', lambda r: r >= 10), ('under 10', lambda r: r < 10)):
    for tn, tf in (('under 7.5', lambda x: x < 7.5), ('7.5 or more', lambda x: x >= 7.5)):
        for cn, cf in (('10 or less', lambda c: c <= 10.1), ('over 10', lambda c: c > 10.1)):
            v = [r for r in rows if rf(r[0]) and tf(r[1]) and cf(r[2])]
            if v:
                print('%-10s | %-11s | %-10s | %3d | %5.1f (%s) | %.2f | %.1f%%' % (rn, tn, cn, len(v), q([r[4] for r in v], .5),
                      ' '.join('%.0f' % r[4] for r in v), q([r[5] for r in v], .5), sum(r[3] for r in v) / len(v)))
