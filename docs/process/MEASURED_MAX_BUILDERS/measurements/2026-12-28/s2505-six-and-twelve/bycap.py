# the fixed compile and the clock by power cap: only compiles whose cap samples from 70 s before to 15 s after all agree
import json,statistics as st,collections as C,calendar,time
R=[json.loads(l) for l in open('/home/agent/.claude/jobs/dee7e504/tmp/arms/probe.jsonl')]
T=lambda u:calendar.timegm(time.strptime(u,'%Y-%m-%dT%H:%M:%SZ'))
caps=[(T(r['utc']),r['cap_w'],r.get('ghz')) for r in R if r.get('cap_w')]
held=None; X=C.defaultdict(list); G=C.defaultdict(list); H=[]
for r in R:
    if r['kind']=='count': held=r.get('held')
    if r.get('cap_w') and held is not None: G[(round(r['cap_w']),'10+' if held>=10 else '5-9' if held>=5 else '<5')].append(r['ghz'])
    if r['kind']=='compile' and held is not None:
        t=T(r['utc']); w=r['wall']; c={round(k) for a,k,_ in caps if t-w-12<=a<=t+2}
        if len(c)==1: X[(c.pop(),'10+' if held>=10 else '5-9' if held>=5 else '<5')].append((w,r['cpu'],r['ghz']))
for k in sorted(X): v=X[k]; print(k[0],'W',k[1],'builders:',len(v),'compiles, wall',round(st.median(a for a,_,_ in v),2),'cpu',round(st.median(b for _,b,_ in v),2),'| clock GHz',round(st.median(G[k]),2),'of',len(G[k]))
print('compiles left out, cap moved:',sum(r['kind']=='compile' for r in R)-sum(map(len,X.values())))
