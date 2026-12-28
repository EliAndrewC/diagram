exec(open('/tmp/s2256-l5c.py').read().split("import sys")[0])
import re
def show(t,c): print(t,c.most_common(22))
# decide refusals by first words of each finding
x=[a for a in o if a['role']=='builder' and inv('decide',a['cmd'])]
c=C.Counter()
for a in x:
  for m in re.findall(r'^\(\d+\) (.{0,140})',a['out'],re.M):
    c[re.sub(r'\b[STF]\d+(\.T\d+)?\b|\d+','#',m)[:75]]+=1
show('decide findings',c)
# review verdicts
w=[a for a in o if a['role']=='builder' and inv('wait-reply',a['cmd'])]
fm=C.Counter();
bysess=C.defaultdict(list)
for a in w:
  m=re.search(r'FORM=(\S+)',a['cmd']); f=m.group(1) if m else '?'
  v='BLOCKED' if re.search(r'^\W*BLOCKED\b',a['out'],re.M) else 'CLEAR' if re.search(r'^\W*CLEAR\b',a['out'],re.M) else 'none'
  s=p(a['t2'])-p(a['t']); fm[f,v]+=1; bysess[a['f']].append(s)
print(fm); d=[p(a['t2'])-p(a['t']) for a in w]; print('wait total',sum(d)/60,'<5s',sum(z<5 for z in d),'>=60',sum(z>=60 for z in d),len(d),'sessions',len(bysess))
# direct reading of plan-section failures
ps=[a for a in o if a['role']=='builder' and inv('plan-section',a['cmd'])]
c=C.Counter(); 
for a in ps:
  if a['err'] or len(a['out'])<400: c[re.sub(r'\b[STF]?\d+\S*','#',a['out'].replace('\n',' '))[:130]]+=1
show('plan-section short/err',c); sz=sorted(len(a['out']) for a in ps); print('size median',sz[len(sz)//2],'total MB',sum(sz)/1e6)
print('standalone share',sum('standalone' in a['cmd'] for a in ps),len(ps))
