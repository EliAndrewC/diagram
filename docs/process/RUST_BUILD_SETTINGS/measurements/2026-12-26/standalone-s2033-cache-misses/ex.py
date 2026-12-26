import json,glob
rows=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l or '2026-12-26T' not in l: continue
        try:r=json.loads(l)
        except: continue
        if r.get('t','')<'2026-12-26T17:07' or r.get('src')!='rust': continue
        if r['step'] in('shared-build','shared-fill','build','check','lint','cover-build','short'): rows.append(r)
rows.sort(key=lambda r:r['t0']); json.dump(rows,open('rows.json','w'))
from collections import Counter
print(Counter((r['clone'].split('/')[-1],r['step']) for r in rows))
