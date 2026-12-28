# What the lane's headless agents opened with and how long their cache was kept. usage: launches.py <SINCE> [UNTIL], both YYYY-MM-DDTHH:MM:SS
# in UTC. A row a kind of agent: its runs; the tokens it wrote for an hour and for 5 minutes, and those that calls after a gap of over
# 270 s wrote; the middle characters of its agent list; the starts of agents it was refused as denied; and the agents it started.
# An agent but a builder that ran outside the coordinator's tree was no launch of the lane's (a trial, a script's): its row says so (S2705).
import sys, json, glob, os, statistics as S, collections as C
from datetime import datetime as D, timezone as Z
since, until = sys.argv[1], (sys.argv[2:] or ['9'])[0]
start = D.fromisoformat(since).replace(tzinfo=Z.utc).timestamp()
new = lambda: dict(runs=0, hour=0, five=0, gaps=0, after=0, chars=[], denied=0, started=C.Counter())
rows = C.defaultdict(new)
for f in glob.glob(os.path.expanduser('~/.claude/projects/*/*.jsonl')):
    if not os.path.exists(f) or os.path.getmtime(f) < start: continue
    who, first, seen, last, one = None, None, set(), None, new()
    for l in open(f, errors='replace'):
        try: d = json.loads(l)
        except ValueError: continue
        t = (d.get('timestamp') or '')[:19]
        first = first or t
        if d.get('type') == 'agent-setting': who = d.get('agentSetting')
        a = d.get('attachment') or {}
        if a.get('type') == 'agent_listing_delta': one['chars'].append(len(json.dumps(a, ensure_ascii=False)))
        m = d.get('message') if isinstance(d.get('message'), dict) else {}
        for b in m.get('content') if isinstance(m.get('content'), list) else []:
            if b.get('type') == 'tool_use' and b['name'] == 'Agent' and b['id'] not in seen:
                seen.add(b['id']); one['started'][b['input'].get('subagent_type')] += 1
            if b.get('type') == 'tool_result' and b.get('is_error') and 'denied by permission rule' in json.dumps(b) and "Agent(" in json.dumps(b): one['denied'] += 1
        u = m.get('usage')
        if u and m.get('id') not in seen:
            seen.add(m.get('id')); c = u.get('cache_creation') or {}
            one['hour'] += c.get('ephemeral_1h_input_tokens', 0); one['five'] += c.get('ephemeral_5m_input_tokens', 0)
            if last and (D.fromisoformat(t) - D.fromisoformat(last)).total_seconds() > 270:
                one['gaps'] += 1; one['after'] += u.get('cache_creation_input_tokens', 0)
            last = t
    if not who or not first or not since <= first < until: continue
    if who != 'builder' and not f.split('/')[-2].endswith('-worktrees-coordinator'): who += " (not the lane's)"
    r = rows[who]; r['runs'] += 1
    for k in ('hour', 'five', 'gaps', 'after', 'denied'): r[k] += one[k]
    r['chars'] += one['chars'][:1]; r['started'].update(one['started'])
print('| agent | runs | written for an hour k | for 5 minutes k | gaps | written after them k | agent list, middle characters | starts denied | started |')
for w, r in sorted(rows.items(), key=lambda x: -x[1]['runs']):
    print(f"| {w} | {r['runs']} | {r['hour']/1e3:.0f} | {r['five']/1e3:.0f} | {r['gaps']} | {r['after']/1e3:.0f} | {S.median(r['chars']) if r['chars'] else '-'} | {r['denied']} | {', '.join(f'{k} {n}' for k, n in r['started'].most_common())} |")
