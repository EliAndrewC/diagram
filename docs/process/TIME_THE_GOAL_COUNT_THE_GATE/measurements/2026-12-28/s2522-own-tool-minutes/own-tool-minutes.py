# How long each builder of a measurement waited on a tool or script of its task's own, run over past data (S2522).
# python3 -I own-tool-minutes.py <from> <to> [<task>]   times as 2026-12-28T00:00; a task named: its calls are listed.
# A call counts at 10 s or more, where it runs a script or program of the task's scratch or folder, or waits on one by its pid.
# The project's own checks, tests and reviews are left out. Overlapping calls count once.
import datetime, glob, json, os, re, sys
HERE = os.path.abspath(__file__).split('/docs/process/')[0]
stamp = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).replace(tzinfo=datetime.timezone.utc).timestamp()
CHECK = re.compile(r'builder-checks|builder-done|make decide|plan-section|wait-reply|guard-messages|crate-checks|rust-test|sleep 1\d\d;? *cat /tmp/claude')
OWN = re.compile(r'(python3|bash|sh)\s[^;|&\n]*(/tmp/|\$|measurements/|[\w-]+\.(py|sh))|python3 (-I )?- <<|tail --pid|/tmp/standalone-\S+-run|make passed-over')
def types(task):
    for state in ('open', 'closed'):
        path = f'{HERE}/specs/{state}/standalone-tasks/{task}.md'
        if os.path.exists(path):
            found = re.search(r'^type: (.*)$', open(path).read(3000), re.M)
            return found.group(1) if found else ''
    return ''
begin, end = stamp(sys.argv[1]), stamp(sys.argv[2])
named = sys.argv[3] if len(sys.argv) > 3 else None
tasks = {}
for path in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-*/*.jsonl')):
    if os.path.getmtime(path) < begin: continue
    with open(path, errors='replace') as text: head = text.read(60000)
    task = re.search(r'BUILDER-BRIEF standalone (S\d+)', head)
    if not task or (named and task.group(1) != named): continue
    task = task.group(1); kind = types(task)
    if not named and ('Measurement' not in kind or 'Speed-up' in kind): continue
    calls, spans, first, now = {}, [], None, None
    for line in open(path, errors='replace'):
        try: row = json.loads(line)
        except ValueError: continue
        if row.get('timestamp'): now = stamp(row['timestamp']); first = first or now
        content = (row.get('message') or {}).get('content')
        for part in content if isinstance(content, list) else []:
            if part.get('type') == 'tool_use': calls[part['id']] = (now, (part.get('input') or {}).get('command') or '')
            if part.get('type') == 'tool_result' and part['tool_use_id'] in calls:
                at, command = calls[part['tool_use_id']]
                if now - at >= 10 and OWN.search(command) and not CHECK.search(command): spans.append((at, now, command))
    if first is None or not begin <= first < end: continue
    total, reached = 0, 0
    for at, till, command in sorted(spans):
        total += max(0, till - max(at, reached)); reached = max(reached, till)
        if named: print(f'  +{(at - first) / 60:.0f} min, {till - at:.0f} s: {" ; ".join(command.split(chr(10)))[:200]}')
    old = tasks.get(task, (0, 0, 0, kind))
    tasks[task] = (old[0] + total / 60, old[1] + len(spans), old[2] + (now - first) / 60, kind)
for task, (waited, count, whole, kind) in sorted(tasks.items(), key=lambda t: -t[1][0]):
    print(f'{task}\t{waited:.1f} min in {count} calls\tof {whole:.0f} min\t{kind}')
