# The runs of `make decide` by builders, from their transcripts: what each refusal held, and what a refusal for labels alone came to.
# python3 -I count.py <since> <until> <label-only refusals.json> <pairs of refusals running.json>   (UTC stamps)
import sys, json, glob, re, os, collections as C
from datetime import datetime
since, until = sys.argv[1:3]
S = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
LABEL = re.compile(r'^\(\d+\) (Approach item 4 states a figure|a figure with a unit whose|a count whose sentence)')
KINDS = [('label', LABEL), ('gm quote', r'quotes the GM'), ('deferral', r'found-and-left'), ('class fix', r'fix of a class'),
         ('perf', r'Performance work'), ('built here', r'Built here'), ('red exit', r'item 6'), ('differential', r'differential')]
def kinds(out):
    k = set()
    for l in re.findall(r'^\(\d+\) .*', out, re.M):
        n = next((n for n, p in KINDS if re.search(p, l[:260])), 'answers, rule or checklist'); k.add(n)
    return k
files = [f for f in glob.glob(os.path.expanduser('~/.claude/projects/*diagram*/**/*.jsonl'), recursive=True) if os.path.getmtime(f) >= S(since)]
runs, after, texts = [], [], []
for f in files:
    seq, calls = [], {}
    first = ''
    whole = open(f, errors='replace').read()
    if 'BUILDER-BRIEF' not in whole[:60000] or 'make decide' not in whole: continue
    for line in whole.splitlines():
        try: d = json.loads(line)
        except Exception: continue
        m = d.get('message') or {}; c = m.get('content'); t = d.get('timestamp')
        if isinstance(c, str):
            first = first or c; continue
        for b in c or []:
            if b.get('type') == 'text' and d.get('type') == 'user' and not first: first = b['text']
            if b.get('type') == 'tool_use': calls[b['id']] = (t, b['name'], b['input'])
            if b.get('type') == 'tool_result' and b.get('tool_use_id') in calls:
                t0, name, inp = calls[b['tool_use_id']]; x = b.get('content')
                x = x if isinstance(x, str) else '\n'.join(y.get('text', '') for y in x or [])
                seq.append((t0, t, name, inp, x))
    if 'BUILDER-BRIEF' not in first and 'BUILDER-BRIEF' not in whole[:60000]: continue
    own = []
    for i, (t0, t1, name, inp, out) in enumerate(seq):
        cmd = inp.get('command', '') if name == 'Bash' else ''
        if not re.search(r'(?:^|[;&|(\n]|timeout \d+)\s*(?:\w+=\S+\s+)*make (?:-s )?decide\b', cmd): continue
        if not (since <= (t0 or '') < until): continue
        ref = 'decide: refused' in out
        own.append((i, t0, t1, ref, kinds(out) if ref else set(), out))
    for n, r in enumerate(own):
        runs.append((f, r))
        if r[3] and r[4] == {'label'}:
            nxt = own[n + 1] if n + 1 < len(own) else None
            between = seq[r[0] + 1: nxt[0] + 1] if nxt else []
            edits = [(x[2], x[3]) for x in between if x[2] in ('Edit', 'Write') or (x[2] == 'Bash' and re.search(r'S\d+\.md|specs/', x[3].get('command', '')))]
            after.append((f, r, nxt, edits))
ref = [r for _, r in runs if r[3]]
print(f'{len(runs)} runs in {len({f for f, _ in runs})} builders, {len(ref)} refused, {sum(r[4] == {"label"} for r in ref)} for labels alone, {sum("label" in r[4] for r in ref)} with a label among them, {sum(not r[4] for r in ref)} with the findings cut off')
print('findings by kind, refusals holding each:', C.Counter(k for r in ref for k in r[4]).most_common())
gone = [S(n[2]) - S(r[2]) for _, r, n, _ in after if n]
gone.sort()
if gone: print(f'after a refusal for labels alone, to the end of the next run: median {gone[len(gone)//2]:.0f} s, sum {sum(gone)/60:.0f} min over {len(gone)}; the next run refused again: {sum(n[3] for _, _, n, _ in after if n)}')
# second refusals: a kind not told by the refusal before it
again = [(a, b) for (f, a), (g, b) in zip(runs, runs[1:]) if f == g and a[3] and b[3]]
print(f'refused twice running: {len(again)}, with a kind the first did not tell: {sum(bool(b[4] - a[4]) for a, b in again)}, {C.Counter(k for a, b in again for k in b[4] - a[4]).most_common()}')
if len(sys.argv) > 4:
    json.dump([dict(file=f, a=a[1], b=b[1], first=a[5], second=b[5]) for (f, a), (g, b) in zip(runs, runs[1:]) if f == g and a[3] and b[3]], open(sys.argv[4], 'w'), indent=1)
if len(sys.argv) > 3:
    json.dump([dict(file=f, at=r[1], out=r[5], next=(n[5][:300] if n else None), edits=[(a, json.dumps(b)[:3500]) for a, b in e]) for f, r, n, e in after], open(sys.argv[3], 'w'), indent=1)
