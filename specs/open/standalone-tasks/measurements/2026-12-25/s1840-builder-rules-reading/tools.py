# which tool calls run longest before the first code edit, in the same builders: each call's seconds from its request to its result
import runpy,io,contextlib,re,json,collections
with contextlib.redirect_stdout(io.StringIO()): g=runpy.run_path('first.py')
f=g['f'];m=g['m'];al=[];per=[]
for x in g['rows']:
    best=x[8];end=f(best[0]['timestamp'])+x[1]*60;st={};mine=[]
    for d in best:
        ts=f(d['timestamp'])
        if ts>end: break
        c=d['message']['content'];c=c if isinstance(c,list) else []
        for b in c:
            if b['type']=='tool_use': st[b['id']]=(ts,b['name'],b['input'])
            if b['type']=='tool_result' and b['tool_use_id'] in st:
                a,nm,i=st[b['tool_use_id']];mine.append((ts-a,nm,re.sub(r'\s+',' ',i.get('command') or i.get('file_path') or '')[:0] or re.sub(r'\s+',' ',str(i.get('command') or i.get('file_path') or i))))
    al+=[(s,x[0],n,c) for s,n,c in mine];per.append(sum(s for s,_,_ in mine))
print(len(al),'calls; seconds each: median',round(m([a[0] for a in al]),2))
for lo,hi in((0,1),(1,5),(5,20),(20,60),(60,9999)):
    v=[a[0] for a in al if lo<=a[0]<hi];print(lo,hi,len(v),round(sum(v)))
for s,t,n,c in sorted(al,reverse=True)[:32]: print(round(s,1),t,n,c[:170])
