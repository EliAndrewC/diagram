# AGENT_MODEL_BY_WORK_KIND's measure: what each dispatch was decided to run on, and the marked ones whose reason names reading work.
# usage: python3 -I measure.py <make guard-log GUARD=agent-model's output> <lane.jsonl> <window: the last N tasks landed>
import json, re, sys
from collections import Counter
N = int(sys.argv[3])
landed = []
for l in open(sys.argv[2]):
    if l.startswith('{'):
        r = json.loads(l)
        t = r.get('landed') if r.get('event') == 'landed' else r.get('tasks') if r.get('event') == 'direct' else None
        if t:
            landed.append((r['utc'][:19], len(t)))
landed.sort()
got, since = 0, ''
for utc, n in reversed(landed):
    got += n; since = utc
    if got >= N: break
rows = [m.groups() for m in (re.match(r'(\S+)\s+\S+\s+agent-model\s+(\S+)\s+\S+\s+(.*)', l) for l in open(sys.argv[1])) if m]
READS = re.compile(r"session's model: (reads?|reading|fetch\w*|translat\w*|extract\w*|lists?|collects?|counts?)\b", re.I)
def tell(name, win):
    print(f'{name}_opens\t{win[0][0]}'); print(f'{name}_ends\t{win[-1][0]}')
    for k, v in sorted(Counter(r[1] for r in win).items()): print(f'{name}\t{k}\t{v}')
    marked = [r for r in win if r[1] == 'permitted/session-model']
    hits = [r for r in marked if READS.search(r[2])]
    print(f'{name}\tmarked_whose_reason_opens_on_reading\t{len(hits)}')
    for r in hits: print(f'{name}\treading\t{r[0]}\t{r[2]}')
tell('log', rows)
print(f'window_tasks_landed\t{got}')
tell('window', [r for r in rows if r[0] >= since])
