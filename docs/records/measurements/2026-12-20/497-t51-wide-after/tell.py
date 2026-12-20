# 497 T51: the slot telling of one-crate builds and checks read from the Phase lines themselves, since 497 T46 writes why a
# build was told wide (its `wide` field): tell.py <from> <to>. Pool trees (/.worktrees/b<n>) alone, as 497 T46's record.
import json, sys, glob, os, collections
from datetime import datetime

LO, HI = sys.argv[1:3]
P = lambda x: datetime.fromisoformat(x.replace('Z', '') + '+00:00').timestamp()
rows = collections.defaultdict(list)
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    if os.path.getmtime(f) < P(LO) - 86400:
        continue
    for l in open(f, errors='replace'):
        if '"Phase"' not in l or '/.worktrees/b' not in l:
            continue
        try:
            r = json.loads(l)
        except Exception:
            continue
        if LO <= str(r.get('t0', '')) < HI and r.get('step') in ('slot-tell', 'build', 'check', 'slot-wait'):
            r['a'], r['b'] = P(r['t0']), P(r['t1'])
            rows[r['clone']].append(r)


def reason(w):
    # one wide entry's reason: the text after its last ': ' ("2 more" has none)
    return w.rsplit(': ', 1)[1] if ': ' in w else None


def kind(w):
    # what moved: a path dependency's sources, a dependency line, or the crate's own (no dependency named)
    head = w.rsplit(': ', 1)[0]
    if ' = ' in head:
        return 'a dependency line'
    if head.startswith('rust/') or head.startswith('.') or '/' in head:
        return 'a path crate' if head.startswith('rust/') else head
    return head


told = collections.Counter(); wmin = collections.Counter(); why = collections.Counter(); whyw = collections.Counter()
first = collections.Counter(); firstw = collections.Counter(); shortmany = []; nolist = []; srcs = []; widen = collections.Counter(); nowide = 0
trees = set(); hours = (P(HI) - P(LO)) / 3600
for c, ev in rows.items():
    ev.sort(key=lambda r: r['a'])
    for i, r in enumerate(ev):
        if r['step'] not in ('build', 'check') or len(r.get('crates') or []) != 1:
            continue
        tell = next((x for x in reversed(ev[max(0, i - 6):i + 3]) if x['step'] == 'slot-tell'
                     and x.get('crates') == r['crates'] and abs(x['b'] - r['a']) < 3), None)
        if tell is None:
            continue
        trees.add(c)
        n = r.get('compiled')
        ww = sum(x['b'] - x['a'] for x in ev if x['step'] == 'slot-wait' and x['a'] >= r['a'] - 1 and x['b'] <= r['b'] + 1)
        cn = 'compiled ?' if n is None else 'compiled %d' % min(n, 2) + ('+' if n >= 2 else '')
        k = (r['step'], 'told wide' if tell['code'] == 1 else 'told short', cn)
        told[k] += 1; wmin[k] += ww
        if tell['code'] == 0 and (n or 0) > 1:
            shortmany.append((r['t0'][5:19], c.split('/')[-1], r['crates'][0], n, round(r['b'] - r['a'] - ww)))
        if tell['code'] == 1 and n == 1:
            w = tell.get('wide')
            if not w:
                nowide += 1; nolist.append((r['t0'][5:16], c.split('/')[-1], r['step'], tell.get('make'))); continue
            if reason(w[0]) == 'its sources moved' and len(srcs) < 12:
                srcs.append((r['t0'][5:19], c.split('/')[-1], r['step'], r['crates'][0], w[:3], round(ww)))
            rs = sorted({reason(x) for x in w if reason(x)})
            key = (r['step'], ' + '.join(rs))
            why[key] += 1; whyw[key] += ww
            f0 = w[0]; fk = (r['step'], reason(f0), kind(f0))
            first[fk] += 1; firstw[fk] += ww
            widen[len(w) if not w[-1].endswith('more') else len(w) - 1 + int(w[-1].split()[0])] += 1

print('window', LO, HI, '%.2f h' % hours, 'pool trees', len(trees))
print('--- one-crate builds and checks, by telling and crates compiled (count, minutes waited for a slot)')
for k in sorted(told):
    print(told[k], '%.0f min' % (wmin[k] / 60), k)
w1 = [k for k in told if k[1] == 'told wide' and k[2] == 'compiled 1']
print('told wide, compiled one:', sum(told[k] for k in w1), '%.0f min' % (sum(wmin[k] for k in w1) / 60),
      'per hour %.1f, %.1f min' % (sum(told[k] for k in w1) / hours, sum(wmin[k] for k in w1) / 60 / hours))
print('of them with no wide field:', nowide)
print('   by hour, tree, step, make:', collections.Counter((x[0][:8], x[1]) for x in nolist).most_common(), collections.Counter(x[2:] for x in nolist).most_common())
print('--- why (told wide, compiled one): the set of reasons its wide field names')
for k, n in sorted(why.items(), key=lambda x: -whyw[x[0]]):
    print(n, '%.0f min' % (whyw[k] / 60), k)
print('--- its first named entry: reason, what')
for k, n in sorted(first.items(), key=lambda x: -firstw[x[0]]):
    print(n, '%.0f min' % (firstw[k] / 60), k)
print('--- entries named in the wide field:', sorted(widen.items()))
print('--- told short, compiled over one crate:', len(shortmany))
for s in shortmany:
    print('  ', *s)
print('--- told wide on its sources moved, compiled one (first 12)')
for x in srcs:
    print('  ', *x)
