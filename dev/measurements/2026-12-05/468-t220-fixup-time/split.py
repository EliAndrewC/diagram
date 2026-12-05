#!/usr/bin/env python3
"""468 T220: where a runner-started fix-up builder's time goes, by class of red.

Reads only: the lane log (fixup / fixed / owed-with-agent_log events), the
repairs log, the builders' transcripts (~/.claude/projects/-diagram--worktrees-b*/)
and the feature event logs' Pre/PostToolUse, Phase, UserPromptSubmit and Stop
events for each builder session id. Prints per-repair rows and per-class sums.
"""
import json, glob, re, sys, collections, datetime as dt

DAY = sys.argv[1] if len(sys.argv) > 1 else '2026-12-05'
COMMON = '/diagram/.git'

def ts(s):
    s = s.replace('Z', '+00:00')
    return dt.datetime.fromisoformat(s).timestamp()

lane = [json.loads(l) for l in open(f'{COMMON}/l7r-lane/lane.jsonl') if l.strip()]
fixups, fixed, launches = {}, {}, collections.defaultdict(list)
open_batch = {}
for e in lane:
    u = e.get('utc', '')
    if not u.startswith(DAY):
        continue
    if e.get('event') == 'fixup':
        fixups[e['repair']] = e
        open_batch[e['batch']] = e['repair']
    elif e.get('event') == 'fixed' and e.get('batch') in open_batch:
        fixed.setdefault(open_batch.pop(e['batch']), e)
    elif e.get('event') == 'owed' and e.get('agent_log') and e.get('repair'):
        launches[e['repair']].append(ts(u))

def klass(units):
    """Four classes: lint only, lint and coverage, coverage only, review only (a batch's review finding riding
    beside a lint is counted with the lint; the brief's "(+n more, in the gate's output)" unit names no class)."""
    lint = any(u.endswith(' lint') for u in units)
    cover = any('cover' in u for u in units if '(+' not in u)
    if lint and cover: return 'lint+coverage'
    if lint: return 'lint'
    if cover: return 'coverage'
    return 'review'


