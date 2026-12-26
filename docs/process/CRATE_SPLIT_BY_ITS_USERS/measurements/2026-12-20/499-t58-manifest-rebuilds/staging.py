# b4's reflog begins after its census build (re-created): staging's tip at the tree's previous build against staging's tip at the
# hand-in's build, an estimate of what the hand-in's lay onto staging moved under the tree's cargo state.
import json, subprocess, sys
REC = 'docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t50-gate-build-seconds'
G = json.load(open('docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t31-gate-split/graph.json'))
exec(open(REC + '/graphlib.py').read())
def short(c): return c.rsplit('/', 1)[-1] if c != 'rust/gate' else 'l7r_gate'
def at(t):
    return subprocess.run(['git', 'rev-parse', 'staging@{%s}' % t], capture_output=True, text=True).stdout.strip()
a, b = at(sys.argv[1]), at(sys.argv[2])
fs = set(subprocess.run(['git', 'diff', '--name-only', a, b], capture_output=True, text=True).stdout.split())
cs = up(crates_of(fs)) & ALL
print(json.dumps({'from': a[:10], 'to': b[:10], 'files': len(fs), 'crates': len(cs), 'touched': sorted(short(c) for c in cs)}))
