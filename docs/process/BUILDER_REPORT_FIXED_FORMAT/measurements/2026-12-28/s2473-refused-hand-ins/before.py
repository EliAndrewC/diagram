# Of the hand-ins refused for a missing GUARD= or for documents that moved since the green: how many had, earlier in the same transcript, a
# `make builder-checks` that ended green, where the builder would have read the new lines.
import collections, glob, json, os
SINCE = '2026-12-28T02:45'
count = collections.Counter()
seen = set()
for path in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-*/**/*.jsonl'), recursive=True):
    if os.path.getmtime(path) < 1798425900:
        continue
    commands, green = {}, False
    for line in open(path, errors='replace'):
        if 'tool_use' not in line and 'tool_result' not in line:
            continue
        try:
            row = json.loads(line)
        except ValueError:
            continue
        blocks = (row.get('message') or {}).get('content')
        for b in blocks if isinstance(blocks, list) else []:
            if not isinstance(b, dict):
                continue
            if b.get('type') == 'tool_use':
                commands[b['id']] = str(b.get('input', {}).get('command', ''))
            if b.get('type') != 'tool_result':
                continue
            command, text = commands.get(b.get('tool_use_id'), ''), json.dumps(b.get('content'))
            if 'make builder-done' in command and row.get('timestamp', '') >= SINCE and b['tool_use_id'] not in seen:
                seen.add(b['tool_use_id'])
                kind = 'guard' if 'owes a GUARD_EDIT_OK: line' in text else 'documents' if 'stands for exactly what this tree holds' in text else None
                if kind:
                    count[kind, 'green before' if green else 'no green seen before'] += 1
            if 'make builder-checks' in command and 'check-process-idents: no problem' in text:
                green = True
for key, n in sorted(count.items()):
    print(*key, n)
