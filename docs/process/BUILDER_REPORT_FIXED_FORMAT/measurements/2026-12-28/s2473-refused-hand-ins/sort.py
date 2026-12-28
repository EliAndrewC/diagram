import json,re,collections
o=json.load(open('/tmp/s2473-replies.json'))
c=collections.defaultdict(collections.Counter);rows=[]
for t,w,s in o:
    if t<'2026-12-28T02:45': continue
    h='A 02:45-20:42' if t<'2026-12-28T20:42' else 'B after S1280'
    if re.search(r'^.{0,40}handed in to the lane|handed in to the lane',s): c[h]['OK']+=1; continue
    m=re.search(r'(?:hand-in: (?:STOPPED|NOT VERIFIED|refused)|builder-done: refused)[^\n]*(?:\n(?!make: )[^\n]*){0,3}',s)
    if not m: c[h]['no verdict']+=1; continue
    b=m.group(0)
    for k,r in [('conflict','STOPPED'),('unverified','NOT VERIFIED'),('GUARD= missing','GUARD_EDIT_OK: line|owes a GUARD_EDIT'),
      ('no green: docs moved','for exactly what this tree holds'),('no green: crate','no green make builder-checks'),
      ('judged','is judged by'),('plan review','plan review|plan-delta|make decide|CLEAR'),('record','change to our process by its field'),
      ('which rule','which rule of it'),('aims',r'three aims'),('questions','not all answered'),('approach','Approach block'),('no tree','holds no pool tree'),('unresolved markers','marker|unmerged|not verified|dropped')]:
        if re.search(r,b): break
    else: k='other'
    c[h][k]+=1; rows.append((t,w,k,re.sub(r'\s+',' ',b)[:900]))
for h in sorted(c): print(h,c[h].most_common())
open('/tmp/s2473-rows.txt','w').write('\n'.join(' | '.join(r) for r in rows))
