# bytes of the entries TO READ FIRST, whole, for each rule named by a task judged since 12-26
import json,subprocess,re,statistics as st
R='/diagram/.worktrees/b7/'
rows=json.load(open('/diagram/.git/l7r-plan-reviews/standalone-tasks.json'))['rule_rounds']
rules={m for r in rows for m in re.findall(r'[A-Z][A-Z0-9_]+\.[a-z][a-z0-9_]+',r.get('rule') or '')}
rules=sorted(rules)[::6][:45]
out=[]
for x in rules:
    t=subprocess.run(['make','-s','-C',R,'rule-history','RULE='+x],capture_output=True,text=True).stdout
    first=t.split('TO READ FIRST')[-1].split('\nNEAR')[0]
    n=0;c=0
    for f,l in re.findall(r'\] (docs/process/\S+?):(\d+)$',first,re.M):
        L=open(R+f).read().split('\n')[int(l)-1:]
        e=[L[0]]
        for y in L[1:]:
            if y.startswith('## '): break
            e.append(y)
        n+=len('\n'.join(e));c+=1
    out.append((n,c,x))
out.sort()
print(len(out),'median bytes',st.median(o[0] for o in out),'mean',st.mean(o[0] for o in out),'p90',out[int(len(out)*.9)],'max',out[-3:])
