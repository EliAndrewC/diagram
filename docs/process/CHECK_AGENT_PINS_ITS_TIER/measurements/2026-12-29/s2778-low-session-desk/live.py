# S2778: what `session-desk` costs in its live runs, and what came of them, so that the runs at low are set beside those at medium.
# usage: live.py <from utc> [<to utc>] [read], from the root of a tree. The last lines are the figures; with `read`, each run's asks and
# report are printed too, side by side, for a reader to judge. What a helper's own sub-agents cost is not counted.
import datetime as dt, glob, json, os, statistics as st, sys
sys.path.insert(0, 'docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6')
from price import of
show = 'read' in sys.argv
a, b = ([x for x in sys.argv[1:] if x != 'read'] + ['9'])[:2]
at = lambda s: dt.datetime.fromisoformat(s[:19]).timestamp()
desk = []
for l in open('/diagram/.git/l7r-lane/watchdog.jsonl', errors='replace'):
    if '"event":"desk"' in l:
        d = json.loads(l)
        s = os.path.basename(d['log'])[len('session-desk-'):][:17]
        if s[:2] == '20': desk.append((dt.datetime.strptime(s, '%Y-%m-%dT%H%M%S').timestamp(), d))
runs = []
for f in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-coordinator/*.jsonl')):
    if '"agentSetting":"session-desk"' not in open(f, errors='replace').read(400): continue
    rows = [json.loads(l) for l in open(f, errors='replace') if l.startswith('{')]
    t = [r['timestamp'] for r in rows if r.get('timestamp')]
    model = {r['message'].get('model') for r in rows if r.get('type') == 'assistant'} - {'<synthetic>'}
    if not t or not model or not a <= t[0] < b: continue
    # several helpers can start within half a minute: the run's own log is the last one opened before it
    near = sorted(((at(t[0]) - s, i) for i, (s, d) in enumerate(desk) if 0 <= at(t[0]) - s < 30))
    runs.append((t[0], of(f), (at(t[-1]) - at(t[0])) / 60, desk[near[0][1]][1] if near else None, '+'.join(sorted(model))))
for t, p, m, d, model in sorted(runs, key=lambda r: r[0]):
    print(t[:19], round(p), 'k', round(m, 1), 'min', model, 'no report found' if d is None else 'woke %s' % d['woke'])
    if show and d: print('  ASKS:', d['asks'], '\n  REPORT:', d['report'], '\n')
if runs:
    p = [r[1] for r in runs]; m = [r[2] for r in runs]; d = [r[3] for r in runs if r[3]]
    print(len(runs), 'runs; price middle', round(st.median(p)), 'k, mean', round(st.mean(p)), 'k; minutes middle', round(st.median(m), 1))
    print(len(d), 'with a report,', sum(x['woke'] > 0 for x in d), 'of them woke the session')
