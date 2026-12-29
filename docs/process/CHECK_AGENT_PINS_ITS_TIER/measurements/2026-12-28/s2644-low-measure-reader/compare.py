# S2644: the replies of trial.sh laid beside the kept verdicts, and the two efforts' price page by page, both from the transcripts.
# usage: compare.py <dir of cases.py> <key file> <effort>..., from the root of a tree. A verdict `far` counts as the lane settles it.
import glob, json, os, random, sys
from datetime import datetime
sys.path.insert(0, 'docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6')
from price import of
d, efforts = sys.argv[1], sys.argv[3:]
key, price = json.load(open(sys.argv[2])), {}
SIZE = 6
def far(c, s): return s if s != 'far' else 'damage' if c.get('ongoing') else 'missed'
print('page | figure | kept |', ' | '.join(efforts))
said = {}
for e in efforts:
    for n in range(1, -(-len(key) // SIZE) + 1):
        r = json.load(open(f'{d}/{e}-{n}.json'))
        f, = glob.glob(os.path.expanduser(f"~/.claude/projects/*/{r['session_id']}.jsonl"))
        t = [datetime.fromisoformat(json.loads(l)['timestamp'].replace('Z', '+00:00')) for l in open(f) if '"timestamp"' in l and json.loads(l).get('timestamp')]
        price.setdefault(e, []).append((of(f), (t[-1] - t[0]).total_seconds() / 60))
        for l in r['result'].splitlines():
            if l.strip().startswith('{'):
                a = json.loads(l)
                said[e, n, a['task'], a['rule'].split('.')[-1], a['figure']] = a
for i, c in enumerate(key):
    got = [said.get((e, i // SIZE + 1, c['task'], c['rule'], c['figure'])) for e in efforts]
    v = [far(c, a['stands']) if a else 'no answer' for a in got]
    print(i // SIZE + 1, '|', c['task'], c['rule'], c['figure'], '|', c['stands'], c['value'], '|', ' | '.join(f"{s} {a['value'] if a else ''}" for s, a in zip(v, got)),
          '' if set(v) == {c['stands']} else '| DIFFERS')
for e in efforts:
    print(e, 'k a page', *(round(p) for p, _ in price[e]), '| sum', round(sum(p for p, _ in price[e])), '| minutes', *(round(m, 1) for _, m in price[e]))
if len(efforts) == 2:
    pairs = list(zip(*([p for p, _ in price[e]] for e in efforts)))
    ratio = lambda s: sum(a for a, _ in s) / sum(b for _, b in s)
    random.seed(1)
    b = sorted(ratio(random.choices(pairs, k=len(pairs))) for _ in range(10000))
    print('price', efforts[0], 'over', efforts[1], round(ratio(pairs), 3), '95%', round(b[250], 3), 'to', round(b[9750], 3), 'by pages drawn again')
