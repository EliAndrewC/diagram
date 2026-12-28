# S2647: what a builder's model or effort costs, and WHERE its trouble falls: by size in lines, by type, by place, two sides alike. Read-only.
# usage, from the root of a tree: trouble.py <side> <side>   a side: <from>..<to>[:low|medium|sonnet], UTC, by a task's hand-in; the word keeps
# the tasks whose first builder was started so (the lane log's run-dispatch line).
# Trouble is a second builder (T), a red charged to it at promotion (R) or a bugfix filed within three days whose title names it (B).
# Price in fresh tokens, all a task's builders and reviews, a Sonnet agent's at half, as S2596's read.py. Lines are those its commits on
# develop add and take out, specs/ and docs/generated left out; its place is where most of them lie, docs/ only where
# nothing else was touched; a place with no task on side 2 is counted and not listed. Standalone tasks alone.
import sys, json, re, glob, subprocess, collections as C, statistics as st
from datetime import datetime
G = '/diagram/.git/'; secs = lambda u: datetime.fromisoformat(u.replace('Z', '+00:00')).timestamp()
def lines(p):
    for l in open(G + p, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        if isinstance(d, dict): yield d
runs, first, red = C.Counter(), {}, set()
for d in lines('l7r-lane/lane.jsonl'):
    if d.get('move') == 'run-dispatch' and d['task'].startswith('standalone ') and '(repair' not in d['task']:
        for t in d['task'].split(' ')[1].split(','):
            runs[t] += 1; first.setdefault(t, (d['utc'], 'sonnet' if d.get('model') else d.get('effort')))
    elif d.get('event') == 'eject' and d.get('why') == 'red': red |= set(re.findall(r'S\d+', str(d.get('ticked'))))
cost = lambda t: t.get('fresh', 0) + 2 * t.get('cache_write', 0) + .05 * t.get('cache_read', 0) + 5 * t.get('output', 0)
last, price, done = {}, C.Counter(), {}
for d in lines('l7r-events/usage/usage.jsonl'):
    if d.get('tasks') and isinstance(d.get('tokens'), dict) and d.get('feature', '').startswith('standalone'):
        last[(tuple(d['tasks']), d.get('after'), d['utc'])] = d
for (ts, after, utc), d in last.items():
    p = cost(d['tokens']) - sum(cost(x['tokens']) / 2 for x in d.get('parts') or []
        if isinstance(x, dict) and isinstance(x.get('tokens'), dict) and 'sonnet' in str(x.get('model')))
    for t in ts:
        price[t] += p / len(ts)
        if not after: done[t] = min(utc, done.get(t, '9'))
kind, bugs = {}, C.defaultdict(list)
for p in glob.glob('specs/**/S*.md', recursive=True):
    h = open(p, errors='replace').read().split('\n---\n')[0]; f = {k: v for k, _, v in (l.partition(': ') for l in h.split('\n'))}
    if 'id' in f:
        kind[f['id']] = f.get('type', '?').split(',')[0]
        if f.get('bugfix') == 'yes': bugs[f['id']] = [t for t in re.findall(r'\bS\d+\b', f.get('title', '')) if t != f['id']]
sides = [re.fullmatch(r'(.+?)\.\.([^:]+(?::\d\d){0,2}Z?)(?::([a-z]+))?', a).groups() for a in sys.argv[1:3]]
since = min(s[0] for s in sides); born, size, place, at = {}, C.Counter(), C.defaultdict(C.Counter), 0
for l in subprocess.run(['git', 'log', '--diff-filter=A', '--name-only', '--no-renames', '--format=@%ct', '--since=' + since, 'develop', '--', 'specs'], capture_output=True, text=True).stdout.split('\n'):
    m = re.fullmatch(r'.*/(S\d+)\.md', l)
    if l.startswith('@'): at = int(l[1:])
    elif m: born[m[1]] = min(at, born.get(m[1], at))
of = []
for l in subprocess.run(['git', 'log', '--no-merges', '--numstat', '--no-renames', '--format=@%s', '--since=' + since, 'develop'], capture_output=True, text=True).stdout.split('\n'):
    if l.startswith('@'): m = re.match(r'@((?:S\d+[, ]*)+):', l); of = re.findall(r'S\d+', m[1]) if m else []
    elif of and '\t' in l:
        a, r, p = l.split('\t')
        if a == '-' or p.startswith(('specs/', 'docs/generated')): continue
        m = re.match(r'rust/(?:gate/crates|guard/shared|guard)/[^/]+|docs/process|[^/]+(?:/[^/]+)?', p)
        for t in of: size[t] += int(a) + int(r); place[t][m[0]] += int(a) + int(r)
hit = lambda t: ''.join(w for w, y in (('T', runs[t] > 1), ('R', t in red), ('B', any(t in b and 0 <= born.get(x, 0) - secs(done[t]) <= 259200 for x, b in bugs.items()))) if y)
S = [[t for t in done if a <= done[t] < b and t in first and (not arm or first[t][1] == arm)] for a, b, arm in sides]
def where(t):
    code = C.Counter({p: n for p, n in place[t].items() if not p.startswith('docs/')}) or place[t]
    return code.most_common(1)[0][0] if code else 'not on develop'
rate = lambda ts: f"{sum(bool(hit(t)) for t in ts)}/{len(ts)}"
for a, ts in zip(sys.argv[1:3], S):
    m = [(secs(done[t]) - secs(first[t][0])) / 60 for t in ts] or [0]; p = [price[t] / 1e3 for t in ts] or [0]
    print(f"{a}: {len(ts)} finished; price mean {st.mean(p):.0f} k, middle {st.median(p):.0f} k; minutes from start to hand-in, middle {st.median(m):.0f}; "
          + ', '.join(f"{n} {sum(w in hit(t) for t in ts)}" for w, n in (('T', 'second builder'), ('R', 'red'), ('B', 'bug filed'))) + f"; in trouble {rate(ts)}")
for name, key in (('type', lambda t: kind.get(t, '?')), ('place', where)):
    cells = C.Counter(key(t) for ts in S for t in ts)
    print(f"\n| {name} | in trouble, side 1 | side 2 |\n|---|---|---|")
    here = {key(t) for t in S[1]}
    for c, _ in cells.most_common():
        if c in here: print(f"| {c} | " + ' | '.join(rate([t for t in ts if key(t) == c]) for ts in S) + ' |')
    if len(cells) > len(here): print(f"{len(cells) - len(here)} more with none on side 2: {rate([t for t in S[0] if key(t) not in here])}")
# below: read by each size that met trouble, never by ranges
v = sorted({size[t] for ts in S for t in ts if size[t] and hit(t)}); v = v[::max(1, len(v) // 12)]
print("\n| lines, this many or more | in trouble, side 1 | side 2 |\n|---|---|---|")
for n in v: print(f"| {n} | " + ' | '.join(rate([t for t in ts if size[t] >= n]) for ts in S) + ' |')
print('\nto read, side 2: ' + (', '.join(f"{t} {hit(t)} {size[t]} lines, {kind.get(t, '?')}" for t in S[1] if hit(t)) or 'none'))
