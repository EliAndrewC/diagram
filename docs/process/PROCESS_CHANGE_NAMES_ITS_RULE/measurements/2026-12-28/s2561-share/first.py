# the words on Attempts in a task's blocked verdicts, and the builder's own words after, up to the next review. usage: first.py <runs.jsonl> <tasks>
import json,re,sys,datetime
R=[json.loads(l) for l in open(sys.argv[1])]
def texts(f,a,b,who=''):
    for l in open(f,errors='replace'):
        d=json.loads(l); t=(d.get('timestamp') or '')[:19]
        if d.get('type')=='assistant' and a<=t<=b:
            for x in d['message'].get('content') or []:
                if x.get('type')=='text': yield t,x['text']
                elif who and x.get('type')=='tool_use' and x['name'] in('Edit','Write'): yield t,'EDIT '+x['input'].get('file_path','')[-70:]
                elif who and x.get('type')=='tool_use': 
                    c=x['input'].get('command','')
                    if re.search('sed -i|<<',c): yield t,'SH '+' '.join(sorted(set(re.findall(r'[\w/.-]+\.(?:rs|mk|sh|md|json|toml)',c)))[:9])
for t in sys.argv[2].split(','):
    f,i=t.split('/') if '/' in t else ('standalone',t)
    rs=sorted([r for r in R if re.search(r'feature '+f+r'\S*, task '+i+r'\b',r['first']) or (re.search(r'\b'+i+r'\b',r['first']) and f in r['first'])],key=lambda r:r['t0'])
    print('\n########',t,[(r['who'],r['t0'][5:16]) for r in rs])
    for k,r in enumerate(rs[:2] if f=='standalone' else rs):
        T=[x for _,x in texts(r['f'],'0','9')]; v=max(T[-3:],key=len) if T else ''
        if not re.search('BLOCK|NOT LEGIT',v): print('  ',r['t0'],'no block:',v[:80].replace('\n',' ')); continue
        m=v.find('ttempts'); print('>>',r['t1'],v[:200].replace('\n',' '),'...',v[max(0,m-20):m+1300])
        end=rs[k+1]['t0'] if k+1<len(rs) else '9'
        if end=='9': end=(datetime.datetime.fromisoformat(r['t1'])+datetime.timedelta(minutes=30)).isoformat()
        for a,x in list(texts(re.sub(r'/subagents/.*','.jsonl',r['f']),r['t1'][:19],end[:19],'y'))[:14]: print('   ',a[11:],x[:330].replace('\n',' '))
