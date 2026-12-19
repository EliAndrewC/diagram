"""One window's hours as JSON (489 T81), read-only, by trial.py's own joins: holds, mean rustc, the three waits, each kind's builds.

    python3 -I raw.py <since> <until> > <file>
"""
import contextlib, io, json, os, statistics, sys

TRIAL = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'trial.py')
g = {'__name__': 'trial'}
with contextlib.redirect_stdout(io.StringIO()):
    exec(compile(open(TRIAL).read(), TRIAL, 'exec'), g)
hours = {}


def row(t):
    at = g['datetime'].datetime.fromtimestamp(int(t // 3600) * 3600, g['datetime'].timezone.utc).strftime('%m-%d %H')
    return hours.setdefault(at, dict(holds=0, slot=0.0, token=0.0, neither=0.0, rustc=[], kinds={}))


for h in g['holds']:
    row(h['a'])['holds'] += 1
for h in g['wide']:
    row(h['a'])['kinds'].setdefault(h['step'], []).append(round(h['b'] - h['a'], 2))
for w in g['waits']:
    end, start = g['off'](w['clone'], w['b']), g['off'](w['clone'], w['a'])
    row(w['a'])['neither' if min(end, start) > 3 else 'slot' if end <= start else 'token'] += w['b'] - w['a']
for s in g['samples']:
    row(s[0])['rustc'].append(s[3])
for h in hours.values():
    h['rustc'] = round(statistics.mean(h['rustc']), 1) if h['rustc'] else 0.0
json.dump(hours, sys.stdout, sort_keys=True)
