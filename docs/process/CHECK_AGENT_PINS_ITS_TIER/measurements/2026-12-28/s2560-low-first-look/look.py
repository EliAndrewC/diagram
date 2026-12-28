# S2560: trouble.py's two sides again, each kind of trouble in a column of its own and bugs counted at a like age. Read-only.
# usage, from the root of a tree: look.py <side 1> <side 2> [draw <n>]   a side as in trouble.py; `draw` lists n of side 1's bugs, evenly by hand-in
# A cell is tasks with it of those there. Expected: side 1's rate at each size, laid on side 2's own sizes. Ages: a bug counts where it was filed
# within H hours of the hand-in, of the tasks handed in at least H hours before the last hand-in counted.
import sys, io, contextlib, os
args = sys.argv[:]; sys.argv = args[:3]
here = os.path.dirname(os.path.abspath(__file__))
with contextlib.redirect_stdout(io.StringIO()): exec(open(os.path.join(here, '../s2647-model-effort-sheet/trouble.py')).read())
KIND = (('T', 'second builder'), ('R', 'red'), ('B', 'bug filed'))
hits = {t: hit(t) for ts in S for t in ts}
def row(name, a, b): print(f"| {name} | " + ' | '.join(f"{sum(w in hits[t] for t in ts)}/{len(ts)}" for w, _ in KIND for ts in (a, b)) + ' |')
def head(name): print(f"\n| {name} | " + ' | '.join(f"{n}, side {i}" for _, n in KIND for i in (1, 2)) + ' |\n|' + '---|' * 7)
band = lambda t: next(i for i, n in enumerate((1, 90, 280, 580, 1300, 1e9)) if size[t] < n)
NAMES = ('not on develop', '1 to 89', '90 to 279', '280 to 579', '580 to 1299', '1300 and more')
head('lines'); [row(NAMES[i], *([t for t in ts if band(t) == i] for ts in S)) for i in range(6)]; row('all', *S)
for name, key in (('type', lambda t: kind.get(t, '?')), ('place', where)):
    head(name); n = C.Counter(key(t) for t in S[1])
    for c, k in n.most_common():
        if k > 1: row(c, *([t for t in ts if key(t) == c] for ts in S))
    row('those with one on side 2', *([t for t in ts if n[key(t)] == 1] for ts in S))
print()
for w, n in KIND:
    r = [sum(w in hits[t] for t in S[0] if band(t) == i) / max(1, sum(band(t) == i for t in S[0])) for i in range(6)]
    print(f"{n}: expected on side 2 at side 1's rate by size {sum(r[band(t)] for t in S[1]):.1f}, found {sum(w in hits[t] for t in S[1])}")
bug = lambda t: sorted((born[x] - secs(done[t]), x) for x, b in bugs.items() if t in b and 0 <= born.get(x, 0) - secs(done[t]) <= 259200)
end = max(secs(done[t]) for t in S[1])
print('\n| filed within | side 1 | side 2 | side 2 expected by size |\n|---|---|---|---|')
for h in (1, 2, 3, 4):
    old = [[t for t in ts if secs(done[t]) <= end - h * 3600] for ts in S]; near = lambda t: bool(bug(t)) and bug(t)[0][0] <= h * 3600
    r = [sum(near(t) for t in old[0] if band(t) == i) / max(1, sum(band(t) == i for t in old[0])) for i in range(6)]
    print(f"| {h} h | " + ' | '.join(f"{sum(map(near, ts))}/{len(ts)}, {sum(map(near, ts)) / max(1, len(ts)):.1%}" for ts in old) + f" | {sum(r[band(t)] for t in old[1]):.1f} |")
print('\n| lines | price, middle: side 1 | side 2 | minutes start to hand-in, middle: side 1 | side 2 |\n|---|---|---|---|---|')
mins = lambda t: (secs(done[t]) - secs(first[t][0])) / 60
for i in range(6):
    c = [[t for t in ts if band(t) == i] for ts in S]
    if all(c): print(f"| {NAMES[i]} | " + ' | '.join(f"{st.median(map(f, ts)):.0f}{u}" for f, u in ((lambda t: price[t] / 1e3, ' k'), (mins, '')) for ts in c) + ' |')
# the typical price of side 2 against side 1's tasks of its own sizes, each side drawn again 2,000 times within a size
import random, math
random.seed(1); G2 = [[[math.log(price[t]) for t in ts if band(t) == i and price[t] > 0] for i in range(6)] for ts in S]
def less(draw): return sum(len(b) * (st.mean(draw(b)) - st.mean(draw(a))) for a, b in zip(*G2) if a and b) / sum(len(b) for a, b in zip(*G2) if a)
x = sorted(less(lambda v: random.choices(v, k=len(v))) for _ in range(2000)); pct = lambda v: f"{math.exp(v) - 1:+.1%}"
print(f"\ntypical price, side 2 against side 1 at the same sizes: {pct(less(lambda v: v))}, 95% range {pct(x[50])} to {pct(x[1949])}")
print('\nside 2, its bugs: ' + '; '.join(f"{t} ({size[t]} lines) by {', '.join(x for _, x in bug(t))}" for t in S[1] if bug(t)))
print('side 2, the largest: ' + ', '.join(f"{t} {size[t]} {where(t)} {hits[t]}" for t in sorted(S[1], key=lambda t: -size[t])[:25]))
if args[3:4] == ['draw']:
    b = sorted((done[t], t) for t in S[0] if bug(t)); n = int(args[4])
    print('drawn: ' + ' '.join(f"{b[int((k + .5) * len(b) / n)][1]}:{bug(b[int((k + .5) * len(b) / n)][1])[0][1]}" for k in range(n)))
