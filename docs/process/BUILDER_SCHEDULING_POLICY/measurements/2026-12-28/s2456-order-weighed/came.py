# For each finished task filed with a saving: every place its closed file speaks of minutes a day, the title left out.
import json,re
R=json.load(open('rows.json')); g='/diagram/.worktrees/light1/specs/closed/standalone-tasks/'
n=0
for x in R.values():
    m=re.match(r'([\d.]+) min',x['benefit'] or '')
    if not m or float(m[1])==0 or 'done' not in x: continue
    n+=1
    try: t=open(g+x['id']+'.md').read().split('\n---\n',1)[1]
    except OSError: continue
    hits=[t[max(0,h.start()-110):h.end()+50].replace('\n',' ') for h in re.finditer(r'\d[\d.,]* (?:\w+ ){0,3}?(?:minutes|min)(?: \w+){0,2} a day|\d min/day|\d minutes each day',t)]
    hits=[h for h in hits if 'folded in' not in h][:3]
    if hits: print(x['id'],m[1],'|| '+' || '.join(hits))
print(n)
