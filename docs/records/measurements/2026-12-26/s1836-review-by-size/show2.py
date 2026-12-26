# the blocks a..b blind: number, task and 800 characters from where the reply says what blocks; no size, no commit, nothing of what followed
# usage: show2.py <a> <b> <blocks.json>
import json,sys,re
b=json.load(open(sys.argv[3]))
P=re.compile(r"What blocks|[Bb]locking|[Bb]locker|What fails|What to (?:change|fix)|To change|What (?:is|must)|Why (?:it|this|D\w+|\w+) (?:fails|blocks|is not)|NOT LEGITIMATE(?=[:.(*,]*\s*(?:\*\*)?[:(-])|The (?:gap|narrowing|problem)")
idx=[int(x) for x in sys.argv[1].split(',')] if ',' in sys.argv[1] else range(int(sys.argv[1]),min(int(sys.argv[2]),len(b)))
for i in idx:
    t=re.sub(r'\s+',' ',b[i]['last']); t=re.sub(r'/diagram/\.worktrees/b\d+/|/tmp/l7r-check/\S+|\*\*|`','',t)
    m=next((m for m in P.finditer(t) if m.start()>60),None); a=m.start() if m and m.start()<len(t)-350 else 200
    print(f'#{i} {b[i]["task"][:22]}: {t[a:a+800]}\n')
