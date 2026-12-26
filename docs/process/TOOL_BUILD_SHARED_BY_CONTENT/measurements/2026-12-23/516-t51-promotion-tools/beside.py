# (1) staging's shared builds: how many compiled a tip that was no promotion's snapshot, and their minutes beside a promotion's
# (2) the minutes from a promotion's first finished test build to its first test: its later builds, which its tests stood behind
# usage: python3 -I beside.py <git common dir> <tools' build.log> <FROM ISO UTC> <TO ISO UTC>
import json, glob, re, sys, datetime as D
G, LOG, A, B = sys.argv[1:5]
P = lambda s: D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
runs, shots = [], []
for l in open(f'{G}/l7r-lane/lane.jsonl'):
    if '"tier":"check"' not in l: continue
    v = json.loads(l)
    if v['event'] == 'snapshot': shots.append(v['snapshot'][:10])
    if v['event'] == 'run' and A <= v['utc'] < B and v['id'] != 'check-3555': runs.append((P(v['utc']) - v['minutes'] * 60, P(v['utc'])))
ev, tools = [], []
for f in glob.glob(f'{G}/l7r-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"ev":"Phase"' not in l or not ('/.worktrees/check"' in l or '"name":"l7r-tools"' in l): continue
        try: v = json.loads(l)
        except ValueError: continue
        if v.get('t1', '') < A or 't0' not in v: continue
        x = (P(v['t0']), P(v['t1']), v['step'], v.get('compiled') or 0)
        (tools if v.get('name') == 'l7r-tools' and v['step'] == 'tool-build' else ev).append(x)
ends = {}
for l in open(LOG, errors='replace'):
    if m := re.search(r"building (staging|develop)'s (\w+) from \S+ \((\S+Z)\)", l):
        if A <= m[3] < B: ends[m[1], m[2], P(m[3])] = 'compiled'
    elif m := re.search(r"staging's (\w+) left the line", l):
        for k in reversed(ends):
            if k[:2] == ('staging', m[1]): ends[k] = 'left'; break
free = sorted(tools); got = []
for (br, sha, t), how in sorted(ends.items(), key=lambda x: x[0][2]):
    if how == 'left': continue
    e = next((x for x in free if x[0] >= t - 2), None)
    if e and e[0] - t < 1800: free.remove(e); got.append((br, sha, e[0], e[1]))
over = lambda a, b: sum(max(0, min(b, y) - max(a, x)) for x, y in runs) / 60
for name, sel in (("staging's, a promotion's snapshot", [g for g in got if g[0] == 'staging' and g[1] in shots]),
                  ("staging's, no promotion's", [g for g in got if g[0] == 'staging' and g[1] not in shots]), ("develop's", [g for g in got if g[0] == 'develop'])):
    print(f'{name}: {len(sel)} builds, {sum(g[3] - g[2] for g in sel) / 60:.0f} min, {sum(over(g[2], g[3]) for g in sel):.0f} beside a promotion')
print('entries in the log with no event matched:', sum(h != 'left' for h in ends.values()) - len(got), 'left the line:', sum(h == 'left' for h in ends.values()))
gap = []
for a, b in runs:
    t = [e[0] for e in ev if e[2] == 'test' and a - 3 <= e[0] < b]
    done = [e[1] for e in ev if e[2] == 'build' and e[3] and a - 3 <= e[0] < b]
    if t and done and min(done) < min(t): gap.append((min(t) - min(done)) / 60)
gap.sort(); print(f'first build done to first test: {len(gap)} runs, {sum(gap):.0f} min, median {gap[len(gap) // 2]:.2f}, p90 {gap[int(.9 * len(gap))]:.2f}, max {gap[-1]:.2f}')
