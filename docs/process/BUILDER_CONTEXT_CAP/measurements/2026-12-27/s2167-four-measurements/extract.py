# Run first: python3 -I extract.py sessions.jsonl; the other scripts read that file from where they are run.
# One compact line a session from the diagram project's transcripts: every model call's tokens, its tool calls and what each returned.
import json, os, sys
from multiprocessing import Pool
P = os.path.expanduser('~/.claude/projects/')
def blen(c):
    if isinstance(c, str): return len(c.encode())
    if isinstance(c, list): return sum(len((x.get('text') or '').encode()) if x.get('type') == 'text' else (6000 if x.get('type') == 'image' else 0) for x in c if isinstance(x, dict))
    return 0
def one(path):
    calls, order, res, notices, first, ev = {}, [], {}, [], '', []
    agent = ''
    try: fh = open(path, 'rb')
    except OSError: return None
    for l in fh:
        if b'"type":"api-request' in l[:400] or b'"type":"data-flow' in l[:60] or b'"type":"call-started' in l[:80]: continue
        try: r = json.loads(l)
        except ValueError: continue
        t = r.get('type')
        if t == 'agent-setting': agent = r.get('agentSetting') or agent
        ts = r.get('timestamp')
        if t == 'assistant':
            m = r['message']; i = m.get('id'); u = m.get('usage') or {}
            if m.get('model') == '<synthetic>': continue
            c = calls.get(i)
            if c is None:
                c = calls[i] = dict(t0=ts, model=m.get('model'), tools=[], out_b=0); order.append(('c', i))
            c['t1'] = ts
            cc = u.get('cache_creation') or {}
            c['u'] = [u.get('input_tokens', 0), cc.get('ephemeral_5m_input_tokens', 0), cc.get('ephemeral_1h_input_tokens', 0) or (u.get('cache_creation_input_tokens', 0) - cc.get('ephemeral_5m_input_tokens', 0)), u.get('cache_read_input_tokens', 0), u.get('output_tokens', 0)]
            for b in m.get('content') or []:
                if b.get('type') == 'tool_use':
                    x = b.get('input') or {}
                    s = x.get('command') or x.get('file_path') or x.get('pattern') or x.get('prompt') or x.get('to') or ''
                    c['tools'].append([b['id'], b['name'], str(s)[:1500], bool(x.get('run_in_background')), str(x.get('path') or '')])
        elif t == 'user':
            c = r['message'].get('content')
            if isinstance(c, list):
                for b in c:
                    if isinstance(b, dict) and b.get('type') == 'tool_result':
                        d = b.get('content'); s = d if isinstance(d, str) else json.dumps(d)
                        res[b['tool_use_id']] = [blen(d), ts, 1 if b.get('is_error') else 0, 2 if 'BLOCKED (batching)' in s[:400] else 0, 1 if '\n' in (d if isinstance(d, str) else ''.join(x.get('text') or '' for x in d or [] if isinstance(x, dict))).strip('\n') else 0]
            txt = c if isinstance(c, str) else ''.join(b.get('text') or '' for b in c or [] if isinstance(b, dict) and b.get('type') == 'text')
            if txt:
                if not first: first = txt[:600]
                order.append(('p', len(txt.encode()), 1 if r.get('isCompactSummary') else 0, txt[:160]))
        elif t == 'attachment':
            s = json.dumps(r.get('rendered') or r.get('attachment'))
            if 'BATCHING NOTICE' in s: order.append(('n', (r.get('attachment') or {}).get('toolUseID') or ''))
        elif t == 'system' and r.get('subtype') == 'compact_boundary': order.append(('k',))
    if not calls: return None
    out = []
    for o in order:
        if o[0] == 'c':
            c = calls[o[1]]
            out.append(dict(t0=c['t0'], t1=c['t1'], m=c['model'], u=c['u'], tools=[a[1:] + [res.get(a[0], [0, None, 0, 0, 0]), a[0]] for a in c['tools']]))
        else: out.append(o)
    return json.dumps(dict(f=path[len(P):], a=agent, first=first, ev=out))
if __name__ == '__main__':
    fs = []
    for d in os.listdir(P):
        if not d.startswith('-diagram'): continue
        for r, _, x in os.walk(P + d): fs += [r + '/' + f for f in x if f.endswith('.jsonl')]
    fs.sort(key=os.path.getsize, reverse=True)
    with Pool(3) as p, open(sys.argv[1], 'w') as o:
        for s in p.imap_unordered(one, fs, 4):
            if s: o.write(s + '\n')
    print(len(fs))
