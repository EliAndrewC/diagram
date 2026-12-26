# S1836: what the plan reviews of changes under 50 code lines cost, those of changes to tests alone in. usage: costs.py <reviews.json> <hand-ins.json>
import json,sys,collections,statistics as st
from datetime import datetime,timedelta
R=[r for r in json.load(open(sys.argv[1])) if r['code']]; C=[r for r in R if r['n']<50]
H=[h['m'] for h in json.load(open(sys.argv[2])) if h['code'] and h['n']<50 and h['m'] is not None]
b=[r['rework'] for r in C if r['verdict']=='BLOCKED' and r['rework']]
print(f"\ncosts, changes under 50 lines:\nreviews {len(C)} of {len(R)}, {sum(r['n']==0 for r in C)} of them of changes to tests alone")
print(f"a review, median: {st.median(r['wall'] for r in C):.0f} s, {st.median(r['tok'] for r in C)/1000:.0f} thousand tokens; all: {sum(r['wall'] for r in C)/60:.0f} minutes, {sum(r['tok'] for r in C)/1e6:.0f} M tokens")
print(f"a block to the next review, median: {st.median(b):.0f} s, over {len(b)}")
print(f"a hand-in, take to hand-in, median: {st.median(H):.0f} minutes, over {len(H)}")
for name,h in ('UTC',0),('Eastern',5):
    d=collections.Counter((datetime.fromisoformat(r['t0'][:19])-timedelta(hours=h)).date().isoformat() for r in C)
    print(f"busiest day, {name}: {d.most_common(1)}")
