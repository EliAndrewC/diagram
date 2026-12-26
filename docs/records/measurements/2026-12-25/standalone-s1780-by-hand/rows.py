import json,re,sys,collections,glob
# chains of the coordinator's own commands: broken by a GM word, a watchdog/agent/peer/timer wake, or a hand-over
ORCH=re.compile(r'\bmake\s+(?:-\S+\s+)*([a-z][\w-]*)')
files=sorted(glob.glob('/home/agent/.claude/projects/-diagram/*.jsonl'))
seen=set();chains=[];cur=None
def text(c):
    if isinstance(c,str):return c
    if any(b.get('type')=='tool_result' for b in c):return None
    return ''.join(b.get('text','') for b in c)
def new(by,t):
    global cur
    if cur and cur['n']:chains.append(cur)
    cur=dict(by=by,t=t,n=0,cmds=[],turns=1)
new('start','')
rows=[]
for f in files:
    for l in open(f,errors='replace'):
        try:r=json.loads(l)
        except:continue
        if r.get('isSidechain') or not r.get('timestamp') or r.get('uuid') in seen:continue
        seen.add(r.get('uuid'))
        if r['timestamp']<'2026-12-18':continue
        rows.append(r)
rows.sort(key=lambda r:r['timestamp'])
made=collections.Counter()
for r in rows:
    t=r['timestamp']
    if r['type']=='attachment':
        a=r.get('attachment') or {}
        if a.get('type')=='queued_command' and (a.get('origin') or {}).get('kind')=='human':new('gm-mid',t)
    elif r['type']=='user':
        s=text(r['message']['content'])
        if s is None or r.get('isCompactSummary'):continue
        k=(r.get('origin') or {}).get('kind')
        if k=='human':new('gm',t)
        elif k=='peer':new('peer',t)
        elif r.get('scheduledTaskId'):new('timer',t)
        elif s.startswith('<task-notification>'):
            m=re.search(r'<task-id>(.*?)<',s);i=m.group(1) if m else ''
            if 'Stop hook feedback</summary>' in s:new('watchdog' if ': watchdog: ' in s else 'hook',t)
            elif len(i)==17 and i[0]=='a':new('agent',t)
            else:cur['turns']+=1
    elif r['type']=='assistant':
        for b in r['message'].get('content') or []:
            if not isinstance(b,dict) or b.get('type')!='tool_use':continue
            n=b['name'];i=b['input']
            if n in('Agent','Workflow','SendMessage','Task'):new('handed',t);continue
            if n=='Bash':
                c=i.get('command','');m=ORCH.findall(c)
                for x in m[:1]:made[x]+=1
                if re.search(r'\bmake\s+(task-add|quick|builder-brief)\b',c):new('handed',t);continue
                cur['cmds'].append((t,c[:160].replace('\n',' ; '),m[0] if m else ''))
                if m:continue
            elif n not in('Read','Grep','Glob','Edit','Write'):continue
            else:cur['cmds'].append((t,n+' '+str(i.get('file_path') or i.get('pattern')),''))
            mid=r['message'].get('id');cur['n']+=(mid!=cur.get('m'));cur['m']=mid
new('end','')
json.dump(chains,open('/tmp/standalone-s1780-chains-msg.json','w'))
byday=collections.defaultdict(list)
for c in chains:byday[c['t'][:10]].append(c)
print('day chains cmds | chains past 4 6 8 10 12 15 20 | share of cmds in chains past 8,10,12')
for d,cs in sorted(byday.items()):
    ns=[c['n'] for c in cs];T=sum(ns)
    print(d,len(ns),T,'|',*[sum(n>k for n in ns) for k in(4,6,8,10,12,15,20)],'|',*[round(100*sum(n for n in ns if n>k)/T) for k in(8,10,12)], '| cut if stopped at 8,10,12:',*[sum(n-k for n in ns if n>k) for k in(8,10,12)])
print('by opener past 8:',collections.Counter(c['by'] for c in chains if c['n']>8))
print(made.most_common(45))
