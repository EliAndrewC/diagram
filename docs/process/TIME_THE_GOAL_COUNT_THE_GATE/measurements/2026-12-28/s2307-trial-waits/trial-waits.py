#!/usr/bin/env python3
"""Minutes builders waited on a timed trial of their own: trial-waits.py <from> <to> [<task>], UTC, as 2026-12-27T06:20.
A wait is a Bash call that runs a trial's script, or waits (tail --pid, sleep) on a command line or file named for one. Calls open at the
same time are joined, so no minute counts twice. With a task, its waits are listed, to be read."""
import glob, json, os, re, sys
from datetime import datetime
a, b = sys.argv[1:3]; one = sys.argv[3] if len(sys.argv) > 3 else None
T = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
NAME = r'(?:tria(?:l|\[l\])|\[t\]rial|after|\[a\]fter|pairs?|timing|by-turns|bench)'
RUN = re.compile(r'(?:bash|sh|python3(?: -\w+)?) \S*' + NAME + r'[\w.-]*\.(?:sh|py)|hyperfine ')
WAIT = re.compile(r'(?:tail --pid|\bsleep \d).*' + NAME + r'|(?:pgrep|fuser)[^;]*' + NAME + r'.*(?:tail --pid|\bsleep \d)', re.S)
start = T(a + ':00Z'); sessions = 0; rows = []
for f in glob.glob('/home/agent/.claude/projects/*/*.jsonl'):
    if os.path.getmtime(f) < start: continue
    task = None; calls = {}; spans = []; first = last = None
    for line in open(f, errors='replace'):
        try: d = json.loads(line)
        except ValueError: continue
        ts = d.get('timestamp'); c = (d.get('message') or {}).get('content')
        if task is None and d.get('type') == 'user':
            g = re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=', c if isinstance(c, str) else json.dumps(c) or '')
            if not g: break
            task = g[2] if g[1] == 'standalone' else g[1] + '.' + g[2]; first = ts
            if not first or not a <= first[:16] < b: break
            sessions += 1
        if ts: last = ts
        for x in c if isinstance(c, list) else []:
            if not isinstance(x, dict) or not ts: continue
            if x.get('type') == 'tool_use': calls[x['id']] = (T(ts), (x.get('input') or {}).get('command') or '')
            elif x.get('type') == 'tool_result' and x.get('tool_use_id') in calls:
                t0, cmd = calls.pop(x['tool_use_id'])
                body = re.sub(r"<<-?\s*'?(\w+)'?\n.*?\n\1\b", '', cmd, flags=re.S)
                if RUN.search(body) or WAIT.search(body): spans.append((t0, T(ts), body))
    if not spans or not a <= (first or '')[:16] < b: continue
    if one == task:
        for t0, t1, body in spans: print(datetime.utcfromtimestamp(t0).strftime('%H:%M:%S'), f'{t1-t0:5.0f} s', body.replace('\n', ' ')[:200])
    total = end = 0
    for t0, t1, _ in sorted(spans): total += max(0, t1 - max(t0, end)); end = max(end, t1)
    rows.append((total / 60, (T(last) - T(first)) / 60, task, first[:16]))
rows = sorted((r for r in rows if r[0] >= 1), reverse=True)
if not one:
    print(f'{sessions} builder sessions begun {a} to {b}; {len(rows)} waited a minute or more on a trial, {sum(r[0] for r in rows):.1f} min in all')
    for w, whole, task, at in rows: print(f'{w:6.1f} of {whole:6.1f} min  {task:<9} begun {at}')
