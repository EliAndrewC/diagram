import json,re,subprocess,collections
fs=subprocess.run("find /home/agent/.claude/projects -name '*.jsonl' -newermt '2026-12-26' -print0 | xargs -0 grep -l -e 'hand-in: refused by the' -e 'hand-in: STOPPED'",shell=True,capture_output=True,text=True).stdout.split('\n')
pats={'wording':r'Wording only|wording','process_exits':r'Rule unchanged:|history\.md entry naming','completes':r'names what it completes|names only what it completes','review_again':r'owes its review again|close-out again -','decisions':r'carries no Decisions: list','procedure':r'procedure','noask':r'could not be asked|cannot be asked'}
C=collections.Counter();T=collections.Counter();ex=collections.defaultdict(list);S=set();days=collections.Counter()
def texts(c):
    if isinstance(c,str): yield c
    elif isinstance(c,list):
        for x in c:
            if isinstance(x,dict) and x.get('type')=='tool_result': yield from texts(x.get('content'))
            elif isinstance(x,dict) and x.get('type')=='text' : yield '\0'+x['text']
for f in fs:
    if not f: continue
    for l in open(f,errors='replace'):
        if 'hand-in: ' not in l: continue
        try:v=json.loads(l)
        except: continue
        ts=v.get('timestamp','')
        if ts[:10] not in('2026-12-26','2026-12-27'): continue
        m=v.get('message') or {}
        if not isinstance(m,dict): continue
        for t in texts(m.get('content')):
            if t[0:1]=='\0': continue
            for mm in re.finditer(r'^hand-in: refused by the (first pass|tick)(.*)',t,re.M|re.S):
                body=mm.group(2)[:9000]
                w=mm.group(1); hit=[]
                P={'process_exits':r'which rule of it does it add or change','finished_owed':r'is a change to our process by its field','completes':r'accounts for no task|names no open task its rest','review_again':r'owes its review again|procedure.s close-out again','decisions':r'carries no Decisions: list','wording/small':r'small change, but|says small change|wording only|Wording only|changes no code|filing checklist','questions':r'questions are not all answered','plan review':r'plan review|PLAN_REVIEW|BLOCKED|verdict','cannot ask':r'cannot be asked|could not be asked','report':r'report could not','approach':r'Approach. block'}
                for n,p in P.items():
                    if re.search(p,body): hit.append(n)
                h=(w,'+'.join(hit) if hit else 'OTHER')
                k=(f,ts[:15],h)
                if k in S: continue
                S.add(k); T[h]+=1
                days[(ts[:10],w)]+=1
                if len(ex[h])<3: ex[h].append(re.sub(r'\s+',' ',body[body.find('):\n'):])[:380])
print(C);print(T)
for k,v in ex.items():
    print('##',k,len(v))
    for x in v[:14]: print('   ',x.replace('\n',' | '))

print(days)
