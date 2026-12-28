# The two filed misses and the by-hand misses of the same command, each with its mean's standard error at the look
src=open(__import__('os').path.dirname(__import__('os').path.abspath(__file__))+'/hours.py').read().split("def show(")[0]
src=src.replace("ids={};cx={};ev=[]","ids={};cx={};ev=[];rf={}").replace(
"            elif x['type']=='tool_result' and not x.get('is_error')",
"            elif x['type']=='tool_result' and x.get('is_error') and \"a builder's call reads at most\" in json.dumps(x['content']) and 'BLOCKED' in json.dumps(x['content']): rf.setdefault(len(ids),r['timestamp'])\n            elif x['type']=='tool_result' and not x.get('is_error')").replace("ev,m[1]))","ev,m[1],sorted(rf.values())))")
exec(src)
import math
def look(name,s,e,line,k):
    v=[]
    for b in B:
        if s<=b[0]<=e and sum(q<=e for q in b[1])>=15:
            v.append(sum(z for t,z in b[2] if t<=e) if k=='late' else sum(t<=e for t in b[4]))
    m=st.mean(v);se=st.stdev(v)/math.sqrt(len(v));print(name,k,'n',len(v),'mean',round(m,2),'se',round(se,2),'line',line,'miss' if m-line>2*se else 'within scatter' if m>line else 'good')
look('S2538 look 1','2026-12-28T17:26:54','2026-12-28T18:30:38',130,'late')
look('S2246 look 1','2026-12-28T18:35:08','2026-12-28T19:44:40',1.2,'refused')
look('S2246 now','2026-12-28T18:35:08','2026-12-28T22:19:00',1.2,'refused')
look('S2211 look 1','2026-12-28T02:11:46','2026-12-28T16:30:00',1.2,'refused')
