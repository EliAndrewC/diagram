# S2588: the first plan review of each large fix or speed-up that changes no process rule: price, verdict, and which refused decisions are question-list answers.
# usage, from the tree's root: pop.py <the lines of s2568-after/runs.py> <SINCE iso> <UNTIL iso> [words: print each refused answer whole]
import sys, os, re, json, collections as C
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H + '/../s2583-reviews-by-type')
sys.path.insert(0, H)
import rows, grounds_kind
T = rows.tasks(); a, b = sys.argv[2:4]; P = '/diagram/.git/l7r-plan-reviews/'
def tid(r):
    m = re.search(r'feature (?:specs\S*/)?(standalone|\d{3})\S*, task ([ST]\d+)', r['first'])
    return m and m[1] + ' ' + m[2]
def decisions(r):
    # what the reviewer wrote as its verdict: the last JSON with decisions in a Write, a heredoc or a file it recorded
    best = None
    for l in open(r['f'], errors='replace'):
        if '"decisions' not in l and 'decisions\\"' not in l: continue
        d = json.loads(l)
        if d.get('type') != 'assistant': continue
        for c in d['message'].get('content') or []:
            if c.get('type') != 'tool_use': continue
            for s in [v for v in c['input'].values() if isinstance(v, str)]:
                for i in [m.start() for m in re.finditer(r'\{', s)]:
                    if '"decisions"' not in s[i:]: break
                    try: j = json.JSONDecoder().raw_decode(s[i:])[0]
                    except ValueError: continue
                    if isinstance(j, dict) and 'decisions' in j: best = j['decisions']; break
    return best
def kept(i, day):
    # a verdict built by a program stands in no command whole: the review ledger's first row of the task from that day on
    a, t = i.split(' ')
    import glob
    for f in glob.glob(P + (a + '-*.json')):
        try: j = json.load(open(f))
        except ValueError: continue
        L = (((j.get('earlier') or {}).get('tasks') or {}).get(t) or []) + [x for x in [(j.get('tasks') or {}).get(t)] if x]
        for x in L:
            if x.get('reviewed', '') >= day and len(x.get('decisions') or []) > 1: return x['decisions']
seen = {}
for r in sorted(map(json.loads, open(sys.argv[1])), key=lambda r: r['t0']):
    f = r['first']
    if r['who'] == 'rule-check' or 'made by hand' in f or 'landed with no reviewer' in f or 'process rule alone' in f or 'PLAN REVIEW' not in f and 'plan review' not in f: continue
    i = tid(r)
    if i and i not in seen: seen[i] = r
n = C.Counter(); out = []
for i, r in seen.items():
    t = T.get(i)
    if not t or not a <= r['t0'] < b: n['no task file or outside the window'] += 1; continue
    k = rows.row(t).split(',')[0]
    if k not in ('Hook', 'Lane', 'Check', 'Task handling', 'Performance', 'Review'): n['another type'] += 1; continue
    if t['rule'] in ('changes', 'adds'): n['changes a rule'] += 1; continue
    if t['small']: n['small'] += 1; continue
    out.append((i, k, r, decisions(r) or kept(i, r['t0'][:10])))
tot = C.Counter()
for i, k, r, d in out:
    bad = [x for x in d or [] if 'NOT LEGIT' in str(x.get('ruling'))]
    kinds = C.Counter(grounds_kind.kind(x['id']) for x in bad)
    m = 'sonnet' if 'sonnet' in r['model'] else 'opus'; tot[m, 'runs'] += 1; tot[m, 'k'] += r['price'] / 1e3; tot[m, 'unread'] += d is None; tot[m, 'blocked'] += bool(bad); tot[m, 'an answer refused'] += bool(kinds['list'])
    print(r['t0'], i, k, m, round(r['price'] / 1e3), r['n'], 'UNREAD' if d is None else dict(kinds) or 'clear', sep='\t')
    if len(sys.argv) > 4:
        for x in bad:
            if grounds_kind.kind(x['id']) == 'list': print('   *', x['id'], '|', x.get('summary'), '|', x.get('why'), '| HARM', x.get('harm'))
print(dict(n)); print(dict(tot))
