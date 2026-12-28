# the reviews that judged a process rule, by the form of their MANIFEST: old (find the rule, then judge), new (S2544's: the entries stand whole, open no
# history for them), later (a round that judges only the last verdict's points). usage: compare.py <lines of runs.py> <the kept rule_rounds, standalone-tasks.json>
import json, re, collections, random, sys, statistics as st
R = sorted((json.loads(l) for l in open(sys.argv[1])), key=lambda r: r['t0'])
rows = collections.defaultdict(list)
for x in json.load(open(sys.argv[2]))['rule_rounds']: rows[x['task']].append(x)
OPEN = r'\b(cat|sed -n|head|show)\b[^|;]*history(/\d+)?\.md'
def opened(r): return sum(c[3] for s in r['seq'] for c in s[4] if re.search(OPEN, c[2]))
def share(a, b):
    random.seed(1); d = sorted(st.median(random.choices(b, k=len(b))) / st.median(random.choices(a, k=len(a))) for _ in range(4000))
    return '%.2f (95%%: %.2f to %.2f)' % (st.median(b) / st.median(a), d[100], d[-100])
G, first = collections.defaultdict(list), {}
for r in R:
    M, f = r['man'] or '', r['first']
    k = 'new' if re.search('(?i)open no history', M) else 'old' if 'Find the rule the work serves' in M else 'later' if 'For each point that verdict' in M else None
    if not k: G['no rule in it, or no MANIFEST seen', r['who'], r['model'][7:]].append(r); continue
    G[k, 'rule alone' if 'process rule alone' in f or 'judge its process rule' in f or 'OWES NO PLAN REVIEW' in f else 'plan with rule', r['who'], r['model'][7:]].append(r)
    m = re.search(r'feature standalone-tasks, task (S\d+)', f)
    if m: first.setdefault(m[1], (k, r['who']))
for k, v in sorted(G.items()):
    p = [r['price'] / 1e3 for r in v]
    print(*k, '|', len(v), 'runs; price k: middle %.0f, mean %.0f, most %.0f; calls %s; process pages k %.0f; opened a history %d, printing %.1f KB' % (st.median(p), st.mean(p), max(p),
          st.median(r['n'] for r in v), st.median(sum(r['parts'].get('process pages', [0, 0])[:2]) / 1e3 for r in v), sum(opened(r) > 0 for r in v), st.median(map(opened, v)) / 1e3))
O, S = 'opus-5-6', 'sonnet-5-6'
def price(*k): return [r['price'] for r in G[k]]
print('plan with rule, Opus, new by old', share(price('old', 'plan with rule', 'spec-fidelity', O), price('new', 'plan with rule', 'spec-fidelity', O)))
for m in (O, S): print('rule alone, new', m, 'by old Opus', share(price('old', 'rule alone', 'spec-fidelity', O), price('new', 'rule alone', 'rule-check', m)))
for k in ('old', 'new'):
    v = G[k, 'plan with rule', 'spec-fidelity', O]; c = collections.Counter()
    for r in v:
        for a, b in r['parts'].items(): c[a] += (b[0] + b[1]) / len(v) / 1e3
    print('mean price k by what entered,', k, [(a, round(b)) for a, b in c.most_common(9)], 'output', round(st.mean(r['out'] for r in v) / 1e3))
V = collections.defaultdict(collections.Counter)
for t, k in first.items():
    y = [z for z in rows[t] if z['by'] != 'make decide']
    V[k]['no row' if not y else 'attempts' if 'Attempts' in y[0]['blocked'] else 'blocked on another' if y[0]['blocked'] else 'clear'] += 1
print('first verdicts of a task', {k: dict(v) for k, v in V.items()})
c = [r for r in R if r['who'] == 'rule-check']
for m in (O, S):
    v = [r for r in c if m in r['model']]; print('rule-check', m, len(v), 'runs, M %.2f' % (sum(r['price'] for r in v) / 1e6), len({re.search(r'feature (\S+), task (\w+)', r['first']).groups() for r in v}), 'tasks')
print('from', c[0]['t0'], 'to', c[-1]['t1'])
