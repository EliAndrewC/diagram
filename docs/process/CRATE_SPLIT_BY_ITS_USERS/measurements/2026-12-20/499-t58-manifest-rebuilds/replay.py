# For each census build: the files git rewrote in the tree since that tree's previous tool build (the union of the diffs between
# consecutive reflog states), mapped to gate crates and every crate built on them, against the census's seen crates.
import json, subprocess, sys
REC = 'docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t50-gate-build-seconds'
G = json.load(open('docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/graph.json'))
exec(open(REC + '/graphlib.py').read())
def short(c): return c.rsplit('/', 1)[-1] if c != 'rust/gate' else 'l7r_gate'
def git(tree, *a): return subprocess.run(['git', '-C', tree, *a], capture_output=True, text=True).stdout
def reflog(tree):
    out = []
    for l in git(tree, 'reflog', '--date=unix', '--format=%H %gd').splitlines():
        h, d = l.split(' ', 1); out.append((int(d.split('@{')[1].rstrip('}')), h))
    # git lists newest first; reversed, entries of one second keep their order
    return out[::-1]
def states(tree, t_prev, t_build):
    rl = reflog(tree)
    before = [h for t, h in rl if t <= t_prev]
    seq = ([before[-1]] if before else []) + [h for t, h in rl if t_prev < t <= t_build]
    if not seq: return []
    out = [seq[0]]
    for h in seq[1:]:
        if h != out[-1]: out.append(h)
    return out
def rewritten(tree, seq):
    fs, net = set(), set()
    for a, b in zip(seq, seq[1:]):
        fs |= set(git(tree, 'diff', '--name-only', a, b).split())
    if len(seq) > 1: net = set(git(tree, 'diff', '--name-only', seq[0], seq[-1]).split())
    return fs, net
for tree, prev, build, label in json.load(open(sys.argv[1])):
    seq = states(tree, prev, build)
    first = reflog(tree)[0]
    if not seq: print(json.dumps({'build': label, 'states': 'none in the window', 'reflog_from': first[0]})); continue
    fs, net = rewritten(tree, seq)
    touched = up(crates_of(fs)) & ALL; content = up(crates_of(net)) & ALL
    print(json.dumps({'build': label, 'states': [s[:10] for s in seq], 'reflog_from': first[0], 'files_rewritten': len(fs), 'files_net': len(net),
        'crates_touched': len(touched), 'crates_by_net_content': len(content),
        'touched_not_content': sorted(short(c) for c in touched - content), 'touched': sorted(short(c) for c in touched)}))
