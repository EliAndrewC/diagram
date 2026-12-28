# S2633: plan review rounds a task, and what became of each finding's kind. usage: rounds.py <SINCE day> [<UNTIL day>]
# Reads every record of l7r-plan-reviews. A round is a reviewer's: a row by the arbiter or by `make decide` is none. A finding with a `harm`
# should not ship; one without is fixed and gone on from.
import collections, glob, json, re, sys
since, until = sys.argv[1], (sys.argv[2:] or ['9999'])[0]
HEAD = re.compile(r'^(?:\(removed\) )?#{2,4}\s+((?:[ST]\d+[a-z]?,\s*)*[ST]\d+[a-z]?)\b')
rounds, third, minor, settled = collections.Counter(), 0, [], 0
harms = []
for f in sorted(glob.glob('/diagram/.git/l7r-plan-reviews/*.json')):
    run = collections.Counter(); name = f.split('/')[-1].split('-')[0]
    for r in json.load(open(f)).get('block_reviews') or []:
        tasks = set(r.get('tasks') or [])
        for key in r['blocks']:
            if m := HEAD.match(key): tasks |= {t.strip() for t in m[1].split(',')}
        inside = since <= r.get('reviewed', '') <= until
        tool = r.get('declared') in ('round-arbiter', 'make decide')
        settled += inside and r.get('declared') == 'make decide'
        for t in tasks:
            run[t] += not tool
            if inside and not tool:
                rounds[name, t] += 1; third += run[t] == 3
            if tool or r['verdict'] == 'CLEAR': run[t] = 0
        if inside and not tool:
            for d in r.get('decisions') or []:
                if d.get('ruling') == 'NOT LEGITIMATE':
                    (harms if d.get('harm') else minor).append(f"{'+'.join(sorted(tasks))} {d['id']}: {d.get('harm') or d['summary']}"[:200])
n = len(rounds) or 1
print(f'TASKS {len(rounds)}, ROUNDS {sum(rounds.values())}, A TASK {sum(rounds.values()) / n:.2f}, third rounds running {third}')
print(f'SHOULD NOT SHIP {len(harms)}, FIX AND GO ON {len(minor)}, SETTLED with no review {settled}')
if '-v' in sys.argv: print('\n'.join(['## should not ship'] + harms + ['## fix and go on'] + minor))
