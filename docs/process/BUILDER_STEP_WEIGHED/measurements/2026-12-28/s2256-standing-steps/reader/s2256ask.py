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
            for mm in re.finditer(r'^hand-in: (refused by the first pass|refused by the tick|STOPPED|NOT VERIFIED)[^\n]*(?:\n  [^\n]*)*',t,re.M):
                k=(f,ts[:16],mm.group(1),mm.group(0)[-80:])
                if k in S: continue
                S.add(k)
                g=mm.group(0); C[mm.group(1)]+=1
                if mm.group(1)=='refused by the first pass':
                    for line in g.split('\n')[1:]:
                        hit=[n for n,p in pats.items() if re.search(p,line)]
                        h='+'.join(hit) or 'OTHER'
                        T[h]+=1; 
                        if len(ex[h])<4: ex[h].append(line[:330])
                else:
                    ex[mm.group(1)].append(g[:100]+' ... '+g[g.find('\n'):][:420] if '\n' in g else g[:400])
print(C);print(T)
for k,v in ex.items():
    print('##',k,len(v))
    for x in v[:14]: print('   ',x.replace('\n',' | '))
