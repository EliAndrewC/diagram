# S2586: the blocks that refuse answers alone, and what came next. usage: count.py <SINCE day> [<UNTIL day>]
# Reads every record of l7r-plan-reviews. A block is ANSWERS ALONE by its ids: only the attempts, the reasons or a numbered question of a list.
# One is SAID SO where each refused decision says it asks nothing more (`asks_more`, `left_out`); its next round is the tool's or a reviewer's.
import json, glob, re, sys
since, until = sys.argv[1], (sys.argv[2:] or ['9999'])[0]
LIST = re.compile(r'(T\d+ )?((Aim|Measurement|Speed-up|Lane|Hook|Check|Task handling|Review|Rule text|Move|Research|Map|Token\S*|Process change|Process) \d+|Attempts|Reasons)$')
bad = lambda r: [d for d in r.get('decisions') or [] if d.get('ruling') == 'NOT LEGITIMATE']
def nothing_more(d):
    if d['id'] == 'Attempts': return bool(d.get('left_out')) and all(a.get('asks_more') is False for a in d['left_out'])
    return d.get('asks_more') is False
# a row the tool wrote: S2117's form for a plan names the attempts, S2586's is `Answers`
by_tool = lambda r: r.get('by') == 'make decide' or any(d['id'] == 'Answers' or d.get('summary', '').startswith('answer 2 now names') for d in r.get('decisions') or [])
blocked = alone = said = again = settled = words = attempts = 0; left = []
for f in sorted(glob.glob('/diagram/.git/l7r-plan-reviews/*.json')):
    rec = json.load(open(f)); of = {}
    # the same verdict recorded twice in a row is one round
    for r in rec.get('block_reviews') or []:
        key = '+'.join(r.get('tasks') or sorted({m[0] for b in r.get('blocks') or [] if (m := re.search(r'\b[ST]\d+[a-z]?\b', b))}))
        of.setdefault(('plan', key), []).append(r)
    for r in rec.get('rule_rounds') or []:
        if r.get('alone') or r.get('by') == 'make decide': of.setdefault(('rule', r['task']), []).append(r)
    for (kind, task), rows in of.items():
        for i, r in enumerate(rows):
            if not since <= r.get('reviewed', '') <= until: continue
            # a plan's settled row stands among the rule's too, and is counted with the plan
            settled += by_tool(r) and (kind == 'plan' or rows[i - 1].get('alone', False))
            # one whose answer was changed is S2586's; one that named attempts alone is S2117's
            own = [d for n in rows[max(i - 1, 0):i] for d in bad(n)]
            words += by_tool(r) and (any(d['id'] == 'Answers' and ' changed' in d['summary'] for d in r.get('decisions') or []) or kind == 'rule' and any(d['id'] != 'Attempts' for d in own))
            refused = bad(r)
            if not refused or (i and bad(rows[i - 1]) == refused): continue
            blocked += 1; alone += all(LIST.match(d['id']) for d in refused); attempts += all(d['id'] == 'Attempts' for d in refused)
            if not all(map(nothing_more, refused)): continue
            said += 1; nxt = next((n for n in rows[i + 1:] if bad(n) != refused), None)
            if nxt and not by_tool(nxt): again += 1; left.append(f'{task} ({kind})')
print(f'BLOCKED {blocked}, by their ids for answers alone {alone}, {attempts} of them for attempts and nothing else')
print(f'SAID SO {said}, of them judged by a reviewer again {again}: ' + (', '.join(left) or 'none'))
print(f'SETTLED {settled} by make decide or make plan-delta')
print(f'WITH AN ANSWER CHANGED {words}')
