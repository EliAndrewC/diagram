import json,glob,re,os,sys
rows=[]
for f in glob.glob('/home/agent/.claude/projects/-diagram--worktrees-*/*.jsonl'):
    if os.path.getmtime(f)<1798304400: continue  # 2026-12-26T17:00Z
    m=None;turns={};order=[];res={}
    for l in open(f,errors='replace'):
        try:d=json.loads(l)
        except Exception:continue
        msg=d.get('message') or {}
        c=msg.get('content')
        if d.get('type')=='user':
            if m is None:
                t=c if isinstance(c,str) else ' '.join(x.get('text','') for x in c or [] if isinstance(x,dict))
                g=re.search(r'BUILDER-BRIEF (\S+) (\S+) KIND=(\S+)',t)
                if g:m=g.groups()
            if isinstance(c,list):
                for x in c:
                    if isinstance(x,dict) and x.get('type')=='tool_result':
                        r=x.get('content');r=r if isinstance(r,str) else ' '.join(y.get('text','') for y in r or [] if isinstance(y,dict))
                        res[x['tool_use_id']]=(bool(x.get('is_error')),r)
        elif d.get('type')=='assistant':
            i=msg.get('id')
            if i not in turns: turns[i]=[];order.append((i,d.get('timestamp')))
            for x in c or []:
                if x.get('type')=='tool_use':turns[i].append((x['name'],x['input'],x['id']))
    if m and m[2]=='fix' and order: rows.append((len(order),m[1],f,turns,order,res))
rows.sort(key=lambda r:r[0])
if __name__=='__main__':
    print(len(rows),[ (r[0],r[1]) for r in rows])
