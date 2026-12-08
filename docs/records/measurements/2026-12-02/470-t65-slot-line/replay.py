# 470 T65: prices the build-slot line's options on 2026-12-02's samples (00:00-13:38:58Z, 470 T62's window), replaying the
# sampler's rules under 470 T62's per-reason ups (adjust.rs), the mean builder count each option gives.
# argv: samples.jsonl phases.jsonl
# Options:
#   now      the reading as recorded (every pool tree's wait), line 3.0
#   builder  the reading times the share of its wait-seconds during which OTHER BUILDERS held the slots (each wait-second split
#            by the holders then: other builder trees / every other holder - tier, lane, clone), line 3.0
#   line=X   the reading as recorded, the line moved to X
#   falsify  line 3.0, and a slot step given back an hour after it where the reading then is no lower than at the step
#            (the audit's falsifier), the slot down then held off for an hour
#   off      no slot down at all (the upper bound)
# Each option is replayed twice: STATIC (the recorded readings, which were taken at the count that ran) and MODELED (where the
# replayed count c passes the trees the sample held h, the slot reading scaled by the day's median at c over the median at h,
# and c - h trees' 0.25 GiB base each added to the memory readings, 470 T40's 0.2-0.3 a tree).
import json, sys, bisect, collections, statistics
from datetime import datetime, UTC
f = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
iso = lambda t: datetime.fromtimestamp(t, UTC).strftime('%H:%M:%SZ')
GIB = 1073741824
A, B = f('2026-12-02T00:00:00Z'), f('2026-12-02T13:38:59Z')

# --- the Phase lines: waits of the pool trees, holds of every tree
HOLD = {'build', 'cover-build', 'tool-build', 'prewarm', 'lint'}
cat = lambda n: 'lane' if n.endswith('-land') else 'tier' if n.endswith('-check') else 'clone' if n == 'diagram-backlog' else 'builder'
wait = collections.defaultdict(list); hold = collections.defaultdict(list)
for l in open(sys.argv[2]):
    try: v = json.loads(l)
    except Exception: continue
    if v.get('src') != 'rust' or v.get('scratch'): continue
    n = v.get('clone', '').split('/')[-1]
    try: a, b = f(v['t0']), f(v['t1'])
    except Exception: continue
    if b < A - 900 or a > B: continue
    s = v.get('step')
    if s == 'slot-wait': wait[n].append((a, b))
    elif s in HOLD: hold[n].append((a, b))
def sub(iv, cut):
    out = []
    for a, b in iv:
        segs = [(a, b)]
        for c, d in cut:
            ns = []
            for x, y in segs:
                if d <= x or c >= y: ns.append((x, y))
                else:
                    if c > x: ns.append((x, c))
                    if d < y: ns.append((d, y))
            segs = ns
        out += segs
    return out
held_iv = {n: sub(iv, wait.get(n, [])) for n, iv in hold.items()}
# per second: holders by tree
S0 = int(A) - 900; NS = int(B) - S0 + 2
by_tree = {n: bytearray(NS) for n in held_iv}
for n, iv in held_iv.items():
    arr = by_tree[n]
    for a, b in iv:
        for s in range(max(0, int(a) - S0), min(NS, int(b) - S0)): arr[s] = 1
# per second: builder-tree wait seconds, all and builder-caused (fractional), unattributed (no other holder seen)
w_all = [0.0] * NS; w_b = [0.0] * NS; w_un = [0.0] * NS
share = collections.Counter()
for n, ws in wait.items():
    if cat(n) != 'builder': continue
    others = [(m, by_tree[m]) for m in by_tree if m != n]
    for a, b in ws:
        for s in range(max(0, int(a) - S0), min(NS, int(b) - S0)):
            hs = [cat(m) for m, arr in others if arr[s]]
            w_all[s] += 1
            if not hs: w_un[s] += 1; continue
            k = sum(1 for h in hs if h == 'builder') / len(hs)
            w_b[s] += k
            for h in hs: share[h] += 1 / len(hs)
