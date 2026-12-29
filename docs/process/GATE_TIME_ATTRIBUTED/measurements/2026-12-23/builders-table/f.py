exec(open('m.py').read().split("WANT=")[0])
import sys
tree,a,b,pat=sys.argv[1:5]
for f in glob.glob(PROJ+tree+'/*.jsonl'):
    for n,r in records(f):
        t=r['timestamp'][11:19]
        if not (a<=t<b and r['timestamp'][:10]=='2026-12-23'): continue
        c=r.get('message',{}).get('content')
        if isinstance(c,list):
            for x in c:
                if isinstance(x,dict) and x.get('type')=='tool_use':
                    s=json.dumps(x['input'])
                    if re.search(pat,s): print(t,n,x['name'],x['input'].get('run_in_background',''),s[:200])
