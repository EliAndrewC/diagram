# Each builder's wall clock, every second booked once, for the builders launched in each window (494 T36).
# Reads the builders' transcripts and the event log's Phase lines; writes split.tsv beside itself and prints the tables. Read-only else.
import json, glob, os, re, sys, statistics as st
from bisect import bisect_left, bisect_right
from collections import defaultdict
from datetime import datetime

GIT = '/diagram/.git'; PROJ = os.path.expanduser('~/.claude/projects/')
HERE = os.path.dirname(os.path.abspath(__file__))
WINDOWS = [('before', '2026-12-16T00:00', '2026-12-17T00:00'),
           ('after', '2026-12-17T12:30', '2026-12-18T12:30'),
           ('now', '2026-12-24T08:00', '2026-12-25T08:00')]
CATS = ['compiling', 'slot wait', 'tests', 'checks, rest', 'review wait', 'hand-in', 'own runs waited on',
        'model turns', 'other tools', 'stall']
STALL = 600  # a model gap past 10 min is no turn: a usage limit or a stopped container
STEP = {'slot-wait': 'slot wait', 'slot-small': 'slot wait', 'slot-tell': 'slot wait',
        'build': 'compiling', 'tool-build': 'compiling', 'cover-build': 'compiling', 'check': 'compiling', 'lint': 'compiling',
        'lint-fix': 'compiling', 'lint-joined': 'compiling', 'link-heal': 'compiling',
        'test': 'tests', 'cover-run': 'tests', 'guard-cases': 'tests', 'suite': 'tests'}
RANK = {'slot wait': 0, 'compiling': 1, 'tests': 2}
CHECKS = re.compile(r'\bmake\b[^|;&\n]*\b(builder-checks|crate-checks|rust-test|rust-check|lint-fix|hooks-test|static|closing-checks|'
                    r'guard-messages|doc-checks|decide|plan-delta|process-refs|spec-lint|format|comment-form-fix|cover[a-z-]*)\b')

def ts(s): return datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()

def phases():
    by = defaultdict(list)
    days = ('2026-12-16T', '2026-12-17T', '2026-12-18T', '2026-12-24T', '2026-12-25T')
    for f in glob.glob(GIT + '/l7r-events/*.jsonl'):
        for l in open(f, errors='replace'):
            if '"Phase"' not in l[:2000] or '"src":"map"' in l[:60] or not any(d in l for d in days): continue
            try: d = json.loads(l)
            except ValueError: continue
            if d.get('ev') != 'Phase' or d.get('src') not in ('rust', 'hooks') or 't1' not in d: continue
            c = STEP.get(d.get('step'))
            if c and d.get('make') != 'prewarm': by[d.get('clone')].append((ts(d['t0']), ts(d['t1']), c))
    return {k: sorted(set(v)) for k, v in by.items()}

def kind_of(cmd):
    if re.search(r'make\b[^|;&\n]*\bbuilder-done\b', cmd): return 'hand-in'
    if 'wait-reply' in cmd or 'waits on its own workflow' in cmd: return 'review wait'
    if CHECKS.search(cmd): return 'checks, rest'
    if re.search(r'tail --pid|\bsleep \d|tail -f /dev/null|\buntil |\bbash /tmp/\S+\.sh', cmd): return 'own runs waited on'
    return 'other tools'

def label(tool, cmd):
    if tool != 'Bash': return tool
    m = re.search(r'\bmake\s+(?:-\S+\s+)*([a-z][a-z-]*)', cmd)
    if m: return 'make ' + m.group(1)
    cmd = re.sub(r'^(\s*(cd|export)\s[^;&\n]*(;|&&|\n)|\s*\w+=("[^"]*"|\S*)\s)+', '', cmd).strip()
    return 'sh ' + (re.split(r'[\s;|]', cmd)[0].split('/')[-1][:24] or '?')

