# For each plan review a builder dispatched and waited on: what it did between the dispatch and the wait, and between the wait's end and
# its next review or hand-in. Usage: waits.py <day> ... ; reads the harness's transcripts, writes nothing.
import collections as C, glob, json, os, re, sys
from datetime import datetime
days = set(sys.argv[1:])
at = lambda s: datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
since = at(min(days) + 'T00:00:00Z')
def kind(name, i):
    c = str(i.get('command', ''))
    if name in ('Agent', 'Task'):
        return 'review' if i.get('subagent_type') == 'spec-fidelity' else 'agent'
    if re.search(r'\bmake\b[^|;&]*\bwait-reply\b', c): return 'wait'
    if re.search(r'\bmake\b[^|;&]*\bbuilder-done\b', c): return 'hand-in'
    if name in ('Edit', 'Write', 'NotebookEdit'):
        p = str(i.get('file_path', ''))
        if p.startswith('/tmp') or '/l7r-reports/' in p or '/scratchpad/' in p: return 'scratch'
        return 'section' if '/specs/' in p else 'edit'
    if re.search(r'\bmake\b[^|;&]*\b(builder-checks|rust-test|crate-checks|guard-messages|lint-fix)\b', c): return 'check'
    if re.search(r'sed -i|<<|write_text|open\([^)]*[\'"]w', c) and not re.search(r'l7r-reports|cat > /tmp', c):
        return 'section' if 'specs/' in c and 'rust/' not in c and 'docs/' not in c else 'edit'
    return 'read'
seen, rows, fg = set(), [], []
for f in glob.glob('/home/agent/.claude/projects/**/*.jsonl', recursive=True):
    if os.path.getmtime(f) < since: continue
    calls, res, role = [], {}, None
    for l in open(f, errors='replace'):
        if role is None and '"type":"user"' in l: role = 'BUILDER-BRIEF' in l and 'KIND=' in l
        if role is False: break
        if '"tool_use"' not in l and '"tool_result"' not in l: continue
        try: v = json.loads(l)
        except ValueError: continue
        c = (v.get('message') or {}).get('content')
        if 'timestamp' not in v: continue
        for b in c if isinstance(c, list) else []:
            if b.get('type') == 'tool_use':
                if b['id'] in seen: continue
                seen.add(b['id']); calls.append((b['id'], v['timestamp'], b['name'], b.get('input') or {}))
            elif b.get('type') == 'tool_result':
                x = b.get('content'); x = x if isinstance(x, str) else '\n'.join(y.get('text', '') for y in x or [] if isinstance(y, dict))
                res[b['tool_use_id']] = (v['timestamp'], x or '', b.get('is_error'))
    ks = [kind(n, i) for _, _, n, i in calls]
    for n, k in enumerate(ks):
        if k != 'review' or calls[n][1][:10] not in days: continue
        r = res.get(calls[n][0])
        if r and at(r[0]) - at(calls[n][1]) > 30: fg.append(at(r[0]) - at(calls[n][1]))
        j, before = n + 1, []
        while j < len(ks) and ks[j] not in ('wait', 'review', 'hand-in'): before.append(ks[j]); j += 1
        if j == len(ks) or ks[j] != 'wait': rows.append(('never waited', None, 0, before, [])); continue
        # the waits, up to the one that saved the reply; then the rest of the way to the next review or the hand-in
        w, m, during = 0, j, []
        while m < len(ks) and ks[m] not in ('review', 'hand-in'):
            m += 1
            if ks[m - 1] != 'wait': during.append(ks[m - 1]); continue
            if calls[m - 1][0] in res:
                t, x, _ = res[calls[m - 1][0]]; w += at(t) - at(calls[m - 1][1])
                if 'reply saved to' in x: break
        end = m
        while end < len(ks) and ks[end] not in ('review', 'hand-in'): end += 1
        txt = '\n'.join(res.get(calls[q][0], ('', ''))[1] for q in range(j, end))
        hit = re.search(r'(?m)^[\s\d\W]*(CLEAR|BLOCKED)\b', txt); verdict = hit[1] if hit else 'not read'
        after = during + ks[m:end]
        rows.append(('waited', verdict, w, before, after))
W = [r for r in rows if r[0] == 'waited']
work = lambda ks: any(k in ('edit', 'check') for k in ks)
print('reviews dispatched', len(rows), '; waited on', len(W), '; minutes of wait', round(sum(r[2] for r in W) / 60))
print('dispatches that held the call over 30 s:', len(fg), 'minutes', round(sum(fg) / 60))
t = C.defaultdict(lambda: [0, 0.0])
for _, v, w, b, a in W:
    k = (v, 'work between dispatch and wait' if work(b) else 'none between', 'work after the wait' if work(a) else 'none after')
    t[k][0] += 1; t[k][1] += w / 60
for k, (n, m) in sorted(t.items()): print(f'{n:5} {m:7.1f} min  ', ' | '.join(k))
