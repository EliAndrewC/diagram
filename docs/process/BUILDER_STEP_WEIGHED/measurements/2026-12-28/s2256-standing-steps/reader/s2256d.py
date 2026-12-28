import json,re,subprocess,collections
P={'review_again':'owes its review again: rewrite the section|owes the procedure.s close-out again - empty','decisions':r'carries no Decisions: list, which the','completes':r'accounts for no task of|names no open task its rest was filed as -','process_exits':r'which rule of it does it add or change\? Its rules','wording':r"section says (small change|wording)[^\n]*then run make builder-done again|process rule is judged alone[^\n]*then run make builder-done again"}
fs=subprocess.run("find /home/agent/.claude/projects -name '*.jsonl' -print0 | xargs -0 grep -l 'hand-in: refused by the first pass'",shell=True,capture_output=True,text=True).stdout.split()
C=collections.defaultdict(collections.Counter);S=set();lo='9';ex=[]
def tx(c):
    if isinstance(c,str): yield c
    elif isinstance(c,list):
        for x in c:
            if isinstance(x,dict) and x.get('type')=='tool_result': yield from tx(x.get('content'))
            elif isinstance(x,dict) and x.get('type')=='text' and 'text' in x: yield x['text']
for f in fs:
    for l in open(f,errors='replace'):
        if 'refused by the first pass' not in l or 'tool_result' not in l: continue
        try:v=json.loads(l)
        except: continue
        m=v.get('message') or {}; ts=v.get('timestamp','')
        for t in tx(m.get('content') if isinstance(m,dict) else ''):
            mm=re.search(r'^hand-in: refused by the first pass',t,re.M)
            if not mm: continue
            lo=min(lo,ts)
            b=t[mm.start():mm.start()+12000]
            for n,p in P.items():
                h=re.search(p,b)
                if h:
                    k=(n,f,ts[:15])
                    if k in S: continue
                    S.add(k);C[n][ts[:10]]+=1
                    if n in('review_again','completes','decisions'): ex.append((n,ts,f[-60:],b[max(0,h.start()-150):h.start()+130].replace('\n',' ')))
print('earliest',lo,len(fs))
for n,c in C.items(): print(n,sum(c.values()),sorted(c.items())[-12:])
for e in sorted(ex)[-14:]: print(e)
