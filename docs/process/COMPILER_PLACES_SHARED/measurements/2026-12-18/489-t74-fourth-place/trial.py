"""The fourth wide place's trial (489 T74): one window's slot waits, token waits, builds and memory, read-only.

    python3 -I trial.py <since> <until>        # UTC, 2026-12-17T21:00:00Z

Reads the slots' start marks (holds.jsonl), the event logs' Phase lines and the sampler's 10 s rows. Run it on a window before the
fourth place and on one after, and compare: a fourth place may move waiting from the slot to the compiler token, so both are printed.
"""
import bisect, collections, datetime, glob, json, os, statistics, sys

SLOTS = os.path.expanduser('~/.cache/l7r-build-slots')
EVENTS = '/diagram/.git/l7r-events'
GIB = 2 ** 30
WIDE = ('wide', 'overflow', 'room', 'room-2')
APART = ('slot-wait', 'slot-tell', 'slot-small')


def stamp(text):
    form = '%Y-%m-%dT%H:%M:%S.%fZ' if '.' in text else '%Y-%m-%dT%H:%M:%SZ'
    return datetime.datetime.strptime(text, form).replace(tzinfo=datetime.timezone.utc).timestamp()


def rows(paths, has):
    for path in paths:
        with open(path, errors='replace') as lines:
            for line in lines:
                if has in line:
                    try:
                        yield json.loads(line)
                    except ValueError:
                        pass


def spread(values):
    v = sorted(values)
    if not v:
        return 'none'
    return f'n={len(v)} median={statistics.median(v):.1f} p90={v[int(len(v) * .9)]:.1f} max={v[-1]:.1f}'


since, until = stamp(sys.argv[1]), stamp(sys.argv[2])
inside = lambda t: since <= t < until

holds = []
for h in rows([p for p in (SLOTS + '/holds.1.jsonl', SLOTS + '/holds.jsonl') if os.path.exists(p)], '"Hold"'):
    h['a'] = stamp(h['t0'])
    if inside(h['a']):
        holds.append(h)
seen, phases = set(), collections.defaultdict(list)
waits = []
for p in rows(glob.glob(EVENTS + '/*.jsonl'), '"Phase"'):
    if p.get('src') != 'rust' or p.get('scratch'):
        continue
    p['a'], p['b'] = stamp(p['t0']), stamp(p['t1'])
    key = (p.get('clone'), p['step'], p['t0'], p['t1'], str(p.get('crates')), p.get('name'))
    if p['b'] < since or p['a'] >= until + 3600 or key in seen:
        continue
    seen.add(key)
    if p['step'] == 'slot-wait' and inside(p['a']):
        waits.append(p)
    elif p['step'] not in APART:
        phases[(p.get('clone'), p['step'])].append(p)
for v in phases.values():
    v.sort(key=lambda p: p['b'])

# a hold ends where the first line of its clone, step and crates (a tool build's name) that ends after it does
for h in holds:
    names = 'name' if h['step'] in ('tool-build', 'guard-cases') else 'crates'
    h['b'] = None
    for p in phases.get((h['clone'], h['step']), []):
        if p['b'] >= h['a'] and p['a'] <= h['a'] + 60 and (h['step'] == 'test' or p.get(names) == h.get(names)):
            h['b'] = p['b']
            break

hours = (until - since) / 3600
print(f'window {sys.argv[1]} to {sys.argv[2]}, {hours:.1f} h; holds {len(holds)}, no end found {sum(h["b"] is None for h in holds)}')
print('takes by place', dict(collections.Counter(h['slot'] for h in holds)))

# A WAIT FOR A SLOT ends at its hold's mark; A WAIT FOR A TOKEN begins at it (slot.rs `joined`); one with neither is apart
by = collections.defaultdict(list)
for h in holds:
    by[h['clone']].append(h['a'])
for v in by.values():
    v.sort()


def off(clone, t):
    v = by.get(clone, [])
    i = bisect.bisect(v, t)
    return min((abs(x - t) for x in v[max(0, i - 1):i + 1]), default=9e9)


kinds = collections.defaultdict(list)
for w in waits:
    end, start = off(w['clone'], w['b']), off(w['clone'], w['a'])
    kinds['neither' if min(end, start) > 3 else 'slot' if end <= start else 'token'].append(w['b'] - w['a'])
for k in ('slot', 'token', 'neither'):
    print(f'waits: {k:8s} total={sum(kinds[k]):.0f} s, {sum(kinds[k]) / hours:.0f} s an hour; {spread(kinds[k])}')

# each kind of wide build's seconds from its take to its end, the token wait in it: what sharing the cores and the tokens costs
wide = [h for h in holds if h['slot'] in WIDE and h['b'] is not None]
edges = sorted([(h['a'], 1) for h in wide] + [(h['b'], -1) for h in wide])
times, counts, n = [], [], 0
for t, d in edges:
    n += d
    times.append(t)
    counts.append(n)
held = lambda t: counts[bisect.bisect(times, t) - 1] if bisect.bisect(times, t) else 0
print('wide builds, seconds from take to end')
for step in sorted({h['step'] for h in wide}):
    print(f'  {step:12s} {spread([h["b"] - h["a"] for h in wide if h["step"] == step])}')
print('  by wide builds already running at the take (test builds)')
for k in range(4):
    print(f'    {k}: {spread([h["b"] - h["a"] for h in wide if h["step"] == "build" and held(h["a"] - .001) == k])}')

samples = []
for s in rows(sorted(glob.glob(EVENTS + '/samples/mem-samples*.jsonl')), '"anon"'):
    t = stamp(s['utc'])
    if inside(t):
        samples.append((t, s['anon'] / GIB, (s.get('shared') or {}).get('used', 0) / GIB, s.get('rustc', 0), s.get('oom_kill', 0), s['max'] / GIB))
if samples:
    print(f'memory: {len(samples)} samples, limit {min(s[5] for s in samples):.1f} to {max(s[5] for s in samples):.1f} GiB, oom_kill counter {min(s[4] for s in samples)} to {max(s[4] for s in samples)}')
    print(f'  all            anon GiB {spread([s[1] for s in samples])}; every container {spread([s[2] for s in samples])}; rustc {spread([s[3] for s in samples])}')
    for k in range(5):
        at = [s for s in samples if held(s[0]) == k]
        print(f'  {k} wide builds  anon GiB {spread([s[1] for s in at])}; rustc {spread([s[3] for s in at])}')
