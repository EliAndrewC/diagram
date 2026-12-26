# same slow make words twice in one builder session; what ran between; nothing written but stdout
import glob,json,os,re,time
P=os.path.expanduser('~/.claude/projects/')
since=time.time()-7*86400
def mt(f):
    try: return os.path.getmtime(f)
    except OSError: return 0
fs=[f for f in glob.glob(P+'-diagram--worktrees-b*/*.jsonl')+glob.glob(P+'-diagram*/*/subagents/*.jsonl') if mt(f)>=since]
HD=re.compile(r"<<-?\s*(['\"]?)(\w+)\1.*?^\s*\2\s*$",re.S|re.M)
SLOW=re.compile(r'(?:^|[\n;&|(]|&&)\s*(?:(?:timeout\s+\S+|nohup|setsid|time|[A-Z_0-9]+=(?:"[^"]*"|\S*))\s+)*make\s+(?:-s\s+)?(builder-checks|rust-test|crate-checks|hooks-test|static|guard-messages)\b((?:\s+[A-Z_]+=(?:"[^"]*"|\S+))*)')
WR=re.compile(r"sed\s+(?:-\S+\s+)*-\S*i|perl\s+(?:-\S+\s+)*-\S*i|python3?\s|patch |write\(|git (?:apply|rm|mv|checkout|merge|add)|(?:^|[\s;&])(?:rm|mv|cp|tee) |make (?:process-refs|decide|task-add|builder-done|lint-fix|format|file-staged|plan-section|comment-form-fix|task-move|guard-messages)|cat >|<<")
def txt(c): return ' '.join(x.get('text','') for x in c if isinstance(x,dict)) if isinstance(c,list) else (c or '')
from datetime import datetime as DT
def secs(a,b):
    try: return round((DT.fromisoformat(b.replace('Z','+00:00'))-DT.fromisoformat(a.replace('Z','+00:00'))).total_seconds())
    except ValueError: return -1
n=b=runs=0; rows=[]
for f in fs:
    n+=1; first=None; ev=[]; res={}; ids=set()
    try: h=open(f,errors='replace')
    except OSError: continue
    for l in h:
        if first is None and '"type":"user"' in l:
            try: first=txt(json.loads(l)['message']['content'])
            except Exception: continue
            if not first.startswith('BUILDER-BRIEF'): break
        if '"tool_use"' in l or '"tool_result"' in l or '"type":"text"' in l:
            try:d=json.loads(l)
            except ValueError: continue
            for x in d.get('message',{}).get('content',[]) or []:
                if not isinstance(x,dict): continue
                if x.get('type')=='text' and d.get('type')=='assistant': ev.append((d.get('timestamp') or '','SAY',x['text'],''))
                elif x.get('type')=='tool_use' and x['id'] not in ids and d.get('timestamp'): ids.add(x['id']); ev.append((d.get('timestamp') or '',x['name'],x['input'],x['id']))
                elif x.get('type')=='tool_result': res[x['tool_use_id']]=(d.get('timestamp') or '',txt(x.get('content')))
    if not first or not first.startswith('BUILDER-BRIEF'): continue
    b+=1; last={}; edits=0; say=''; blocked=0
    for t,name,i,id in ev:
        if name=='SAY': say=i[:260].replace('\n',' '); continue
        if name in('Edit','Write','NotebookEdit'): edits+=1; continue
        if name!='Bash': continue
        c=i.get('command','')
        if 'BLOCKED (' in res.get(id,('',''))[1][:400] or 'hook error' in res.get(id,('',''))[1][:200]: blocked+=1; continue
        raw=c; c=HD.sub('<<HEREDOC',c); m=list(SLOW.finditer(c)); runs+=len(m)
        pre=c[:m[0].start()] if m else c
        if WR.search(pre): edits+=1
        for k in m:
            key=(k.group(1),' '.join(k.group(2).split()))
            if key in last and last[key][1]==edits:
                o=last[key]; r=res.get(o[3],('',''))[1]; dead='killed' if re.search(r'\[killed\]|Terminated|timed out|exit 124|rc=124|exit=124|exit=143',r) else 'moved' if 'moved to the background' in r or 'running in background' in r else 'ended'
                rows.append((f.split('projects/')[1][:60],first[14:24],o[0][5:19],t[5:19],dead+' '+key[0],o[2][-170:].replace('\n',' '),r[-160:].replace('\n',' '),c[-170:].replace('\n',' '),say,'saved' if re.search(r'(?<![0-9&])>>?\s*["$\w/.{]',o[2][o[2].find('make'):]) or 'tee ' in o[2] else 'piped' if '|' in o[2][o[2].find('make'):] else 'whole',secs(t,res.get(id,('',''))[0])))
            last[key]=(t,edits,c,id)
        if m and WR.search(c[m[-1].end():]): edits+=1
print('files',n,'builders',b,'slow runs',runs,'same words, no write between',len(rows))
import collections
C=collections.defaultdict(lambda:[0,0])
for r in rows:
    d=r[4].split()[0]; C[(d,r[9])][0]+=1; C[(d,r[9])][1]+=max(r[10],0)
for k,v in sorted(C.items()): print(k,v[0],'reruns',v[1],'s (a moved second run counted to its move, 180 s)')
for r in rows:
    if (r[9]!='piped' or not r[4].startswith('ended')) and r[10]>=30:
        print('\n##',r[1],r[2],r[3],r[4],r[10],'s'); print(' 1>',r[5][-130:]);print(' o>',r[6][-110:]);print(' 2>',r[7][-130:]);print(' say>',r[8][:150])
