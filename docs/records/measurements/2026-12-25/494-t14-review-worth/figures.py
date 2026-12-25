#!/usr/bin/env python3
# 494 T14: outcomes by kind, the builders' share, and the hand-read sample, from 489 T82's audit.py output.
# usage: figures.py <dir of 489-t82-passes.json> <sample size> <sample file>
import sys, os, json, re, glob, random, datetime as dt
from collections import Counter, defaultdict
from statistics import median
d, n, sf = sys.argv[1], int(sys.argv[2]), sys.argv[3]
R = json.load(open(d + '/489-t82-passes.json'))
kinds = {}
for f in glob.glob('specs/**/F*.T*.md', recursive=True):          # tasks kept as files of their own (498), which audit.py does not read
    h = open(f, errors='replace').read(1500)
    i, k = re.search(r'^id: F(\d+)\.(T\d+)', h, re.M), re.search(r'^kind: (\S+)', h, re.M)
    if i and k: kinds[f'{i[1]} {i[2]}'] = k[1]
for r in R:
    if r['kind'] == 'untagged': r['kind'] = next((kinds[t] for t in r['tasks'] if t in kinds), 'untagged')
P = [r for r in R if r['type'] == 'plan']; B = [r for r in P if r['verdict'] == 'BLOCKED']
def out(r):
    if not r['brief']: return 'not followed'
    if r['src_edits'] or r['shell_src']: return 'source'
    if r['filed']: return 'filed'
    return 'text' if r['doc_edits'] or r['shell_doc'] else 'none seen'
T = lambda v: sum(r['fresh'] + r['cached'] + r['out'] for r in v)
def table(name, v):
    b = [r for r in v if r['verdict'] == 'BLOCKED']; o = Counter(map(out, b)); w = sum(r['wall'] for r in v)
    print(name, len(v), len(b), f'{100*len(b)/len(v):.0f}%', f"{median(r['wall'] for r in v):.0f}s", f'{w/3600:.2f}h', f'{T(v)/1e6:.1f}M', dict(o), sep='\t')
print('group\tpasses\tblocked\t%\tmedian\twall\ttokens\tafter the BLOCKED')
table('ALL', P)
G = defaultdict(list)
for r in P:
    G['kind ' + r['kind']].append(r); G['round ' + str(min(r['round'], 4))].append(r)
    G['since 12-18T18' if r['t0'] >= '2026-12-18T18' else 'before 12-18T18 (489 T82)'].append(r)
    G['brief ' + (r['brief'][2] if r['brief'] else 'none')].append(r)
for k in sorted(G): table(k, G[k])
rw = [r['rework_s'] for r in B if r['brief'] and r['rework_s'] is not None]
print('BLOCKED to next pass, followed: n', len(rw), 'median s', median(rw), 'sum h', round(sum(rw)/3600, 2))
# source written before the first pass / between passes: a review of a section after its code stands
print('BLOCKED whose builder had written source before it:', sum(bool(r.get('src_before')) for r in B if r['brief']), 'of', sum(bool(r['brief']) for r in B))
# the builders' share: every builder transcript with a pass, its first to last line, gaps over 30 min left out
iso = lambda t: dt.datetime.fromisoformat(t[:19]).timestamp()
tot = rev = plan = ptok = btok = 0; shares = []; nb = 0
by = defaultdict(list)
for r in P:
    if r['brief']: by[r['parent']].append(r)
print('builder transcripts gone:', sum(not os.path.exists(f) for f in by), 'of', len(by))
for f, v in by.items():
    if not os.path.exists(f): continue
    ts, use, dec = [], {}, 0
    for l in open(f, errors='replace'):
        try: x = json.loads(l)
        except ValueError: continue
        if x.get('timestamp'): ts.append(iso(x['timestamp']))
        if x.get('type') == 'assistant':
            m = x['message']; u = m.get('usage') or {}
            use[m.get('id')] = sum(u.get(k) or 0 for k in ('input_tokens', 'cache_creation_input_tokens', 'cache_read_input_tokens', 'output_tokens'))
    if len(ts) < 2: continue
    ts.sort(); w = sum(b - a for a, b in zip(ts, ts[1:]) if b - a < 1800); q = sum(r['wall'] for r in v)
    if w <= 0: continue
    nb += 1; tot += w; rev += q; btok += sum(use.values()); ptok += T(v); shares.append(q / w)
shares.sort()
print(f'builders {nb}: {tot/3600:.1f} h, of it reviewing {rev/3600:.2f} h ({100*rev/tot:.1f}%), median share {100*median(shares):.1f}%, 90th {100*shares[int(.9*len(shares))]:.1f}%; tokens builders {btok/1e6:.0f} M, their reviews {ptok/1e6:.0f} M ({100*ptok/(btok+ptok):.1f}% of the sum)')
random.seed(494); S = random.sample(sorted(B, key=lambda r: r['t0']), n)
with open(sf, 'w') as h:
    for i, r in enumerate(S): h.write(f"#{i} {r['t0']} {r['tasks']} {r['kind']} round {r['round']} then {out(r)}\n{r['last'][:1500]}\n\n")
