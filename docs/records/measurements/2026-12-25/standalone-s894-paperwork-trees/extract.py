# S894: every Bash call, from the project's transcripts, that files, commits, or makes or drops a paperwork tree, and every one whose
# result names git's index.lock or the tree's commit lock. Usage: extract.py <projects dir> <since> <out.jsonl>. Read-only.
import glob, json, os, re, sys

root, since, out = sys.argv[1:4]
CMD = re.compile(r'paperwork-|file-staged|task-add|git (?:-C \S+ )?commit|make tick|ledger-owed|tier-review')
RES = re.compile(r"index\.lock|commit lock \S+ is held past")

def text(c):
    if isinstance(c, str):
        return c
    return '\n'.join(b.get('text', '') for b in c or [] if isinstance(b, dict))

seen, rows, gone, files = set(), 0, 0, 0
with open(out, 'w') as o:
    for f in glob.glob(root + '/-diagram*/**/*.jsonl', recursive=True):
        meta = f[:-6] + '.meta.json'
        kind = 'session'
        if '/subagents/' in f:
            kind = json.load(open(meta)).get('agentType', '?') if os.path.exists(meta) else '?'
        calls = {}
        try:
            lines = open(f, errors='replace')
        except FileNotFoundError:  # removed since it was listed
            gone += 1
            continue
        files += 1
        for line in lines:
            if '"tool_use"' not in line and '"tool_result"' not in line:
                continue
            try:
                d = json.loads(line)
            except ValueError:
                continue
            t = d.get('timestamp', '')
            if t < since or not isinstance(d.get('message'), dict):
                continue
            for b in d['message'].get('content') or []:
                if not isinstance(b, dict):
                    continue
                if b.get('type') == 'tool_use' and b.get('name') == 'Bash':
                    calls[b['id']] = (t, b['input'], d.get('cwd', ''))
                elif b.get('type') == 'tool_result' and b.get('tool_use_id') in calls:
                    i = b['tool_use_id']
                    if i in seen:
                        continue
                    t0, inp, cwd = calls[i]
                    cmd, res = inp.get('command', ''), text(b.get('content'))
                    if not CMD.search(cmd) and not RES.search(res):
                        continue
                    seen.add(i)
                    rows += 1
                    o.write(json.dumps({'t0': t0, 't1': t, 'kind': kind, 'cwd': cwd, 'bg': bool(inp.get('run_in_background')),
                        'cmd': cmd, 'res': res[:6000], 'err': bool(b.get('is_error')), 'file': os.path.relpath(f, root)}) + '\n')
print(rows, 'calls from', files, 'transcripts;', gone, 'removed before they were read')
