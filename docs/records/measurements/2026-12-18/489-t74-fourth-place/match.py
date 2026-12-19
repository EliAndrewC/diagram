"""The trial's hours matched by how busy they were (489 T81), read-only, over two files raw.py wrote.

    python3 -I match.py <before.json> <after.json>

Before leaves out the cold-cache hours of 2026-12-17 (to 21:00Z) and hours with no hold. Pooled: every hour at or past a cut-off. Paired:
each hour after against the hours before whose mean rustc count is within NEAR of it, weighted by the after hour's holds.
"""
import json, statistics, sys

CUTS = (4.0, 4.5, 5.0, 5.3)
KINDS = ('build', 'check', 'cover-build', 'tool-build')


def load(path):
    return [dict(h, at=at) for at, h in sorted(json.load(open(path)).items()) if h['holds'] and not ('12-17 00' <= at < '12-17 21')]


before, after = load(sys.argv[1]), load(sys.argv[2])
TWO, ALL = ('slot', 'token'), ('slot', 'token', 'neither')
secs = lambda hours, parts: sum(h[p] for h in hours for p in parts)
each = lambda hours, parts: secs(hours, parts) / sum(h['holds'] for h in hours)


def pairs(base, cut, near):
    got = [(a, [b for b in base if b['rustc'] >= cut and abs(b['rustc'] - a['rustc']) <= near + 1e-9]) for a in after if a['rustc'] >= cut]
    return [(a, m) for a, m in got if m]


def line(base, cut, near, parts):
    p = pairs(base, cut, near)
    if not p:
        return 'no pair'
    n = sum(a['holds'] for a, _ in p)
    was, now = sum(each(m, parts) * a['holds'] for a, m in p) / n, each([a for a, _ in p], parts)
    hwas, hnow = statistics.mean(secs(m, parts) / len(m) for _, m in p), statistics.mean(secs([a], parts) for a, _ in p)
    low = sum(each([a], parts) < each(m, parts) for a, m in p)
    return f'{len(p)} h, {low} lower; a hold {was:.1f} to {now:.1f} ({100 * (now / was - 1):+.0f}%); an hour {hwas:.0f} to {hnow:.0f} ({100 * (hnow / hwas - 1):+.0f}%)'


for name, parts in (('slot and token', TWO), ('slot, token and neither', ALL)):
    print(f'== {name}')
    for cut in CUTS:
        b, a = [h for h in before if h['rustc'] >= cut], [h for h in after if h['rustc'] >= cut]
        print(f'pooled >= {cut}: {len(b)} h before, {len(a)} after; a hold {each(b, parts):.1f} to {each(a, parts):.1f} ({100 * (each(a, parts) / each(b, parts) - 1):+.0f}%)')
    for near in (0.1, 0.2, 0.3):
        for cut in CUTS:
            print(f'paired within {near} >= {cut}: {line(before, cut, near, parts)}')
    print('paired within 0.2, one before hour left out')
    for out in [b for b in before if b['rustc'] >= 4.5]:
        rest = [b for b in before if b is not out]
        for cut in (4.0, 5.3):
            print(f'  without {out["at"]}Z (rustc {out["rustc"]}) >= {cut}: {line(rest, cut, 0.2, parts)}')
print('== builds, paired within 0.2 (raw seconds of the paired hours, each hour once)')
for cut in CUTS:
    p = pairs(before, cut, 0.2)
    base = {b['at']: b for _, m in p for b in m}.values()
    for k in KINDS:
        b, a = [s for h in base for s in h['kinds'].get(k, [])], [s for h, _ in p for s in h['kinds'].get(k, [])]
        if a and b:
            print(f'>= {cut} {k:12s} median {statistics.median(b):.1f} ({len(b)}) to {statistics.median(a):.1f} ({len(a)}), mean {statistics.mean(b):.1f} to {statistics.mean(a):.1f}')