def cum(x):
    c = [0.0]
    for v in x: c.append(c[-1] + v)
    return c
C_all, C_b, C_un = cum(w_all), cum(w_b), cum(w_un)
win = lambda C, t: C[min(NS, int(t) - S0)] - C[max(0, int(t) - 600 - S0)]
tot = sum(share.values())
print(f'builder wait-seconds in the window {sum(w_all):.0f} ({sum(w_all)/60:.0f} min); other holders seen in {100*(1-sum(w_un)/max(1,sum(w_all))):.0f}% of them')
print('  slot-seconds held by others while a builder waited, each wait-second split: ' + ', '.join(f'{k} {100*v/tot:.0f}%' for k, v in share.most_common()))

# --- the samples
rows = []
for l in open(sys.argv[1]):
    try: r = json.loads(l)
    except Exception: continue
    u = r.get('utc', '')
    if not u.startswith('2026-12-02'): continue
    t = f(u)
    if t > B: continue
    busy = [o for o in (r.get('others') or []) if (o.get('io_full') or [0, 0])[1] > 3.0 or (o.get('cpu_cores') or 0) > 2.0]
    h = (r.get('host') or {}).get('io_full'); host = h[2] if h else None
    sw = r.get('slot_wait') or {}; slot = sw.get('per_tree_hour')
    sh = r.get('shared') or {}; room = (sh['max'] - sh['used']) / GIB if 'max' in sh and 'used' in sh else None
    mu = r.get('mem_use') or {}; over = (mu['used'] - mu['line']) / GIB if 'used' in mu and 'line' in mu else None
    p = r.get('pids') or {}; pshort = ('current' in p and 'max' in p and p['max'] and p['current'] > 0.5 * p['max'])
    trees = len(r.get('held') or [])
    sb = None
    if slot is not None:
        a_ = win(C_all, t)
        k = (win(C_b, t) / a_) if a_ > 0 else 0.65
        sb = slot * k
    rows.append(dict(t=t, busy=bool(busy), host=host, slot=slot, slotb=sb, room=room, over=over, pids=pshort, h=trees))
T = [r['t'] for r in rows]; n = len(rows)
print(f'samples {n}, {iso(T[0])} to {iso(T[-1])}')
med = {}
for k in range(1, 7):
    xs = [r['slot'] for r in rows if r['h'] == k and r['slot'] is not None]
    xb = [r['slotb'] for r in rows if r['h'] == k and r['slotb'] is not None]
    if xs:
        med[k] = statistics.median(xs)
        q = statistics.quantiles(xs, n=4)
        print(f'  {k} trees held: {len(xs):4} samples; reading median {med[k]:.1f} (p25 {q[0]:.1f}, p75 {q[2]:.1f}), over 3.0 {100*sum(x>3 for x in xs)/len(xs):.0f}%; '
              f'builder-caused median {statistics.median(xb):.1f}, over 3.0 {100*sum(x>3 for x in xb)/len(xb):.0f}%')
med.setdefault(4, med.get(3, 5.2) * 1.3)

def view(rows, count, opt):
    """Each sample's readings as the option and the replayed count see them."""
    out = []
    for r in rows:
        c = count
        s = r['slotb'] if opt.startswith('builder') else r['slot']
        room, over = r['room'], r['over']
        if MODEL and r['h'] >= 1 and c > r['h']:
            if s is not None and r['h'] in med and c in med: s = s * med[c] / med[r['h']]
            extra = 0.25 * (c - r['h'])
            room = room - extra if room is not None else None
            over = over + extra if over is not None else None
        out.append((s, room, over))
    return out

