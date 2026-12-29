# S2644: the kept figures `measure-reader` settled at medium, 20 of each verdict (all where fewer), laid out as pages for a second reading.
# usage: cases.py <out dir> <key file outside it>, from the root of a tree. Writes page-<n>.md, with no kept verdict in it, and the key, which holds them.
import glob, json, os, random, re, subprocess, sys
out, key = sys.argv[1:3]
os.makedirs(out, exist_ok=True)
PER, PAGES = 20, 10
by = {'good': [], 'missed': [], 'damage': []}
for f in sorted(glob.glob('docs/process/*/measurements/looks.jsonl')):
    for l in open(f):
        r = json.loads(l)
        for name, v in r['figures'].items():
            if v.get('read') and v.get('stands') in by:
                by[v['stands']].append(dict(decision=f.split('/')[2], task=r['task'], rule=r['rule'], look=r['look'], start=r['start'], figure=name, **v))
random.seed(2644)
picked = [c for s in by for c in random.sample(by[s], min(PER, len(by[s])))]
picked.sort(key=lambda c: (c['read'], c['task'], c['rule']))
json.dump(picked, open(key, "w"), indent=1)
live = open('/diagram/.git/l7r-lane/looks-read.md').read()
head = live[:live.index('## The figures')]
head = head.replace('## Your reply', '''- THESE ARE PAST LOOKS. Each names the time it was taken: measure what was so AT THAT TIME. Count nothing later, read a file of the repository as the
  commit named has it (`git show <commit>:<path>`), and judge `early` and `nothing` by that time. What cannot be known any more as it was then is `unread`.
- Somebody has answered these before. Do not look for the answers: open no `looks*` file, no log of a `measure-reader`, no transcript of
  one, and no task filed about a figure's miss.

## Your reply''')
def title(t):
    for p in glob.glob(f'specs/*/**/{t}.md', recursive=True):
        m = re.search(r'^title: (.*)$', open(p).read(), re.M)
        if m: return f'{m[1][:900]} ({p})'
    return t
size = -(-len(picked) // PAGES)
for n in range(PAGES):
    part, body, seen = picked[n * size:(n + 1) * size], head + '## The figures\n', None
    for c in part:
        k = (c['task'], c['rule'], c['look'])
        if k != seen:
            seen = k
            at = subprocess.run(['git', 'rev-list', '-1', '--first-parent', '--before=' + c['read'], 'develop'], capture_output=True, text=True).stdout[:10]
            body += (f"\n### {c['task']}, `{c['decision']}.{c['rule']}`, look {c['look']}, taken at {c['read']}, `develop` then at {at}\n\nOn `develop` since {c['start']}. "
                     f"Its card: `docs/process/{c['decision']}/CLAUDE.md`. The task: {title(c['task'])}\n\n")
        body += f"- `{c['figure']}`{' (ongoing damage)' if c.get('ongoing') else ''}: {c['by_hand']}\n"
        if c.get('load'): body += f"  - Its load: {c['load']['said']}\n"
    open(f'{out}/page-{n + 1}.md', 'w').write(body)
print({s: len(v) for s, v in by.items()}, 'picked', len(picked), 'a page', size)
