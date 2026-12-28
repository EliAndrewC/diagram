# S2538: what the read bar's refusals cost and what they keep out, a session. usage: bar.py <SINCE> <UNTIL> <the folder of S1048's follow.py> <calls after a refusal that count as reading it back> > rows.jsonl
# Price is S2536's: a token written to the cache 2, read again 0.05 a later call, written by the model 5. Tokens are bytes / 3.3 (GUESS).
import sys, json, glob, re, os
sys.path.insert(0, sys.argv[3])
from follow import share
A, B = sys.argv[1:3]; WIN = int(sys.argv[4]); LIMIT = 30000
SUM = re.compile(r"a builder's call reads at most ([\d,]+) bytes of files, all its reads together; this one reads (\d+)")
FILE = re.compile(r"^  (/\S+?): \d+ of its \d+ bytes", re.M)
def tx(c): return c if isinstance(c, str) else ''.join(x.get('text', '') for x in c or [] if isinstance(x, dict))
for f in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-*/*.jsonl')):
    if os.path.getsize(f) < 5000: continue
    brief = None; ids = {}; ctx = {}; out = {}; use = {}; ev = []; t0 = None
    for l in open(f, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        m = d.get('message') or {}; c = m.get('content')
        if d.get('type') == 'user' and brief is None:
            g = re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)', tx(c)); brief = g.groups() if g else ('', '', ''); t0 = d.get('timestamp', '')
            if not g or not A <= t0 < B: break
        if d.get('type') == 'assistant':
            n = ids.setdefault(m.get('id'), len(ids)); u = m.get('usage') or {}
            ctx[n] = u.get('input_tokens', 0) + u.get('cache_read_input_tokens', 0) + u.get('cache_creation_input_tokens', 0); out[n] = u.get('output_tokens', 0)
            for b in c or []:
                if b.get('type') == 'tool_use': i = b.get('input') or {}; use[b['id']] = (n, b['name'], i.get('command') or i.get('file_path') or '')
        elif d.get('type') == 'user' and isinstance(c, list):
            for b in c:
                if b.get('type') == 'tool_result' and b.get('tool_use_id') in use: ev.append((*use[b['tool_use_id']], tx(b.get('content')), bool(b.get('is_error'))))
    if not brief or not brief[1] or not ids or not t0 or not A <= t0 < B: continue
    N = len(ids); ref = []; per = {}
    for e in ev: per.setdefault(e[0], []).append(e)
    for j, (n, name, cmd, t, err) in enumerate(ev):
        s = SUM.search(t) if err else None
        if not s: continue
        files = set(FILE.findall(t)); back = 0
        for k, w, c, x, er in ev[j + 1:]:
            if n < k <= n + WIN and w in ('Bash', 'Read') and 'make ' not in c and not er: back += len(x.encode()) * share(files, c)
        ref.append(dict(n=n, ctx=ctx[n], bar=int(s[1].replace(',', '')), ask=int(s[2]), back=back, left=N - n, msg=len(t), cmd=len(cmd), out=out[n],
            whole=all(SUM.search(x[3]) and x[4] for x in per[n]), tool=name))
    ok = sum('WHOLE_READ_OK=' in e[2] and not e[4] for e in ev)
    big = [(ctx[e[0]], len(e[3])) for e in ev if not e[4] and e[1] in ('Bash', 'Read') and 'make ' not in e[2]]
    print(json.dumps(dict(f=f, t0=t0, task=brief[1], kind=brief[2], n=N, peak=max(ctx.values()), ref=ref, ok=ok, reads=big)))
