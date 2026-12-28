import re,subprocess,collections,sys
sys.path.insert(0,__import__('os').path.dirname(__import__('os').path.abspath(__file__)))
from turns import rows
# size: code lines of the task's commit(s) on staging
log=subprocess.run(['git','-C','/diagram','log','--since=2026-12-26T17:00Z','--no-merges','--format=@%H %s','--numstat','staging'],capture_output=True,text=True).stdout
size={}
cur=None
for l in log.splitlines():
    if l.startswith('@'): cur=re.findall(r'\bS\d+\b',l.split(' ',1)[1])[:1]
    elif l and cur:
        a,d,p=l.split('\t',2)
        if a=='-' or not re.search(r'\.(rs|sh|mk|js|json)$',p) or 'tests' in p or p.startswith(('docs/','specs/')): continue
        size[cur[0]]=size.get(cur[0],0)+max(int(a),int(d))
def kind(name,inp):
    if name!='Bash': 
        return {'Read':'read','Edit':'edit','Write':'write','Agent':'dispatch'}.get(name,name)
    c=inp.get('command','')
    c=re.sub(r"<<\s*'?(\w+)'?.*?\n\1",'<<HD',c,flags=re.S)
    for p,k in [('make builder-done','handin'),('make wait-reply','wait-reply'),('make (builder-checks|rust-test|crate-checks)','checks'),('make decide','decide'),('make plan-delta','plan-delta'),('make task-add','task-add'),('make guard-messages','guard-msg'),('make \\S+','make-other')]:
        if re.search(p,c): return k
    if '<<HD' in c or 'sed -i' in c: return 'edit'
    if 'tail --pid' in c: return 'wait'
    return 'read'
