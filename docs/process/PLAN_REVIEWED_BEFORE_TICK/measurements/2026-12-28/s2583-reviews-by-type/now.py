# S2583: what each type gets under the rules of today (since S2212, 2026-12-28T02:15Z): the plan review, the look after landing, later rounds. usage: now.py <verdicts.jsonl> <SINCE> <UNTIL>
import sys, os, re, json, glob, collections as C
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rows
# of the Measurement tasks, those whose result is a judgment of what to do and not a figure alone; by their titles, read
ANALYSIS = {'529 T08', '529 T04'} | {'standalone ' + x for x in 'S2536 S2456 S2151 S2167 S2164 S1978 S2260 S2505 S2307 S2583 S2311 S2165'.split()}
def key(i, t):
    r = rows.row(t); k = r.split(',')[0]
    if k == 'Measurement': return 'Measurement, ' + ('analysis' if i in ANALYSIS else 'tool' if t['sort'] == 'a tool' or t['title'].startswith('make ') else 'plain')
    if k in ('Rule text', 'Map', 'Research'): return k
    s = 'changes a rule' if t['rule'] in ('changes', 'adds') else 'fixes'
    return (k + ', ' + s if k in ('Hook', 'Lane', 'Check', 'Task handling') else k) + (', small' if t['small'] else ', 100 lines or more')
T, R = rows.load(*sys.argv[1:4]); D = C.defaultdict(C.Counter); S = C.defaultdict(set)
kept = []
for f in glob.glob('/diagram/.git/l7r-hand-fixes/*.json'):
    r = json.load(open(f)); v = r.get('verdict')
    if not isinstance(v, dict) or v.get('reviewed', '') < sys.argv[2][:10]: continue
    m = re.match(r'\W*(?:(\d{3}) )?([ST]\d+)', r['subject']); kept.append((((m[1] or 'standalone') + ' ' + m[2]) if m else None, v, r))
land = sum(r['price'] for r in R if r['review'] == 'landed') / 1e6
more = [(i, [d['summary'][:200] for d in v['decisions'] if 'NOT LEGIT' in str(d.get('ruling'))]) for i, v, r in kept if '"asks_more": true' in json.dumps(v)]
print('landed changes judged', len(kept), 'blocked', sum(v['verdict'] == 'BLOCKED' for _, v, _ in kept), 'an attempt asks more', len(more), more, 'M', round(land, 1))
g = C.Counter(); 
for i, v, r in kept:
    if v['verdict'] == 'BLOCKED': g['+'.join(sorted(d['id'] for d in v['decisions'] if 'NOT LEGIT' in str(d.get('ruling'))))] += 1
    k = key(i, T[i]) if i in T else 'no task of its own'; D[k]['landed'] += 1; D[k]['landed M'] += land / len(kept); D[k]['landed b'] += v['verdict'] == 'BLOCKED'
print('landed blocks by ground', g.most_common())
rounds = C.defaultdict(list)
for r in sorted(R, key=lambda r: r['t0']):
    i = r['tasks'][0] if r['tasks'] else None
    if i not in T: continue
    k = key(i, T[i]); d = D[k]
    if r['who'] == 'builder': d['build'] += r['price'] / 1e6; S[k].add(i)
    if r['who'] == 'round-arbiter': d['arbiter M'] += r['price'] / 1e6
    if r['review'] == 'plan':
        rounds[i].append(r); d['plan'] += 1; d['plan M'] += r['price'] / 1e6; d['blocked'] += bool(r['blocked']); d['tasks reviewed'] += len(rounds[i]) == 1
        if len(rounds[i]) > 1: d['later M'] += r['price'] / 1e6
print('row | tasks built | building M | plan reviews | tasks | blocked | M | of it later rounds | landed looks | blocked | M (even share) | reviews for each 100 of building')
A = C.Counter()
for k, d in sorted(D.items(), key=lambda x: -x[1]['plan M'] - x[1]['landed M']):
    A += C.Counter(d); A['n'] += len(S[k])
    print(k, '|', len(S[k]), '| %.1f |' % d['build'], d['plan'], '|', d['tasks reviewed'], '|', d['blocked'], '| %.1f | %.1f |' % (d['plan M'], d['later M']), d['landed'], '|', d['landed b'], '| %.1f |' % d['landed M'], round(100 * (d['plan M'] + d['landed M']) / d['build']) if d['build'] else '-')
print({k: round(v, 1) for k, v in A.items()})
