#!/usr/bin/env python3
# 489 T82: the tables from 489-t82-audit.py's passes, the lane's log and findings.jsonl. usage: analyze.py <dir> <lane dir>
import sys, json, re, subprocess
from collections import Counter, defaultdict
from statistics import median
d, lane = sys.argv[1:3]
R = json.load(open(d + '/489-t82-passes.json')); K = json.load(open(d + '/489-t82-kinds.json'))['kinds']
def log(cs, *fmt):
    return ''.join(subprocess.run(['git', 'log', '--no-walk', '--ignore-missing', *fmt] + cs[i:i + 200], capture_output=True, text=True).stdout for i in range(0, len(cs), 200))
def tk(s):
    m = re.match(r'(\d{3}) (T\d+(?:[,-] ?T?\d+)*)', s); return [f'{m[1]} T{n}' for n in re.findall(r'\d+', m[2])] if m else []
def area(paths):
    c = Counter()
    for n, p in paths:
        if p.startswith('rust/guard/'): c['hooks (rust/guard)'] += n
        elif p.startswith('rust/gate/crates/lane/'): c['lane crate'] += n
        elif p.startswith(('rust/', 'scripts/', 'Makefile', 'make/')): c['other tooling code'] += n
    return c.most_common(1)[0][0] if c else 'no code'
def info(cs):
    out, cur = {}, None
    for l in log(cs, '--format=@%H%x09%s', '--numstat').splitlines():
        if l.startswith('@'): h, s = l[1:].split('\t', 1); cur = out[h] = [tk(s), []]
        elif l.strip() and cur:
            a, b, p = l.split('\t', 2); cur[1].append((int(a if a != '-' else 0) + int(b if b != '-' else 0), p))
    return {h: (t, area(p)) for h, (t, p) in out.items()}
land = [(r['utc'], c) for r in map(json.loads, open(lane + '/lane.jsonl')) if r.get('event') == 'landed' and '2026-12-08' <= r['utc'] < '2026-12-18T18' for c in r['landed']]
I = info([c for _, c in land]); when, AR = {}, {}
for u, c in land:
    for t in I.get(c, ([], ''))[0]: when.setdefault(t, u); AR.setdefault(t, I[c][1])
last200 = set(sorted(when, key=when.get)[-200:])
def outcome(r):
    src, doc = bool(r['src_edits'] or r['shell_src']), bool(r['doc_edits'] or r['shell_doc'])
    if not r['brief']: return 'author not traced'
    if src: return 'source changed'
    if r['filed']: return 'follow-up filed'
    return 'plan or docs text only' if doc else 'no edit seen'
P = [r for r in R if r['type'] == 'plan']; G = defaultdict(list)
for r in P:
    G['ALL'].append(r); G['kind ' + r['kind']].append(r)
    G['area ' + next((AR[t] for t in r['tasks'] if t in AR), 'not landed or not named')].append(r)
    if any(t in last200 for t in r['tasks']): G['last 200 landed'].append(r)
    G['builder ' + (r['brief'][2] if r['brief'] else 'none (an agent of the session)')].append(r)
    if 'measurement' in r['tags'] or (r['brief'] and r['brief'][2] == 'measurement'): G['measurement (tag or brief)'].append(r)
    if 'perf' in r['tags']: G['perf tag'].append(r)
    G['round ' + str(min(r['round'], 3))].append(r)
tok = lambda v: sum(r['fresh'] + r['cached'] + r['out'] for r in v)
print('group\tpasses\ttasks\tblocked\tblocked%\twall median s\twall h\tM tokens\tk out\tk tokens/pass\tM tokens/BLOCKED\tmin/BLOCKED\t' + '\t'.join(O := ['source changed', 'follow-up filed', 'plan or docs text only', 'no edit seen', 'author not traced']))
for k, v in sorted(G.items()):
    b = [r for r in v if r['verdict'] == 'BLOCKED']; o = Counter(map(outcome, b)); n = len(b)
    print(k, len(v), len({t for r in v for t in r['tasks']}), n, f'{100*n/len(v):.0f}', median(r['wall'] for r in v), f"{sum(r['wall'] for r in v)/3600:.2f}", f'{tok(v)/1e6:.1f}', round(sum(r['out'] for r in v)/1e3), round(tok(v)/len(v)/1e3), f'{tok(v)/n/1e6:.2f}' if n else '-', f"{sum(r['wall'] for r in v)/n/60:.1f}" if n else '-', *[o[x] for x in O], sep='\t')
rw = [r['rework_s'] for r in P if r['verdict'] == 'BLOCKED' and r['brief'] and r['rework_s'] is not None]
print('rework between a BLOCKED and the next pass, traced builders: n', len(rw), 'median s', median(rw), 'sum h', round(sum(rw)/3600, 2))
seen, again = {}, []
for r in P:
    k = (r['parent'], tuple(r['tasks']))
    if r['brief'] and seen.get(k) == 'CLEAR': again.append(r)
    seen[k] = r['verdict']
print('passes asked again after a CLEAR in the same builder:', len(again), Counter(r['verdict'] for r in again), 'wall h', round(sum(r['wall'] for r in again)/3600, 2), 'M tokens', round(tok(again)/1e6, 1))
print('verdict not read', sum(r['verdict'] == '?' for r in P))
F = [json.loads(l) for l in open(lane + '/findings.jsonl')]
fx = {i for r in F if r['event'] == 'fixed' for i in r.get('ids', [])}; de = {r['id']: r['task'] for r in F if r['event'] == 'deferred'}
box = {}
for l in subprocess.run(['git', 'grep', '-E', r'^- \[[ xX]\] T[0-9]+ ', '--', 'specs/4*'], capture_output=True, text=True).stdout.splitlines():
    m = re.match(r'specs/(\d{3})[^:]*:- \[(.)\] (T\d+) (.*)', l)
    if m: t = f'{m[1]} {m[3]}'; box[t] = 'done' if m[2] in 'xX' or box.get(t) == 'done' else 'open'
for lo in ('2026-12-01', '2026-12-08'):
    ch = sorted({c for r in F if r['event'] == 'reviewed' and r['utc'] >= lo for c in r['changes']}); C = info(ch); N = Counter(a for _, a in C.values())
    X = [r for r in F if r['event'] == 'finding' and r['utc'] >= lo]; D = defaultdict(Counter)
    for r in X:
        a = C.get(r['commit'], (None, 'commit gone'))[1]
        for k in (a, 'ALL'):
            D[k]['n'] += 1; D[k]['prose'] += r['class'] == 'prose'; D[k]['occurred'] += r['occurred'] is True; D[k]['dependent'] += r['dependent'] is True
            D[k]['fixed before main'] += r['id'] in fx; D[k]['filed'] += r['id'] in de and r['id'] not in fx
            if r['id'] in de and r['id'] not in fx: D[k]['filed task ' + box.get(de[r['id']], 'not found')] += 1
    print('batch review since', lo, 'distinct changes', len(ch), 'found in git', len(C), dict(N)); [print('  ', k, dict(v)) for k, v in sorted(D.items())]
for t in ('batch', 'fixup-check'):
    v = [r for r in R if r['type'] == t]; print(t, 'transcripts kept', len(v))
