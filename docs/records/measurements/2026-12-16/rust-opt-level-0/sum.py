# 477 T661: per-test times of the serial runs, o0 against o2, by crate: the sum, the tests at 1 s or more, the largest ratios.
# usage: python3 -I sum.py <out dir> <tag>
import json, sys, os
out, tag = sys.argv[1], sys.argv[2]
def read(cfg, c):
    d = {}
    for line in open(os.path.join(out, cfg, f'ser-{tag}', f'{c}.json')):
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get('type') == 'test' and e.get('event') in ('ok', 'failed'):
            d[e['name']] = (e.get('exec_time', 0.0), e['event'])
    return d
for c in ('lane', 'land', 'task'):
    a, b = read('o0', c), read('o2', c)
    common = [n for n in a if n in b]
    s0 = sum(a[n][0] for n in common); s2 = sum(b[n][0] for n in common)
    f0 = sum(1 for n in a if a[n][1] == 'failed'); f2 = sum(1 for n in b if b[n][1] == 'failed')
    big = [n for n in common if max(a[n][0], b[n][0]) >= 1.0]
    print(f'{c}: tests {len(a)}/{len(b)} failed {f0}/{f2}; sum o0 {s0:.1f}s o2 {s2:.1f}s ratio {s0/s2:.2f}; '
          f'tests >=1s {len(big)}: o0 {sum(a[n][0] for n in big):.1f}s o2 {sum(b[n][0] for n in big):.1f}s; '
          f'under 1s: o0 {s0-sum(a[n][0] for n in big):.1f}s o2 {s2-sum(b[n][0] for n in big):.1f}s')
    for n in sorted(common, key=lambda n: -abs(a[n][0] - b[n][0]))[:5]:
        print(f'   {a[n][0]:8.2f} {b[n][0]:8.2f}  {n}')