# sessions: transcript first prompt names KIND=fixup and the repair
sessions = collections.defaultdict(list)
# every red the brief's RED line names (the lane's fixup line keeps only the first, 468 T222)
brief_red = {}
for f in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-b*/*.jsonl'):
    first = None
    for l in open(f):
        e = json.loads(l)
        if e.get('type') == 'user' and isinstance(e['message'].get('content'), str):
            first = e
            break
    if not first or not first['timestamp'].startswith(DAY):
        continue
    c = first['message']['content']
    if 'KIND=fixup' not in c:
        continue
    m = re.search(r'REPAIR=(r\d+)|\b(r\d{3})\b', c)
    rep = m.group(1) or m.group(2)
    sessions[rep].append((f.split('/')[-1][:-6], f))
    red = re.search(r'RED: ([^\n]*?)\. Read first', c)
    if red:
        brief_red.setdefault(rep, red.group(1).split('; '))

# events per sid
evs = collections.defaultdict(list)
sids = {s for v in sessions.values() for s, _ in v}
for f in glob.glob(f'{COMMON}/l7r-events/*.jsonl'):
    for l in open(f):
        if '"sid"' not in l:
            continue
        try:
            e = json.loads(l)
        except Exception:
            continue
        if e.get('sid') in sids:
            evs[e['sid']].append(e)

def bash_class(cmd, mk):
    c = cmd or ''
    if mk == 'builder-done' or 'builder-done' in c: return 'hand-in'
    if mk in ('builder-checks', 'crate-checks', 'guard-messages') or 'builder-checks' in c or 'crate-checks' in c: return 'checks'
    if mk in ('lint-fix', 'lint') or 'lint-fix' in c or 'clippy' in c: return 'lint-run'
    if mk == 'rust-test' or 'rust-test' in c or 'cargo test' in c: return 'test-run'
    if 'tail --pid' in c or mk is None and 'sleep' in c: return 'wait'
    if mk in ('plan-section', 'task-add', 'builder-brief') : return 'read'
    if re.match(r'\s*(cd \S+ && )?(cat|head|tail|sed -n|grep|rg|ls|git (-C \S+ )?(log|show|diff|status|blame)|find|wc)\b', c): return 'read'
    if mk: return 'make-other'
    return 'shell-other'

def session_split(sid, path):
    # tool calls from transcript (command text), timings from transcript ts
    uses, res = {}, {}
    t_first = t_last = None
    t_first_edit = None
    turns = 0
    for l in open(path):
        e = json.loads(l)
        t = e.get('timestamp')
        if not t:
            continue
        tt = ts(t)
        t_first = tt if t_first is None else t_first
        t_last = tt
        m = e.get('message') or {}
        if e.get('type') == 'assistant':
            turns += 1
            for b in m.get('content') or []:
                if isinstance(b, dict) and b.get('type') == 'tool_use':
                    uses[b['id']] = (tt, b['name'], b.get('input') or {})
                    if b['name'] in ('Edit', 'Write', 'MultiEdit') and t_first_edit is None:
                        t_first_edit = tt
        elif e.get('type') == 'user' and isinstance(m.get('content'), list):
            for b in m['content']:
                if isinstance(b, dict) and b.get('type') == 'tool_result':
                    res[b['tool_use_id']] = (tt, str(b.get('content'))[:400])
    # make target per tool id from events
    mk = {e['id']: e.get('make') for e in evs[sid] if e.get('ev') == 'PreToolUse' and e.get('id')}
    ivals = []
    last_bg = 'wait'
    for tid, (t0, name, inp) in sorted(uses.items(), key=lambda x: x[1][0]):
        if tid not in res:
            continue
        t1 = res[tid][0]
        if name == 'Bash':
            k = bash_class(inp.get('command'), mk.get(tid))
            if k == 'wait':
                k = last_bg + '(wait)' if last_bg != 'wait' else 'wait'
            if 'background' in res[tid][1] and k not in ('read',):
                last_bg = k.replace('(wait)', '')
        elif name in ('Read', 'Grep', 'Glob'):
            k = 'read'
        elif name in ('Edit', 'Write', 'MultiEdit'):
            k = 'edit'
        else:
            k = 'tool-' + name
        ivals.append((t0, t1, k))
    # sweep: each moment to the highest-priority open class; rest is model time
    pri = ['hand-in', 'checks', 'checks(wait)', 'lint-run', 'lint-run(wait)', 'test-run', 'test-run(wait)',
           'make-other', 'make-other(wait)', 'wait', 'shell-other', 'read', 'edit']
    rank = lambda k: pri.index(k) if k in pri else len(pri)
    pts = sorted({t_first, t_last} | {a for a, _, _ in ivals} | {b for _, b, _ in ivals})
    out = collections.Counter()
    for a, b in zip(pts, pts[1:]):
        act = [k for x, y, k in ivals if x <= a and y >= b]
        out[min(act, key=rank) if act else 'model'] += b - a
    # phases inside make runs
    ph = collections.Counter()
    for e in evs[sid]:
        if e.get('ev') == 'Phase' and e.get('t0') and e.get('t1'):
            ph[f"{e.get('make')}/{e.get('step')}"] += ts(e['t1']) - ts(e['t0'])
    return dict(span=t_last - t_first, t_first=t_first, t_last=t_last, first_edit=t_first_edit,
                split=out, phases=ph, turns=turns, calls=len(ivals))

rows = []
for rep, fe in sorted(fixups.items()):
    if rep not in sessions:
        rows.append(dict(rep=rep, cls=klass(fe['units']), missing=True))
        continue
    ss = sorted((session_split(s, p) | {'sid': s} for s, p in sessions[rep]), key=lambda r: r['t_first'])
    t_fix = ts(fe['utc'])
    t_done = ts(fixed[rep]['utc']) if rep in fixed else None
    t_launch = min(launches[rep]) if launches[rep] else None
    rows.append(dict(rep=rep, cls=klass(brief_red.get(rep, fe['units'])), units=brief_red.get(rep, fe['units']), batch=fe['batch'],
                     to_launch=(t_launch - t_fix) if t_launch else None,
                     launch_to_first=(ss[0]['t_first'] - t_launch) if t_launch else None,
                     whole=(t_done - t_fix) if t_done else None,
                     sessions=ss))

json.dump(rows, open(sys.argv[2], 'w'), default=lambda o: dict(o) if isinstance(o, collections.Counter) else str(o), indent=1) if len(sys.argv) > 2 else None

M = lambda s: f'{s/60:5.1f}'
cols = ['model', 'read', 'edit', 'lint-run', 'lint-run(wait)', 'test-run', 'test-run(wait)', 'checks', 'checks(wait)', 'hand-in', 'make-other', 'shell-other', 'wait']
print('repair class        whole  tolaunch sess  span  ' + ' '.join(f'{c[:9]:>9}' for c in cols) + '  pre-edit turns')
tot = collections.defaultdict(collections.Counter)
for r in rows:
    if r.get('missing'):
        print(f"{r['rep']} {r['cls']:<16} (no runner transcript: session-dispatched)")
        continue
    sp = collections.Counter()
    for s in r['sessions']:
        sp.update(s['split'])
    span = sum(s['span'] for s in r['sessions'])
    main = max(r['sessions'], key=lambda s: s['span'])
    pre = (main['first_edit'] - main['t_first']) if main['first_edit'] else main['span']
    turns = sum(s['turns'] for s in r['sessions'])
    print(f"{r['rep']} {r['cls']:<16} {M(r['whole'] or 0)} {M(r['to_launch'] or 0)}   {len(r['sessions'])}  {M(span)}  " +
          ' '.join(f'{M(sp[c]):>9}' for c in cols) + f"  {M(pre)} {turns:4d}")
    t = tot[r['cls']]
    t['n'] += 1; t['whole'] += r['whole'] or 0; t['to_launch'] += r['to_launch'] or 0; t['span'] += span
    t['pre_edit'] += pre; t['launch_gap'] += r['launch_to_first'] or 0
    t.update(sp)
    for s in r['sessions']:
        for k, v in s['phases'].items():
            t['phase:' + k] += v
print()
allc = collections.Counter()
for c, t in sorted(tot.items()):
    allc.update(t)
    print(f"== {c}: n={t['n']} whole={M(t['whole'])} to_launch={M(t['to_launch'])} launch->transcript={M(t['launch_gap'])} span={M(t['span'])} pre-first-edit={M(t['pre_edit'])} (min)")
    print('   ' + '  '.join(f'{k}={M(t[k]).strip()}' for k in cols if t[k]))
print(f"== ALL: n={allc['n']} whole={M(allc['whole'])} to_launch={M(allc['to_launch'])} span={M(allc['span'])} pre-first-edit={M(allc['pre_edit'])}")
print('   ' + '  '.join(f'{k}={M(allc[k]).strip()}' for k in cols if allc[k]))
print('\nPhases (min, summed over sessions), by class:')
for c, t in sorted(tot.items()):
    ph = sorted(((k[6:], v) for k, v in t.items() if k.startswith('phase:') and v >= 6), key=lambda x: -x[1])
    print(f"-- {c}: " + '  '.join(f'{k}={M(v).strip()}' for k, v in ph[:14]))