def read(path):
    first, events, handed, said, name, done = None, [], False, '', {}, set()
    for l in open(path, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        t = d.get('timestamp'); m = d.get('message')
        if d.get('type') not in ('user', 'assistant') or not t or not isinstance(m, dict): continue
        c = m.get('content'); t = ts(t)
        if first is None:
            if d['type'] != 'user': continue
            said = c if isinstance(c, str) else ' '.join(x.get('text', '') for x in c if isinstance(x, dict))
            first = t
        uses, res = [], []
        if isinstance(c, list):
            for x in c:
                if x.get('type') == 'tool_use':
                    i = x.get('input') or {}
                    k = kind_of(i.get('command', '')) if x['name'] == 'Bash' else 'review wait' if x['name'] == 'Agent' else 'other tools'
                    uses.append((x['id'], k))
                    name[x['id']] = label(x['name'], i.get('command', '')); done |= {x['id']} if k == 'hand-in' else set()
                elif x.get('type') == 'tool_result':
                    res.append(x['tool_use_id'])
                    # the rules a builder reads hold these words too, so only a hand-in's own reply counts
                    if x['tool_use_id'] in done and 'handed in to the lane' in json.dumps(x.get('content')): handed = True
        events.append((t, d['type'], uses, res))
    return said, first, events, handed, name

def split(events, ph, name, det):
    t0 = events[0][0]; end = events[-1][0]
    calls, open_, idle, last = [], {}, [], None
    for t, who, uses, res in events:
        if last is not None and who == 'user' and not open_ and last[1] == 'assistant' and not res: idle.append((last[0], t))
        for i, k in uses: open_[i] = (t, k)
        for i in res:
            if i in open_: a, k = open_.pop(i); calls.append((a, t, k)); det.append((k, name[i], t - a))
        last = (t, who)
    calls += [(a, end, k) for a, k in open_.values()]
    calls += [(a, b, 'own runs waited on') for a, b in idle]
    cuts = {t0, end}
    for a, b, _ in calls: cuts |= {a, b}
    mine = [p for p in ph if p[1] > t0 and p[0] < end]
    for a, b, _ in mine: cuts |= {max(a, t0), min(b, end)}
    cuts = sorted(cuts); out = defaultdict(float); raw = defaultdict(float)
    for c in ('compiling', 'slot wait'):
        for a, b, k in mine:
            if k == c and b - a >= 1: out['n ' + c] += 1
    order = ['hand-in', 'checks, rest', 'review wait', 'own runs waited on', 'other tools']
    hold = [[] for _ in cuts]; run = [[] for _ in cuts]
    for a, b, k in calls:
        for j in range(bisect_left(cuts, a), bisect_left(cuts, b)): hold[j].append(k)
    for a, b, k in mine:
        for j in range(bisect_left(cuts, max(a, t0)), bisect_left(cuts, min(b, end))): run[j].append(k)
    gap = 0; spans = []
    for j in range(len(cuts) - 1):
        d = cuts[j + 1] - cuts[j]
        if not hold[j]: gap += d; continue
        if gap: spans.append(gap); gap = 0
        k = min(hold[j], key=order.index); raw[k] += d
        # a phase counts only while a call is open; a short call beside a background run takes the run's kind for its own few seconds
        if run[j] and k != 'review wait': k = min(run[j], key=RANK.get)
        out[k] += d
        if k == 'slot wait' and 'compiling' in run[j]: out['(slot wait beside a compile)'] += d
    if gap: spans.append(gap)
    for g in spans: out['stall' if g > STALL else 'model turns'] += g
    return end - t0, out, raw['hand-in'], len(spans)

def main():
    ph = phases(); rows = []; detail = defaultdict(lambda: [0, 0.0, []]); beside = defaultdict(lambda: [0.0, 0.0])
    fs = glob.glob(PROJ + '*/*.jsonl') + glob.glob(PROJ + '*/*/subagents/**/*.jsonl', recursive=True)
    for f in fs:
        try:
            with open(f, 'rb') as h: head = h.read(60000)
        except OSError: continue
        if b'BUILDER-BRIEF ' not in head: continue
        t = re.search(rb'"timestamp":\s*"([^"]+)"', head)
        if not t or not any(a[:10] <= t.group(1)[:10].decode() <= b[:10] for _, a, b in WINDOWS): continue
        said, first, events, handed, name = read(f)
        if first is None or not re.match(r'\s*BUILDER-BRIEF \d', said) or len(events) < 3: continue
        w = next((n for n, a, b in WINDOWS if ts(a + 'Z') <= first < ts(b + 'Z')), None)
        if not w: continue
        m = re.match(r'\s*BUILDER-BRIEF (\S+) (\S+)', said); k = re.search(r'KIND=([a-z-]+)', said); tr = re.search(r'TREE=(\S+)', said)
        tree = tr.group(1) if tr else ''
        det = []
        wall, out, hand, turns = split(events, ph.get(tree, []), name, det)
        for c, n, d in det:
            e = detail[(w, tree.split('/')[-1].startswith('light'), c, n)]; e[0] += 1; e[1] += d / 60; e[2].append(d)
        beside[w][0] += out['slot wait'] / 60; beside[w][1] += out['(slot wait beside a compile)'] / 60
        rows.append([w, m.group(1) + ' ' + m.group(2), k.group(1) if k else '?', os.path.basename(tree), 'sub' if '/subagents/' in f else 'own',
                     int(handed), turns, wall / 60, hand / 60] + [out[c] / 60 for c in CATS] + [int(out['n compiling']), int(out['n slot wait'])])
    rows.sort(key=lambda r: ([n for n, *_ in WINDOWS].index(r[0]), r[1]))
    with open(HERE + '/split.tsv', 'w') as o:
        o.write('\t'.join(['window', 'task', 'kind', 'tree', 'session', 'handed in', 'turns', 'wall min', 'builder-done min'] + CATS + ['compiles', 'slot waits']) + '\n')
        for r in rows: o.write('\t'.join(f'{x:.2f}' if isinstance(x, float) else str(x) for x in r) + '\n')
    tables(rows)
    for w, (a, b) in sorted(beside.items()): print(f'\n{w}: slot wait {a:.0f} min, of it {b:.0f} min while the same tree also compiled')
    for w, *_ in WINDOWS:
        for light in (False, True):
            for c in ('other tools', 'checks, rest', 'hand-in'):
                top = sorted(((v[1], v[0], st.median(v[2]), k[3]) for k, v in detail.items() if k[:3] == (w, light, c)), reverse=True)[:12]
                if not top: continue
                print(f"\n### {w}, {'light' if light else 'compiling'} trees, {c}: calls by minutes (a call's whole length, its phases in it)\n")
                print('| call | calls | minutes | median s |\n|---|---|---|---|')
                for m, n, md, x in top: print(f'| {x} | {n} | {m:.0f} | {md:.0f} |')

def tables(rows):
    picks = [('every builder launched', lambda r: True), ('handed in', lambda r: r[5]),
             ('fix, in a tree that compiles, handed in', lambda r: r[5] and r[2] == 'fix' and not r[3].startswith('light'))]
    for title, want in picks:
        print(f'\n## {title}\n')
        got = {n: [r for r in rows if r[0] == n and want(r)] for n, *_ in WINDOWS}
        print('| | ' + ' | '.join(f'{n} ({len(g)}) median min | share of all minutes' for n, g in got.items()) + ' |')
        print('|---' * (1 + 2 * len(got)) + '|')
        for name, i in [('wall', 7)] + [(c, 9 + j) for j, c in enumerate(CATS)] + [('(builder-done, whole)', 8), ('(turns, count)', 6), ('(compiles of 1 s or more, count)', 9 + len(CATS)), ('(slot waits of 1 s or more, count)', 10 + len(CATS))]:
            cells = []
            for g in got.values():
                tot = sum(r[7] for r in g) or 1
                cells.append(f'{st.median([r[i] for r in g]):.1f} | ' + (f'{100 * sum(r[i] for r in g) / tot:.0f}%' if i not in (6, 9 + len(CATS), 10 + len(CATS)) else '-') if g else '- | -')
            print(f'| {name} | ' + ' | '.join(cells) + ' |')

main()
