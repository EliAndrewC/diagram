# S2536: the sizes behind the levers. usage: levers.py <runs.jsonl> <SINCE> <UNTIL>   (reads the transcripts again for the errors' words and the files read)
import sys, json, re, collections as C, statistics as st
F, a, b = sys.argv[1:4]
A = [json.loads(l) for l in open(F)]; W = [r for r in A if a <= r['t0'] < b]; T = sum(r['price'] for r in W); M = 1e6
def tex(c): return c if isinstance(c, str) else '\n'.join(x.get('text', '') for x in c or [] if isinstance(x, dict))
print('## plan reviews by day and by what they judged')
S = [r for r in A if r['who'] == 'spec-fidelity']
def kind(r):
    f = r['first']
    if r['tot']['w1']: return 'headless'
    if re.search(r'process rule', f, re.I) and re.search(r'alone|only', f, re.I): return 'rule alone'
    if re.search(r'process.rule (alone|only)|rule alone|only the process rule|judged only', r['last'], re.I): return 'rule alone'
    return 'plan'
for d in ['2026-12-%02d' % i for i in range(22, 29)]:
    g = C.defaultdict(list)
    for r in S:
        if r['t0'][:10] == d: g[kind(r)].append(r)
    for k, x in sorted(g.items()):
        print(d, k, len(x), 'runs', f"{sum(r['price'] for r in x)/M:.1f} M, middle {st.median(r['price'] for r in x)/1e3:.0f} k, {st.median(r['n'] for r in x):.0f} calls, blocked {sum('BLOCKED' in r['last'][:400] for r in x)}")
hl = [r for r in S if r['tot']['w1'] and r['t0'] >= a]
for r in hl[:3]: print('headless:', r['n'], round(r['price'] / 1e3), re.sub(r'\s+', ' ', r['first'])[:330])
B = [r for r in W if r['who'] == 'builder' and r['task']]; Bp = sum(r['price'] for r in B)
seen, later = set(), [0, 0.0]
for r in sorted(B, key=lambda r: r['t0']):
    k = tuple(r['task'][:2])
    if k in seen: later[0] += 1; later[1] += r['price']
    seen.add(k)
print(f"\n## a task's second and later builders: {later[0]} runs, {later[1]/M:.1f} M, {later[1]/T:.1%} of the day")
print('\n## the words of what failed, by the price of the call that answered it')
err, ec = C.Counter(), C.Counter(); used, unused, paths = 0.0, 0.0, C.Counter(); lst = []
P = re.compile(r'(?:rust|scripts|docs|\.claude|specs)/[\w./-]+\.\w+')
for r in B:
    ids, read, edited, atts = {}, [], set(), 0; pos = 0; n = r['n']; last = None; fail = None; pr = {}
    for s in r['seq']: pr.setdefault(s[0], s[3])
    seenm = set()
    for l in open(r['f'], errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        m = d.get('message') or {}; at = d.get('attachment') or {}
        if at.get('type') == 'agent_listing_delta': atts += len(json.dumps(d.get('rendered') or at))
        if d.get('type') == 'assistant':
            if m.get('id') not in seenm:
                seenm.add(m.get('id')); pos += 1
                if fail: err[fail] += pr.get(d['timestamp'][:19], 0); ec[fail] += 1; fail = None
            for x in m.get('content') or []:
                if x.get('type') == 'tool_use':
                    i = x['input']; s = i.get('command') or i.get('file_path') or ''; ids[x['id']] = (x['name'], s, pos)
                    if x['name'] in ('Edit', 'Write') or re.search(r"sed -i|write\(|cat >+ ", s): edited |= {p.split('/')[-1] for p in P.findall(s)}
        elif d.get('type') == 'user' and isinstance(m.get('content'), list):
            for x in m['content']:
                if x.get('type') != 'tool_result': continue
                c = tex(x.get('content')); nm, s, at0 = ids.get(x['tool_use_id'], ('', '', 0))
                if x.get('is_error'):
                    w = re.sub(r'\s+', ' ', c)[:400]
                    fail = ('cancelled: a call beside it failed' if 'ancelled' in w[:120] else 'a read bar or size' if re.search(r'read bar|too large|exceeds|bytes', w[:300]) else 'a guard: ' + re.search(r'[\w-]+_?hooks?|BLOCKED|refused', w)[0] if re.search(r'[\w-]+_hooks|BLOCKED|refused', w) else 'its check goes on' if 'goes on' in w else 'exit 124 or 143, time out' if re.search(r'code (124|143)', w) else 'exit code, a command of its own' if w.startswith('Exit code') else 'other: ' + w[:50])
                elif not re.search(r'instructions/builder|plan-section|make ', s):
                    ps = [p for p in P.findall(s)]
                    if ps: read.append((ps, len(c) / 3.3 * (2 + .05 * (n - at0))))
    for ps, v in read:
        for p in ps:
            if p.split('/')[-1] in edited: used += v / len(ps)
            else: unused += v / len(ps); paths[re.sub(r'S\d+|T\d+', '#', p)] += v / len(ps)
    lst.append(atts)
for k, v in err.most_common(16): print(f"{v/T:.2%} of the day, {ec[k]} calls: {k}")
print(f"\n## files read by name: {used/M:.1f} M for files the run then edits, {unused/M:.1f} M ({unused/T:.1%} of the day) for files it never does")
for k, v in paths.most_common(25): print(f"{v/T:.2%} {k}")
print('\nthe listing of agents in the opening, characters, middle:', st.median(lst))
print('\n## other agents, price by day'); 
for w in ('session-desk', 'pace-look', 'builder-step-check', 'measure-reader', 'coverage-check', 'round-arbiter', 'complaint-count'):
    print(w, [round(sum(r['price'] for r in A if r['who'] == w and r['t0'][:10] == '2026-12-%02d' % i) / M, 1) for i in range(22, 29)])
