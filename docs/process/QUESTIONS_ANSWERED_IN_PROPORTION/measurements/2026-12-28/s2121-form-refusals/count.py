# `make decide` run by builders of the pool, from their transcripts: how many were refused, and how many because an answer named nothing that can be
# looked up, with that alone among the findings.
# python3 -I count.py <since> [<until>]   (UTC stamps)
import collections, glob, json, os, re, sys
from datetime import datetime
since, until = sys.argv[1], (sys.argv[2:] or ['9999'])[0]
start = datetime.fromisoformat(since.replace('Z', '+00:00')).timestamp()
RUN = re.compile(r'(?:^|[;&|(\n]|timeout \d+)\s*(?:\w+=\S+\s+)*make (?:-s )?decide\b')
HEREDOC = re.compile(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b", re.S)
runs, tasks, listed, at = collections.Counter(), collections.defaultdict(set), collections.Counter(), []
for f in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-*/*.jsonl')):
    if os.path.getmtime(f) < start: continue
    task, calls = None, {}
    for line in open(f, errors='replace'):
        try: d = json.loads(line)
        except Exception: continue
        c = (d.get('message') or {}).get('content')
        if task is None:
            m = re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=', c if isinstance(c, str) else json.dumps(c or ''))
            task = m and m[1] + ' ' + m[2]
        for b in c if isinstance(c, list) else []:
            if b.get('type') == 'tool_use': calls[b['id']] = HEREDOC.sub('', b['input'].get('command', ''))
            if b.get('type') != 'tool_result': continue
            cmd = calls.pop(b['tool_use_id'], '')
            if not RUN.search(cmd) or not since <= (d.get('timestamp') or '') < until: continue
            x = b.get('content')
            x = x if isinstance(x, str) else '\n'.join(y.get('text', '') for y in x or [])
            runs['runs'] += 1; tasks['ran it'].add(task)
            m = re.search(r'^decide: refused - (\d+) finding.*', x, re.M | re.S)
            if not m: continue
            runs['refused'] += 1; tasks['refused'].add(task)
            if 'nothing that can be looked up' not in m[0]: continue
            runs['refused for an answer that names nothing'] += 1; tasks['names nothing'].add(task)
            # alone: one finding, and every fault told in it is this one
            told = re.sub(r'An answer names what was seen.*', '', m[0], flags=re.S)
            other = re.search(r'not answered\b(?! -)|leaves out|taken out|not in the list|names no process rule|without what', told.split('answered - ', 1)[-1])
            if m[1] == '1' and not other: runs['and for nothing else'] += 1; tasks['nothing else'].add(task)
            for of, ns in re.findall(r'([A-Z][\w -]*): ([\d, ]+) names nothing', told):
                for n in ns.split(','): listed[f'{of} {n.strip()}'] += 1
print(dict(runs)); print('tasks:', {k: len(v) for k, v in tasks.items()}); print(listed.most_common(12))
