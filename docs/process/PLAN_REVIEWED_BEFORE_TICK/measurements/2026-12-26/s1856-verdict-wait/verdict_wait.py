# S1856: how long a builder with a change of 50 code lines or more had nothing left to do but wait for its plan review's verdict, how often
# that verdict was BLOCKED, and what a task costs a new builder. usage: verdict_wait.py <489-t82-passes.json> <hand-ins.json> <since> <until>
import collections, json, re, sys
from datetime import datetime
reviews, hand_ins, (since, until) = json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), sys.argv[3:5]
at = lambda s: datetime.fromisoformat(s.rstrip('Z') + '+00:00').timestamp()
q = lambda v, p: sorted(v)[int((len(v) - 1) * p)]
WAIT = re.compile(r'wait-reply|tail --pid|tail -f /dev/null|\bsleep \d')
trees = collections.defaultdict(list)
for h in hand_ins:
    if h['take'] and h['m'] is not None and h['code'] and h['n'] >= 50: trees[h['tree'].split('/')[-1]].append(h)
def calls(path):
    # each tool call of a transcript: its start, its end, the tool and its input
    use, out = {}, []
    try: lines = open(path, errors='replace').readlines()
    except FileNotFoundError: return out
    for l in lines:
        try: r = json.loads(l)
        except ValueError: continue
        c = (r.get('message') or {}).get('content')
        if not isinstance(c, list) or not r.get('timestamp'): continue
        for x in c:
            if not isinstance(x, dict): continue
            if x.get('type') == 'tool_use': use[x['id']] = (at(r['timestamp']), x['name'], json.dumps(x['input']))
            elif x.get('type') == 'tool_result' and x['tool_use_id'] in use:
                a = use.pop(x['tool_use_id']); out.append((a[0], at(r['timestamp']), a[1], a[2]))
    return out
read, rows = {}, []
for r in reviews:
    if r['type'] != 'plan' or not since <= r['t0'] < until: continue
    m = re.search(r'worktrees-([\w-]+?)/', r['parent'].split('projects/')[-1])
    h = next((h for h in trees.get(m and m[1], []) if h['take'][:19] <= r['t0'] <= h['utc'][:19]), None)
    if not h: continue
    if r['parent'] not in read: read[r['parent']] = calls(r['parent'])
    if not read[r['parent']]: continue
    # from the end of the builder's last call that was work to the verdict: thinking and writing count as waiting, so this is the most it can be
    sent, said = at(r['t0']), r['end']
    work = [min(e, said) for s, e, tool, given in read[r['parent']] if s < said and tool != 'Agent' and not WAIT.search(given)]
    rows.append(dict(task=h['task'], blocked=r['verdict'] == 'BLOCKED', idle=said - max(work + [sent]), rework=r.get('rework_s')))
days = (at(until) - at(since)) / 86400
idle = [x for x in rows if x['idle'] > 5]; blocked = [x for x in idle if x['blocked']]
tasks, wait = len({x['task'] for x in rows}), sum(x['idle'] for x in idle) / 60
warm = [x['rework'] / 60 for x in blocked if x['rework']]
print(f"{since} to {until}, {days:.2f} days: {len(rows)} reviews of {tasks} hand-ins, {sum(x['blocked'] for x in rows)} blocked")
print(f"waited on: {len(idle)} verdicts, {wait:.0f} min, {wait / days:.0f} a day, {60 * wait / tasks:.0f} s a hand-in, {60 * wait / len(idle):.0f} s a verdict")
print(f"blocked of those: {len(blocked)} ({100 * len(blocked) / len(idle):.0f}%), {len(blocked) / days:.1f} a day; the wait saved for each: {wait / len(blocked):.1f} min")
print(f"mended by its own builder, block to next review: median {q(warm, .5):.1f} min, of {len(warm)}")
done = [h for h in hand_ins if h['m'] is not None and since <= h['utc'] < until]
for name, some in (('under 10 code lines', [h for h in done if h['code'] and h['n'] < 10]), ('no code', [h for h in done if not h['code']])):
    v = [h['m'] for h in some]; print(f"a new builder, take to hand-in, {name}: quickest tenth {q(v, .1):.1f} min, median {q(v, .5):.1f}, of {len(v)}")
