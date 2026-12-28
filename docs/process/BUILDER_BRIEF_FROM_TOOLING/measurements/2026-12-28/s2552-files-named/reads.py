# S2552: what the builders of the drawn tasks read of code, and how much of it a PERFECT list (the files edited, no other) could have spared.
# usage: reads.py <dir of trial.py's S*.json>. Read-only. Tokens are characters / 3.3 (a GUESS), split evenly over the files a command names.
import sys, os, re, json, glob, collections as C
D = sys.argv[1]; T = {}
for f in glob.glob(D + '/S*.json'): d = json.load(open(f)); T[d['task']] = d
runs = C.defaultdict(list)
for f in glob.glob(os.path.expanduser('~/.claude/projects/*/*.jsonl')) + glob.glob(os.path.expanduser('~/.claude/projects/*/*/subagents/*.jsonl')):
    try:
        with open(f, errors='replace') as h: head = h.read(60000)
    except OSError: continue
    m = re.search(r'BUILDER-BRIEF standalone (S\d+)\b', head)
    if m and m[1] in T: runs[m[1]].append((os.path.getmtime(f), f))
PAT = re.compile(r'(?:rust|scripts|tests)/[\w./-]+\.(?:rs|mk|sh|toml)')
tot = C.Counter(); n = 0
for task, d in sorted(T.items()):
    if not runs[task]: print(task, 'no transcript kept'); continue
    f = sorted(runs[task])[0][1]; use, seq = {}, []
    for l in open(f, errors='replace'):
        try: x = json.loads(l)
        except ValueError: continue
        c = (x.get('message') or {}).get('content')
        for b in c if isinstance(c, list) else []:
            if b.get('type') == 'tool_use': use[b['id']] = (b['name'], b['input'])
            elif b.get('type') == 'tool_result' and b.get('tool_use_id') in use:
                nm, i = use[b['tool_use_id']]; k = b.get('content')
                size = len(k) if isinstance(k, str) else sum(len(y.get('text', '')) for y in k or [] if isinstance(y, dict))
                s = i.get('file_path') or i.get('command') or ''
                edit = nm in ('Edit', 'Write') or bool(re.search(r"sed -i|<<\s*'?\w|write_text|open\([^)]*'w'", s))
                seq.append((edit, list(dict.fromkeys(PAT.findall(s))), size, 'make ' in s, bool(re.search(r'\bgrep\b|\bls\b|find ', s))))
    E = set(d['edited']); ed = lambda p: any(e == p or e.endswith('/' + p) or p.endswith(e) for e in E)
    r = C.Counter(calls=len(seq)); found = False; first = None
    for j, (edit, ps, size, mk, srch) in enumerate(seq):
        if edit and first is None and any(ed(p) for p in ps): first = j
        if edit or mk or not ps: continue
        for p in ps:
            v = size / 3.3 / len(ps)
            if ed(p): r['edited_k'] += v; found = True
            else:
                r['other_k'] += v; r['other_before' if not found else 'other_after'] += v
                if any(p in t or t.endswith(p) for t in d['top']): r['other_on_list'] += v
    r['first_edit_call'] = first or 0; n += 1; tot.update(r)
    print(task, {k: round(v / 1000, 1) if '_k' in k or 'other' in k else v for k, v in r.items()})
print(n, 'runs', {k: round(v / 1000, 1) if '_k' in k or 'other' in k else v for k, v in tot.items()})
