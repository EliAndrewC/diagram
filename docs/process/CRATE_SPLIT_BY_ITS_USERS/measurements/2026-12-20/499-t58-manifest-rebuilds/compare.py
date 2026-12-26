# Each census build T50 counted past its content (census_join.txt's `extra`) against the crates the tree's checkouts rewrote since
# its previous build (replay.txt), or for b4, whose reflog begins after it, staging's move over the same window (staging.txt).
import json
REC = '../499-t50-gate-build-seconds/census_join.txt'
census = {(r['tree'], r['t0']): r for r in map(json.loads, open(REC)) if r['name'] == 'l7r-gate' and r['extra']}
rep = {}
for r in map(json.loads, open('replay.txt')):
    if isinstance(r['states'], list): rep[tuple(r['build'].split()[:2])] = set(r['touched'])
st = set(json.loads(open('staging.txt').read())['touched'])
for (tree, t0), r in sorted(census.items()):
    touched, src = (rep[(tree, t0)], 'reflog') if (tree, t0) in rep else (st, 'staging')
    extra = {'l7r_gate' if c == 'gate' else c for c in r['extra']}  # census_join names the binary's crate rust/gate by its last part
    print(json.dumps({'build': f'{tree} {t0}', 'told': r['wide'], 'seen': r['crates'], 'extra': len(extra), 'by': src,
                      'extra_in_rewritten': len(extra & touched), 'extra_not_explained': sorted(extra - touched)}))
