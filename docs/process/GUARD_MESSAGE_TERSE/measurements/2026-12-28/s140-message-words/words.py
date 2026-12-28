import sys; sys.argv=['r','2026-12-24','2026-12-28','40']
sys.path.insert(0,'.')
from rank import R,days
rows=[]
for k,v in R.items():
    w=sum(x['tok']*1.25+x['carry']*.1 for x in v)/days
    rows.append((w,k,v))
rows.sort(key=lambda r:-r[0])
print(len(rows),'messages; words k weighted/day',round(sum(r[0] for r in rows)/1e3),'over 1920:',sum(r[0]>1920 for r in rows))
o=open('texts.txt','w')
for i,(w,k,v) in enumerate(rows):
    if w<1920: break
    last=max(v,key=lambda x:x['d'])
    print(i+1,round(w/1e3,1),f"{len(v)/days:.0f}/d",last['ch'],last['d'][5:],k)
    o.write(f"=== {i+1} {k} {w/1e3:.1f}k {len(v)/days:.0f}/d last {last['d']}\n{last['text'][:2200]}\n")
