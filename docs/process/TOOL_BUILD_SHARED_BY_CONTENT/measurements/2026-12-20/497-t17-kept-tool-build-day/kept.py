# each kept-build run a builder saw (the launcher's one line, 489 T65/T66), from the transcripts: its time, the task, the command (497 T17)
import json, re, sys, collections
PAT = re.compile(r"l7r-gate: (l7r-rust is|this command runs) develop's kept build, ([0-9a-f]{10}), without this tree's edits of [^;]*; L7R_GATE_OWN_BUILD=1 builds and runs the tree's own \(489 (T6[56])\)")
out = []
for path in open('/tmp/497-t17-transcripts.txt').read().split():
    try: lines = open(path, errors='replace').read().splitlines()
    except Exception: continue
    task = None; calls = {}
    for l in lines:
        try: d = json.loads(l)
        except Exception: continue
        m = d.get('message') or {}
        cont = m.get('content')
        if isinstance(cont, str): cont = [{'type': 'text', 'text': cont}]
        if not isinstance(cont, list): continue
        for c in cont:
            if not isinstance(c, dict): continue
            if task is None and c.get('type') == 'text':
                t = re.search(r'BUILDER-BRIEF (\d+) (T\d+(?:[,+ ]T\d+)*)', c.get('text', ''))
                if t: task = t[1] + ' ' + t[2]
            if c.get('type') == 'tool_use':
                calls[c.get('id')] = (c.get('input') or {}).get('command', '')
            if c.get('type') == 'tool_result':
                body = c.get('content')
                if isinstance(body, list): body = ' '.join(x.get('text', '') for x in body if isinstance(x, dict))
                for k in PAT.finditer(body or ''):
                    cmd = calls.get(c.get('tool_use_id'), '')
                    mk = re.search(r'make (?:-C \S+ )?([a-z][\w-]*)', cmd)
                    out.append(dict(t=d.get('timestamp'), task=task, rule=k[3], sha=k[2], make=mk[1] if mk else '?', cwd=d.get('cwd'), file=path.split('/')[-1]))
# one a tool result (a result can repeat the line under a refusal)
seen = set(); u = []
for r in out:
    k = (r['t'], r['rule'], r['file'])
    if k in seen: continue
    seen.add(k); u.append(r)
u = [r for r in u if r['t'] and '2026-12-19T22:29' <= r['t'] <= '2026-12-20T22:29:01']
print(len(u), 'tool results carrying the line in the window')
print(collections.Counter((r['rule'], r['make']) for r in u).most_common())
print('tasks:', len({r['task'] for r in u}))
for t, n in sorted(collections.Counter(r['task'] for r in u).items(), key=lambda x: str(x[0])): print('  ', t, n)
json.dump(u, open('/tmp/497-t17-kept.json', 'w'), indent=0)
