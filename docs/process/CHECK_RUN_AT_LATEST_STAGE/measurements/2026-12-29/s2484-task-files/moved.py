# For each hand-in refused because task files alone had moved: the task-file edits and filings its builder made since its last green.
import glob, json, os, re
rows = [r.split(' | ') for r in open('/tmp/s2473-rows.txt').read().splitlines()]
want = {}
for r in rows:
    if r[2] != 'no green: docs moved': continue
    files = re.search(r'these moved: (.*?)\), and', r[3]).group(1).split(', ')
    if all(re.match(r'specs/open/', f) for f in files): want[r[0]] = files
for p in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-*/**/*.jsonl'), recursive=True):
    try: lines = open(p, errors='replace').read().splitlines()
    except OSError: continue
    if not any(t in l for l in lines for t in want): continue
    cmds, since = {}, []
    for l in lines:
        try: d = json.loads(l)
        except ValueError: continue
        c = (d.get('message') or {}).get('content')
        for b in c if isinstance(c, list) else []:
            if not isinstance(b, dict): continue
            if b.get('type') == 'tool_use':
                i = b.get('input', {}); cmds[b['id']] = i
                s = json.dumps(i)
                if 'task-add' in s or ('specs/open' in s and ('old_string' in i or 'content' in i or 'sed -i' in s or 'open(' in s)): since.append(s[:420])
            if b.get('type') == 'tool_result':
                t = json.dumps(b.get('content')); cmd = str(cmds.get(b.get('tool_use_id'), {}).get('command', ''))
                ts = (d.get('timestamp') or '')[:19]
                if ts in want and 'builder-done' in cmd:
                    print('==', ts, want.pop(ts))
                    for s in since: print('   ', s)
                if 'builder-checks' in cmd and "the report's form" in t: since = []
print('not found', want)
