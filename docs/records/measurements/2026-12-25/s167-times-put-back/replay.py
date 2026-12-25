# The handouts S138's file_times.py counts - those of b1 to b11 that followed a hand-in, since a time - replayed by the rule of
# built_times.rs: the note is the commit handed in, and a library file that holds that commit's content again at the handout has its time
# back, unless a build ran in the tree between the hand-in's commit and the handout. The builds are the event logs' Phase lines, steps
# `build` and `tool-build`, that compiled something or failed.
# usage: python3 replay.py "<since, the clone's local time>"
import glob, json, re, subprocess, sys
from datetime import datetime
from functools import lru_cache

def g(*a): return subprocess.run(['git', '-C', '/diagram', *a], capture_output=True, text=True).stdout

@lru_cache(None)
def diff(a, b):
    return frozenset(p for p in g('diff', '--name-only', a, b, '--', 'rust').split('\n') if p.endswith('.rs') and 'tests' not in p)

builds = {}
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f, errors='replace'):
        if '"Phase"' not in l or 'build"' not in l: continue
        try: e = json.loads(l)
        except ValueError: continue
        if e.get('step') in ('build', 'tool-build') and (e.get('code') or e.get('compiled', 1)):
            t = datetime.fromisoformat(e['t0'].replace('Z', '+00:00')).timestamp()
            builds.setdefault(e.get('clone', '').split('/')[-1], []).append(t)
n = new = left = base = baseleft = 0
for k in range(1, 12):
    work = None
    for l in reversed(g('-C', f'/diagram/.worktrees/b{k}', 'reflog', '--date=iso', '-600').split('\n')):
        m = re.match(r'(\w+) HEAD@\{(.{25})\}: (.*)', l)
        if not m: continue
        sha, t, msg = m.groups(); at = datetime.strptime(t, '%Y-%m-%d %H:%M:%S %z').timestamp()
        if msg.startswith('commit'): work, seen, since = sha, [sha], at
        elif 'to task/' in msg:
            if work and t >= sys.argv[1]:
                moved = set(diff(work + '^', work))
                for a, b in zip(seen, seen[1:]): moved |= diff(a, b)
                real = diff(work, sha); same = moved - real
                b = any('shared/base/' in p for p in same) and not any('shared/base/' in p for p in real)
                built = any(since < x < at for x in builds.get(f'b{k}', []))
                n += 1; new += bool(same); base += b; left += bool(same) and built; baseleft += b and built
            work = None
        elif work: seen.append(sha)
print('handouts after a hand-in', n)
print('with a library file given a new time at the same content: before', new, '| by the rule', left)
print('with one of l7r_base so, and no real change there: before', base, '| by the rule', baseleft)
