# staging's shared builds that compiled on after staging had moved to other tool sources: the minutes past that move, and the pool trees
# handed out at the left tip (they stand there, and would build their own tool)
# usage: python3 -I cuts.py <git common dir> <tools' build.log> <tool-source.sh> <FROM ISO UTC> <TO ISO UTC>
import json, glob, re, subprocess as S, sys, datetime as D
G, LOG, LIB, A, B = sys.argv[1:6]
P = lambda s: D.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
git = lambda *a: S.run(['git', '-C', G, *a], capture_output=True, text=True)
SRC = S.run(['bash', '-c', '. "$1"; printf "%s\\n" "${TOOLS_SOURCES[@]}"', '_', LIB], capture_output=True, text=True).stdout.split('\n')[:-1]
moves = []
for l in git('reflog', 'show', '--date=unix', '--format=%H %gd', 'staging').stdout.splitlines():
    if m := re.match(r'(\w+) .*@\{(\d+)\}', l): moves.append((int(m[2]), m[1]))
moves.sort()
tools = []
for f in glob.glob(f'{G}/l7r-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"name":"l7r-tools"' not in l or '"step":"tool-build"' not in l: continue
        try: v = json.loads(l)
        except ValueError: continue
        if 't0' in v and v.get('t1', '') >= A: tools.append((P(v['t0']), P(v['t1'])))
starts = []
for l in open(LOG, errors='replace'):
    if m := re.search(r"building (staging|develop)'s (\w+) from \S+ \((\S+Z)\)", l):
        if A <= m[3] < B: starts.append([m[1], m[2], P(m[3]), True])
    elif m := re.search(r"staging's (\w+) left the line", l):
        for k in reversed(starts):
            if k[0] == 'staging' and k[1] == m[1]: k[3] = False; break
free = sorted(tools); got = []
for br, sha, t, ok in sorted(starts, key=lambda x: x[2]):
    e = ok and next((x for x in free if x[0] >= t - 2 and x[0] - t < 1800), None)
    if e: free.remove(e); got.append((br, sha, *e))
stood = {}  # a pool tree's HEAD moves: [(when, to, the branch's own words)]
for h in glob.glob(f'{G}/worktrees/b*/logs/HEAD') + glob.glob(f'{G}/worktrees/light*/logs/HEAD'):
    rows = stood.setdefault(h, [])
    for l in open(h, errors='replace'):
        if m := re.match(r'\w+ (\w+) .*> (\d+) ', l): rows.append((int(m[2]), m[1][:10]))
standing = lambda sha, t: any(r and max((x for x in r if x[0] <= t), default=(0, ''))[1] == sha for r in stood.values())
n = cut = 0; mins = heldm = total = 0; held = 0; prev = False
for br, sha, a, b in got:
    if br != 'staging': continue
    n += 1; total += (b - a) / 60
    at = next((t for t, h in moves if a <= t < b and git('diff', '--quiet', sha, h, '--', *SRC).returncode == 1), None)
    if at is None or prev: prev = False; continue
    if standing(sha, at): held += 1; heldm += (b - at) / 60; continue
    print(sha, round((b - at) / 60, 1), 'min left')
    prev = True; cut += 1; mins += (b - at) / 60
print(f'{n} staging builds that compiled, {total:.0f} min; moved past with no tree standing there: {cut}, {mins:.0f} min left to run (an upper bound: the crates under way finish)')
print(f'moved past with a pool tree standing at the tip: {held}, {heldm:.0f} min left to run')
print('staging moves in the reflog:', len(moves), 'first', D.datetime.fromtimestamp(moves[0][0], D.timezone.utc) if moves else None)
