# Of the refusals count.py counts between SINCE and UNTIL, those the tree's own hold would have settled: the tree named by the call, or by
# its transcript's row, held at that time (builder-pool.log) for the task the refused call names, or for any where it names none.
import calendar, collections, glob, json, os, re, sys, time
since, until = sys.argv[1:3]
at = lambda t: calendar.timegm(time.strptime(t[:19].rstrip('Z'), '%Y-%m-%dT%H:%M:%S' if len(t) > 17 else '%Y-%m-%dT%H:%M'))
holds = collections.defaultdict(list)
for line in open('/diagram/.git/builder-pool.log'):
    try: r = json.loads(line)
    except ValueError: continue
    if r.get('event') in ('take', 'adopt', 'rehold', 'release'): holds[r['tree'].split('/')[-1]].append((r['utc'], r['event'], r['detail']))
def held(tree, t):
    now = ''
    for utc, event, detail in holds[tree]:
        if utc > t: break
        now = '' if event == 'release' else detail
    return now
n = collections.Counter()
for f in glob.glob(os.path.expanduser('~/.claude/projects/**/*.jsonl'), recursive=True):
    if os.path.getmtime(f) < at(since): continue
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
            for m in re.finditer(r'^make (decide|plan-section): .*required', text, re.M):
                if not re.search(r'make: \*\*\* \[[^]]*: %s\] Error 2' % m[1], text): continue
                cmd = calls.get(b.get('tool_use_id'), '')
                tree = re.search(r'worktrees/(b\d+|light\d+)', cmd + ' ' + r.get('cwd', ''))
                hold = held(tree[1], r['timestamp']) if tree else ''
                ids = re.findall(r'make %s[^|;&\n]*?\bT=["\']?([A-Z0-9,]+)' % m[1], cmd)
                own = bool(hold) and all(i in re.split(r'[ ,]', hold) for w in ids for i in w.split(','))
                n['settled' if own else 'not settled'] += 1
                if not own: print(r['timestamp'], tree and tree[1], repr(hold), ids)
print(dict(n))
