# Refused runs for a T= or F= left out, by target: tool results of the transcripts, from SINCE to UNTIL (ISO), that hold a target's
# refusal beside make's own error line for it. A call that names T= is told apart: it left out F= alone.
import glob, json, os, re, sys, collections
since, until = sys.argv[1:3]
n = collections.Counter()
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True):
    if os.path.getmtime(f) < __import__('calendar').timegm(__import__('time').strptime(since, '%Y-%m-%dT%H:%MZ')): continue
    calls = {}
    for line in open(f, errors='replace'):
        if 'required' not in line and '"tool_use"' not in line: continue
        try: r = json.loads(line)
        except ValueError: continue
        body = (r.get('message') or {}).get('content')
        for b in body if isinstance(body, list) else []:
            if b.get('type') == 'tool_use': calls[b['id']] = (b.get('input') or {}).get('command', '')
            if b.get('type') != 'tool_result' or not since <= r.get('timestamp', '') < until: continue
            text = b.get('content'); text = text if isinstance(text, str) else ' '.join(x.get('text', '') for x in text or [])
            for m in re.finditer(r'^make (decide|plan-section|builder-done|verify|task-\w+|approach-withdraw|plan-delta): .*(?:required)', text, re.M):
                if re.search(r'make: \*\*\* \[[^]]*: %s\] Error 2' % m[1], text):
                    cmd = calls.get(b.get('tool_use_id'), '')
                    n[m[1], 'no T=' if not re.search(r'\bT=\S', cmd) else 'T= given'] += 1
for k, v in sorted(n.items()): print(v, *k)
