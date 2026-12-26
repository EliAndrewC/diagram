# per build: the crates its task's own commit(s) changed (the hand-in's diff against its first parent), and the rebuild that edit
# alone owes; then a model of the build's wall at -j 4 calibrated on T32's three measured one-line edits
import json, re, subprocess, collections
G = json.load(open('/diagram/.worktrees/light1/docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/graph.json'))
exec(open('/tmp/499-t50-work/graphlib.py').read())
B = json.load(open('/tmp/499-t50-work/day.json'))
bytask = collections.defaultdict(list)
for l in open('/tmp/499-t50-work/commits.txt'):
    head, _, subj = l.rstrip('\n').partition('|')
    hs = head.split()
    m = re.match(r'(\d{3}) (T\d+)\b', subj)
    if m and len(hs) >= 2 and not subj.startswith('Merge'):
        bytask[(m.group(1), m.group(2))].append((hs[0], hs[1]))
cache = {}
def files(c, p):
    if (c, p) not in cache:
        r = subprocess.run(['git', '-C', '/diagram/.worktrees/light1', 'diff', '--name-only', p, c, '--', 'rust/'], capture_output=True, text=True)
        cache[(c, p)] = r.stdout.split()
    return cache[(c, p)]
for d in B:
    t = d.get('task') or ''
    f, _, n = t.rpartition(':'); f = f or d['feat']
    cs = bytask.get((f, n), [])
    ch = set()
    for c, p in cs[:3]:
        ch |= crates_of(files(c, p))
    d['task_commits'] = len(cs)
    d['edit_crates'] = sorted(ch)
    eb = up(ch)
    d['edit_rebuild_lines'] = sum(G['lines'][c] for c in eb)
    allrb = eb | set(d['rebuild'] or [])
    d['all_rebuild_lines'] = sum(G['lines'][c] for c in allrb) if d['rebuild'] is not None else None
json.dump(B, open('/tmp/499-t50-work/day.json', 'w'), indent=0)
print('with a task commit', sum(1 for d in B if d['task_commits']), 'of', len(B))
for c in ['rust/gate/crates/core', 'rust/gate/crates/checks', 'rust/gate/crates/land_hand_in']:
    print(c, sum(G['lines'][x] for x in up({c})))
