import os,json,re,statistics as S
exec(open('/tmp/501-t58-w/list.py').read().split("c=collections")[0])
src=open('phase.py').read(); exec(src[src.index('def calls'):src.index('rows=[]')])
rows=[r for r in json.load(open('rows.json')) if r['tr'] and r['utc']>='2026-12-14' and not r['type'].startswith('fixup') and r['end']=='done']
W=[];n=0;nw=0
for r in rows:
    cs=sorted(c for p in r['files'] if os.path.exists(p) for c in calls(p))
    ag=[c for c in cs if c[2]=='Agent']
    n+=len(ag)
    for i,a in enumerate(ag):
        nx=ag[i+1][0] if i+1<len(ag) else 9e12
        w=[c for c in cs if 'wait-reply' in c[3] and c[2]=='Bash' and a[0]<=c[0]<nx]
        if w: W.append((w[-1][1]-a[0])/60)
        else: nw+=1
print('repairs',len(rows),'dispatches',n,'with a wait-reply',len(W),'none',nw,'median min',round(S.median(W),2),'p90',round(sorted(W)[int(.9*len(W))],2),'max',round(max(W),1),'sum',round(sum(W)))
