import json,glob,os,re,time,collections
c=collections.Counter()
for f in glob.glob('/home/agent/.claude/projects/**/*.jsonl',recursive=True):
    if os.path.getmtime(f)<1798243200-86400*0: continue
    calls=set()
    for l in open(f,errors='replace'):
        if 'guard-messages' not in l and 'GUARD MESSAGE' not in l and not calls: continue
        try:d=json.loads(l)
        except: continue
        if str(d.get('timestamp',''))<'2026-12-26': continue
        m=(d.get('message') or {}).get('content')
        if not isinstance(m,list): continue
        for b in m:
            if not isinstance(b,dict): continue
            if b.get('type')=='tool_use':
                k=str((b.get('input') or {}).get('command',''))
                if re.search(r'make [^;|&]*guard-messages[^;|&]*SUITE=',k) and 'BUNDLE' not in k and 'KEY=' not in k: calls.add(b['id'])
            if b.get('type')=='tool_result' and b.get('tool_use_id') in calls:
                t=json.dumps(b.get('content'))
                new='GUARD MESSAGE NEW OR CHANGED' in t; oth=re.search(r'GUARD MESSAGE (?!NEW)',t); suite=re.search(r'HOOK TESTS FAILED|is red',t); miss='at this tree' in t and 'none of them is judged' in t
                c['runs']+=1
                if suite:c['suite red']+=1
                elif oth:c['failed/over/typed red']+=1
                elif new:c['unread wording alone red']+=1
                elif miss:c['missing rendering alone red']+=1
print(c)
