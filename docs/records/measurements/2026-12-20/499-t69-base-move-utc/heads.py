# the tree's HEAD at each build's start, from the worktree's reflog; and its previous green build in the same tree
import json, os, collections
B = json.load(open('/tmp/499-t69-work/builds.json'))
refl = {}
for d in B:
    t = d['clone'].rsplit('/', 1)[1]
    if t in refl: continue
    p = f'/diagram/.git/worktrees/{t}/logs/HEAD'
    rows = []
    if os.path.exists(p):
        for l in open(p, errors='replace'):
            head, _, rest = l.partition('\t')
            parts = head.split()
            # old new name... <epoch> <tz>
            rows.append((int(parts[-2]), parts[1], rest.strip()))
    refl[t] = rows
for d in B:
    t = d['clone'].rsplit('/', 1)[1]
    rows = [r for r in refl[t] if r[0] <= d['a']]
    d['tree'] = t
    d['head'] = rows[-1][1] if rows else None
    d['head_at'] = rows[-1][0] if rows else None
    d['head_why'] = rows[-1][2][:60] if rows else None
prev = {}
for d in B:
    p = prev.get(d['tree'])
    d['prev_head'] = p['head'] if p else None
    d['prev_t1'] = p['t1'] if p else None
    if d.get('code') == 0: prev[d['tree']] = d
json.dump(B, open('/tmp/499-t69-work/builds.json', 'w'), indent=0)
print(collections.Counter(d['tree'] for d in B))
print('no head', sum(1 for d in B if not d['head']), 'no prev', sum(1 for d in B if not d['prev_head']),
      'head moved since prev', sum(1 for d in B if d['prev_head'] and d['head'] != d['prev_head']))
