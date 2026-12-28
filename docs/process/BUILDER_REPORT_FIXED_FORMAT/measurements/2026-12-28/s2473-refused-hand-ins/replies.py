import json,glob,os,re,sys,time
since=time.time()-30*3600
pat=re.compile(r'hand-in: refused|make builder-done: refused|the tick|not all answered|no green make builder-checks')
seen=set();out=[]
for p in glob.glob(os.path.expanduser('~/.claude/projects/-diagram--worktrees-*/**/*.jsonl'),recursive=True):
    if os.path.getmtime(p)<since: continue
    cmds={}
    for l in open(p,errors='replace'):
        if 'builder-done' not in l and 'tool_result' not in l: continue
        try:d=json.loads(l)
        except: continue
        c=(d.get('message') or {}).get('content')
        if not isinstance(c,list): continue
        for b in c:
            if not isinstance(b,dict): continue
            if b.get('type')=='tool_use' and 'make builder-done' in str(b.get('input',{}).get('command','')): cmds[b['id']]=b['input']['command']
            if b.get('type')=='tool_result' and b.get('tool_use_id') in cmds:
                t=b.get('content'); t=t if isinstance(t,str) else ' '.join(x.get('text','') for x in t or [] if isinstance(x,dict))
                if b['tool_use_id'] in seen: continue
                seen.add(b['tool_use_id'])
                out.append((d.get('timestamp','')[:19],p.split('worktrees-')[1].split('/')[0],t))
out.sort()
json.dump(out,open('/tmp/s2473-replies.json','w'))
ref=[o for o in out if 'refused' in o[2] and 'handed in to the lane' not in o[2]]
print(len(out),len(ref),out[0][0],out[-1][0])
kinds={'questions':r'not all answered|not answered','green':r'no green make builder-checks','decide':r'make decide|plan review','record':r'history\.md|looks','judged':r'process rule is judged|not judged yet','conflict':r'conflict'}
for o in ref:
    m=re.search(r'refused.{0,420}',o[2],re.S)
    ks=[k for k,r in kinds.items() if re.search(r,o[2])]
    print(o[0],o[1],ks,'|',re.sub(r'\s+',' ',m.group(0))[:330])
