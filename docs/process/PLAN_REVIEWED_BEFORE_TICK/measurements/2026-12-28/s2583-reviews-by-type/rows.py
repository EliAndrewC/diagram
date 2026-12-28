# S2583: every builder run and every review since <SINCE>, laid to its task, the task to its row (type and sort). Read-only.
# usage: rows.py <the lines of verdicts.py> <SINCE iso> <UNTIL iso>   (from a tree's root; prints the tables)
import sys, json, re, glob, os, collections as C
def field(s, k): return (re.search(r'(?m)^' + k + r': *(.*)$', s) or ['', ''])[1].strip().strip('\'"')
def tasks():
    T = {}
    for f in glob.glob('specs/*/standalone-tasks/S*.md') + glob.glob('specs/*/features/*/tasks/**/F*.T*.md', recursive=True):
        s = open(f, errors='replace').read(); m = re.search(r'features/(\d+)-', f); i = os.path.basename(f)[:-3].split('.')[-1]
        T[(m[1] if m else 'standalone') + ' ' + i] = dict(title=field(s, 'title'), types=[x.strip() for x in field(s, 'type').split(',')], rule=field(s, 'rule').split(' ')[0].rstrip(':') or '-', small='**Small change' in s, sort=(re.search(r'Questions: Measurement, ([a-z ]+)', s) or ['', ''])[1].strip(), file=f)
    return T
FIX = {'serves': 'fixes', 'changes': 'changes a rule', 'adds': 'changes a rule'}
def row(t):
    y = t['types']
    if 'Map' in y: return 'Map'
    if 'Research' in y: return 'Research'
    if y[0] == 'Measurement' or set(y) == {'Speed-up', 'Measurement'}: return 'Measurement'
    if 'Speed-up' in y or 'Token-efficiency' in y: return 'Performance'
    if y[0] in ('Rule text', 'Review', 'Move', ''): return y[0] or 'no type'
    return y[0] + ', ' + FIX.get(t['rule'], 'no rule')
def load(runs, a, b):
    T = tasks(); R = [r for r in map(json.loads, open(runs)) if a <= r['t0'] < b]
    of = {}
    for r in R:
        if r['who'] == 'builder' and r['task']: of[r['f'][:-6]] = [r['task'][0] + ' ' + x for x in re.split(r'[,+ ]', r['task'][1]) if x]
    for r in R:
        p = r['f'].split('/subagents/')[0]; r['tasks'] = of.get(r['f'][:-6]) or of.get(p) or []
        if r['who'].startswith('spec-fidelity') and not r['tasks']:
            m = re.search(r'feature (?:specs\S*/)?(standalone|\d{3})\S*, task ([ST]\d+)', r['first'])
            if m: r['tasks'] = [m[1] + ' ' + m[2]]
        f = r['first']; r['review'] = ('landed' if 'made by hand' in f or 'landed with no reviewer' in f else 'spec' if 'SPECIFICATION' in f else 'trial' if 'trial bundle' in f else 'rule alone' if 'process rule alone' in f else 'plan' if 'PLAN REVIEW' in f or 'plan review' in f else None) if r['who'].startswith('spec-fidelity') else None
        r['blocked'] = r.get('verdict') and r['verdict'] == 'BLOCKED'
    return T, R
if __name__ == '__main__':
    T, R = load(*sys.argv[1:4]); D = C.defaultdict(lambda: C.defaultdict(float)); S = C.defaultdict(set); lost = C.Counter()
    for r in R:
        if r['who'] != 'builder' and r['review'] not in ('plan', 'rule alone'): continue
        t = [T[x] for x in r['tasks'] if x in T]
        if not t: lost[r['who']] += 1; continue
        d = D[row(t[0])]; S[row(t[0])].add(r['tasks'][0]); k = r['review'] or 'build'
        d[k] += 1; d[k + ' M'] += r['price'] / 1e6; d[k + ' b'] += r['blocked'] is True; d['unread'] += k != 'build' and r['blocked'] is None
        if k != 'build': S['r', row(t[0])].add(r['tasks'][0])
    print('row | tasks | built M | tasks reviewed | plan reviews | blocked | M | rule alone | blocked | M | review for each 100 of building | unread | small')
    A = C.Counter()
    for k, d in sorted(D.items(), key=lambda x: -x[1]['plan M'] - x[1]['rule alone M']):
        v = [len(S[k]), d['build M'], len(S['r', k]), d['plan'], d['plan b'], d['plan M'], d['rule alone'], d['rule alone b'], d['rule alone M']]
        for i, x in enumerate(v): A[i] += x
        print(k, '|', ' | '.join('%.1f' % x if i in (1, 5, 8) else '%d' % x for i, x in enumerate(v)), '| %.0f' % (100 * (v[5] + v[8]) / (v[1] or 1)), '|', int(d['unread']), '|', sum(T[x]['small'] for x in S[k]))
    print('all', [round(A[i], 1) for i in range(9)], 'laid to no task', dict(lost))
    O = C.defaultdict(lambda: [0, 0.])
    for r in R:
        k = r['who'] + (' ' + str(r['review']) if r['review'] else ''); O[k][0] += 1; O[k][1] += r['price'] / 1e6
    for k, v in sorted(O.items(), key=lambda x: -x[1][1])[:24]: print(k, v[0], round(v[1], 1))
    print('not in the tree:', C.Counter(x for r in R for x in r['tasks'][:1] if x not in T).most_common(12), sum(not r['tasks'] for r in R if r['who'] == 'builder'))
