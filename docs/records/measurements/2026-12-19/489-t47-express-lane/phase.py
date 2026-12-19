# every Phase line of a window, kept as rows.json in the scratch directory: phase.py <scratch dir> [<from> <to>]
import json,glob,collections,os,sys
S=sys.argv[1]
lo,hi=sys.argv[2:4] or ['2026-12-19T01:35','2026-12-19T13:35']
rows=[]
for f in glob.glob('/diagram/.git/l7r-events/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"Phase"' not in l: continue
        try: r=json.loads(l)
        except Exception: continue
        if lo<=str(r.get('t0',''))<hi: rows.append(r)
print(len(rows))
seen=set()
for r in rows:
    s=r.get('step')
    if s in ('slot-tell','build','check','slot-wait','slot-small','tool-build','test') and s not in seen:
        seen.add(s); print(json.dumps(r)[:600])
json.dump(rows,open(S+'/rows.json','w'))
c=collections.Counter((r.get('step'),r.get('code')) for r in rows)
for k,v in c.most_common(30): print(k,v)
