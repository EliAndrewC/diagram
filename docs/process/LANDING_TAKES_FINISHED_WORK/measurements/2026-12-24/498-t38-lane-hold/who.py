# for each hold not of a handed-in task: the commits in the push that took the file after the task's edit, and the tree the edit was made in
import re,subprocess,json,glob
from datetime import datetime
g=lambda *a:subprocess.run(['git','-C','/diagram',*a],capture_output=True,text=True).stdout
heads=[l.split()[2] for l in open('replay.txt') if re.match(r'\d{4}-',l)]
prev=dict(zip(heads,heads[1:]))
for head,feat,t in [('93290b2916','477','T576'),('e6538aadbb','477','T401'),('73e60d8974','477','T398'),('0204a751be','477','T398'),('07db3b9728','484','T49'),('9cb1fc7f86','484','T23'),('240d626176','484','T13'),('0f0f730039','484','T13')]:
    names=set(g('diff','--name-only',prev[head],head).split('\n')); out={}
    end=int(g('log','-1','--format=%ct',head))
    for f in glob.glob('/diagram/.git/l7r-events/%s-*.jsonl'%feat):
        for l in open(f,errors='replace'):
            if '"task":"%s"'%t not in l or 'PostToolUse' not in l or not('"writes"' in l or '"cat":"edit"' in l): continue
            v=json.loads(l)
            if v.get('fallback'): continue
            at=datetime.fromisoformat(v['t'].replace('Z','+00:00')).timestamp()
            for p in list(v.get('writes') or [])+([v['path']] if v.get('cat')=='edit' and v.get('path') else []):
                m=re.match(r'/diagram/(\.worktrees/[^/]+/)?(.+)',p)
                if m and m[2] in names and at<end:
                    for c in g('log','--format=%h|%ct|%s',prev[head]+'..'+head,'--',m[2]).splitlines():
                        h,ct,s=c.split('|',2)
                        if int(ct)+1>at: out.setdefault((m[1] or 'main',h,s[:85]),set()).add(m[2])
    print('==',head,feat,t)
    for k,v in list(out.items())[:5]: print('   ',k[0],k[1],k[2],'|',len(v),sorted(v)[0][-60:])