def run(opt, line=3.0):
    # the readings depend on the count (MODELED), so the windows are re-read from a per-count view
    views = {c: view(rows, c, opt) for c in (2, 3, 4)}
    def held(i, c, window, ok):
        frm = T[i] - window
        j = bisect.bisect_left(T, frm)
        if T[0] > frm + 10: return False
        return all(ok(rows[k], views[c][k]) for k in range(j, i + 1))
    slot_over = lambda r, v: v[0] is not None and v[0] > line
    memshort = lambda r, v: v[1] is not None and v[1] < 3.04
    past = lambda r, v: v[2] is not None and v[2] > 0
    count, last, owed, log, area = 4, None, collections.Counter(), [], 0.0
    hold_off = 0; falsify = []  # (due, reading at the step)
    for i in range(n):
        t = T[i]
        if i: area += count * (t - T[i - 1])
        c = count
        d = dict(busy=rows[i]['busy'],
                 host=held(i, c, 600, lambda r, v: r['host'] is not None and r['host'] > 5.0),
                 slot=opt != 'off' and t >= hold_off and held(i, c, 600, slot_over),
                 mem=memshort(rows[i], views[c][i]) or held(i, c, 180, past),
                 pids=rows[i]['pids'])
        if last is not None and t < last + 600: continue
        down = any(d.values())
        if count > 2 and down:
            k = next(k for k in ['mem', 'pids', 'host', 'busy', 'slot'] if d[k])
            owed[k] += 1; count -= 1; last = t; log.append((iso(t), count, '+'.join(x for x in d if d[x])))
            if k == 'slot' and opt.endswith('falsify'): falsify.append((t + 3600, views[c][i][0]))
            continue
        if opt.endswith('falsify') and falsify and t >= falsify[0][0] and owed['slot'] > 0 and count < 4:
            due, r0 = falsify.pop(0)
            now = views[c][i][0]
            others_down = any(d[k] for k in d if k != 'slot')
            if now is not None and r0 is not None and now >= r0 and not others_down:
                owed['slot'] -= 1; count += 1; last = t; hold_off = t + 3600
                log.append((iso(t), count, f'falsified:slot {r0:.1f}->{now:.1f}')); continue
        if count >= 4 or down: continue
        u = dict(busy=held(i, c, 600, lambda r, v: not r['busy']),
                 host=held(i, c, 1200, lambda r, v: r['host'] is not None and r['host'] < 3.0),
                 slot=opt == 'off' or held(i, c, 600, lambda r, v: not slot_over(r, v)),
                 mem=held(i, c, 600, lambda r, v: not memshort(r, v) and not past(r, v)),
                 pids=held(i, c, 600, lambda r, v: not r['pids']))
        if all(u.values()):
            ks = [k for k in ['mem', 'pids', 'host', 'busy', 'slot'] if owed[k] > 0]
            if ks: owed[ks[0]] -= 1
            count += 1; last = t; log.append((iso(t), count, 'all-calm')); continue
        for k in ['mem', 'pids', 'host', 'busy', 'slot']:
            if owed[k] > 0 and u[k]:
                owed[k] -= 1; count += 1; last = t; log.append((iso(t), count, 'back:' + k)); break
    downs = collections.Counter(e[2].split('+')[0] for e in log if not e[2].startswith(('back', 'all', 'fals')))
    return log, area / (T[-1] - T[0]), downs

OPTS = [('now', 'now', 3.0), ('builder', 'builder', 3.0)] + [(f'line={x}', 'now', x) for x in (3.9, 5.2, 6.0, 6.7, 9.0)] + \
       [('falsify', 'falsify', 3.0), ('off', 'off', 3.0)] + \
       [(f'builder line={x}', 'builder', x) for x in (3.9, 5.2)] + [('builder+falsify', 'builder-falsify', 3.0)]
for MODEL in (False, True):
    print(f'\n=== {"MODELED" if MODEL else "STATIC"} replay ===')
    for name, opt, line in OPTS:
        log, mean, downs = run(opt, line)
        print(f'{name:10} mean count {mean:.2f}, {len(log)} steps; downs by first reason {dict(downs)}')
        if name in ('builder', 'line=6.0', 'falsify') or (name == 'now' and not MODEL):
            for e in log: print('     ', *e)
